use std::thread::JoinHandle;

use bevy::{
    dev_tools::fps_overlay::FpsOverlayPlugin,
    image::{ImageArrayLayout, ImageLoaderSettings, ImageSampler},
    platform::cell::SyncCell,
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};

use nortech_core::{
    ChunkPos,
    meshing::build_chunk_mesh,
    protocol::{
        ClientMsg, HelloMsg, ServerMsg,
        transport::{ChannelConnection, Connection, Disconnected, channel_pair},
    },
};
use nortech_server::{Server, run_server, world_gen::noise_gen::NoiseGen};

use crate::{
    meshing::{ChunkMaterial, mesh_data_to_bevy},
    movement::{CameraSensitivity, FlyCamera, update_look, update_position},
    world::WorldRes,
};

mod loading;
mod meshing;
mod movement;
mod world;

fn main() {
    App::new()
        .insert_resource(WorldRes::default())
        .insert_resource(ClearColor(Color::srgb(0.4, 0.7, 1.0)))
        .add_plugins((
            DefaultPlugins,
            MaterialPlugin::<ChunkMaterial>::default(),
            FpsOverlayPlugin::default(),
        ))
        .add_systems(Startup, cursor_grab)
        .add_systems(
            Startup,
            (start_server, setup_chunk_material, spawn_player).chain(),
        )
        .add_systems(Update, drain_server_messages)
        .add_systems(Update, update_chunk_meshes)
        .add_systems(Update, (update_look, update_position))
        .run();
}

#[derive(Resource)]
struct ClientConnectionRes(SyncCell<ChannelConnection<ClientMsg, ServerMsg>>);

#[allow(unused)]
#[derive(Resource)]
struct IntegratedServer(Option<JoinHandle<Server>>);

fn start_server(mut commands: Commands) {
    let (for_client, for_server) = channel_pair();
    let (clients_tx, clients_rx) =
        std::sync::mpsc::channel::<Box<dyn Connection<ServerMsg, ClientMsg>>>();
    clients_tx.send(Box::new(for_server)).unwrap();
    let handle =
        std::thread::spawn(move || run_server(Server::new(NoiseGen::new(0xdead_beef)), clients_rx));
    drop(clients_tx);
    commands.insert_resource(ClientConnectionRes(SyncCell::new(for_client)));
    commands.insert_resource(IntegratedServer(Some(handle)));
}

fn drain_server_messages(
    mut conn: ResMut<ClientConnectionRes>,
    mut player: Single<&mut Transform, With<Player>>,
    mut world: ResMut<WorldRes>,
) {
    let conn = conn.0.get();
    loop {
        match conn.try_recv() {
            Ok(Some(msg)) => match msg {
                ServerMsg::Welcome(welcome_msg) => {
                    player.translation.x = welcome_msg.spawn.x;
                    player.translation.y = welcome_msg.spawn.y;
                    player.translation.z = welcome_msg.spawn.z;
                }
                ServerMsg::ChunkData(chunk_data_msg) => {
                    world
                        .world
                        .add_chunk_unchecked(chunk_data_msg.pos, chunk_data_msg.chunk);
                    world.chunks_to_mesh.push(chunk_data_msg.pos);
                }
                ServerMsg::ChunkUnload(chunk_unload_msg) => {
                    world.world.unload_chunk(chunk_unload_msg.pos);
                }
                ServerMsg::BlockChanged(block_changed_msg) => {
                    let chunk = block_changed_msg.pos.chunk();
                    world
                        .world
                        .set_block(block_changed_msg.pos, block_changed_msg.block);
                    world.chunks_to_mesh.push(chunk);
                }
            },
            Ok(None) => break,
            Err(Disconnected) => {
                eprintln!("Server disconnected !");
                break;
            }
        }
    }
}

fn cursor_grab(mut cursor_options: Single<&mut CursorOptions>) {
    cursor_options.visible = false;
    cursor_options.grab_mode = CursorGrabMode::Locked;
}

#[derive(Component)]
struct ChunkMesh(ChunkPos);

fn setup_chunk_scene(
    chunk_pos: ChunkPos,
    world: &nortech_core::World,
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    material: Handle<ChunkMaterial>,
) {
    let mesh_data = build_chunk_mesh(world, chunk_pos);
    if mesh_data.positions.is_empty() {
        return;
    }
    let bevy_mesh = mesh_data_to_bevy(&mesh_data);
    let p = chunk_pos.origin();
    commands.spawn((
        Mesh3d(meshes.add(bevy_mesh)),
        MeshMaterial3d(material),
        Transform::from_xyz(p.x() as f32, p.y() as f32, p.z() as f32),
        ChunkMesh(chunk_pos),
    ));
}

const PLAYER_HEIGHT: f32 = 1.7;

const PLAYER_SPAWN_EYE_POSITION: Vec3 = Vec3::new(7.0, 7.0 + PLAYER_HEIGHT, 7.0);
const PLAYER_SPAWN_EYE_DIRECTION: Vec3 = Vec3::new(1.0, 0.0, 0.0);

#[derive(Debug, Component)]
#[require(CameraSensitivity, Transform)]
pub struct Player;

fn spawn_player(mut commands: Commands, mut connection: ResMut<ClientConnectionRes>) {
    commands.spawn((
        Player,
        Visibility::default(),
        Transform::from_translation(PLAYER_SPAWN_EYE_POSITION).looking_at(
            PLAYER_SPAWN_EYE_POSITION + PLAYER_SPAWN_EYE_DIRECTION,
            Vec3::Y,
        ),
        children![FlyCamera],
    ));
    connection
        .0
        .get()
        .send(
            HelloMsg {
                name: "PaulPPP".into(),
            }
            .into(),
        )
        .unwrap();
}

#[derive(Resource)]
struct ChunkMaterialHandle(Handle<ChunkMaterial>);

fn setup_chunk_material(
    mut commands: Commands,
    mut materials: ResMut<Assets<ChunkMaterial>>,
    asset_server: Res<AssetServer>,
) {
    let array_texture = asset_server
        .load_builder()
        .with_settings(|settings: &mut ImageLoaderSettings| {
            settings.array_layout = Some(ImageArrayLayout::GridCount {
                columns: 3,
                rows: 1,
            });

            settings.sampler = ImageSampler::nearest();
        })
        .load("textures/blocks/atlas.png");
    let handle = materials.add(ChunkMaterial { array_texture });
    commands.insert_resource(ChunkMaterialHandle(handle));
}

fn update_chunk_meshes(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut world: ResMut<WorldRes>,
    chunk_material: Res<ChunkMaterialHandle>,
    query: Query<(Entity, &ChunkMesh)>,
) {
    if world.chunks_to_mesh.is_empty() {
        return;
    }
    let to_mesh = std::mem::take(&mut world.chunks_to_mesh);
    for chunk_pos in to_mesh {
        setup_chunk_scene(
            chunk_pos,
            &world.world,
            &mut commands,
            &mut meshes,
            chunk_material.0.clone(),
        );
    }
    for chunk in query {
        if !world.world.is_loaded(chunk.1.0) {
            commands.entity(chunk.0).despawn();
        }
    }
}
