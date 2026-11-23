use std::collections::HashSet;

use bevy::{
    dev_tools::fps_overlay::FpsOverlayPlugin,
    image::{ImageArrayLayout, ImageLoaderSettings, ImageSampler},
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};

use nortech_core::{BlockPos, Chunk, ChunkPos, meshing::build_chunk_mesh};

use crate::{
    meshing::{ChunkMaterial, mesh_data_to_bevy},
    movement::{CameraSensitivity, FlyCamera, update_look, update_position},
    world::WorldRes,
};

pub mod meshing;
pub mod movement;
pub mod world;

fn main() {
    App::new()
        .insert_resource(world::get_default_world_res())
        .add_plugins((
            DefaultPlugins,
            MaterialPlugin::<ChunkMaterial>::default(),
            FpsOverlayPlugin::default(),
        ))
        .add_systems(Startup, cursor_grab)
        .add_systems(
            Startup,
            (setup_chunk_material, spawn_player, spawn_world).chain(),
        )
        .add_systems(Update, (update_look, update_position))
        .add_systems(Update, load_and_unload_chunks_around_player)
        .run();
}

fn cursor_grab(mut cursor_options: Single<&mut CursorOptions>) {
    cursor_options.visible = false;
    cursor_options.grab_mode = CursorGrabMode::Locked;
}

#[derive(Component)]
struct ChunkMesh(ChunkPos);

fn setup_chunk_scene(
    chunk_pos: ChunkPos,
    chunk: &Chunk,
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    material: Handle<ChunkMaterial>,
) {
    let mesh_data = build_chunk_mesh(chunk);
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

fn spawn_player(mut commands: Commands) {
    commands.spawn((
        Player,
        Visibility::default(),
        Transform::from_translation(PLAYER_SPAWN_EYE_POSITION).looking_at(
            PLAYER_SPAWN_EYE_POSITION + PLAYER_SPAWN_EYE_DIRECTION,
            Vec3::Y,
        ),
        children![FlyCamera],
    ));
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

fn spawn_world(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    world: Res<WorldRes>,
    chunk_material: Res<ChunkMaterialHandle>,
) {
    commands.spawn((
        PointLight {
            color: Color::WHITE,
            intensity: 100_000.0,
            range: 20.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(10.0, 17.0, 7.0),
    ));

    for (chunk_pos, chunk) in world.world.chunks() {
        setup_chunk_scene(
            chunk_pos,
            chunk,
            &mut commands,
            &mut meshes,
            chunk_material.0.clone(),
        );
    }
}

fn get_player_block_pos(player: &Single<&Transform, With<Player>>) -> BlockPos {
    BlockPos::new(
        player.translation.x as i32,
        player.translation.y as i32,
        player.translation.z as i32,
    )
}

fn load_and_unload_chunks_around_player(
    player: Single<&Transform, With<Player>>,
    mut world: ResMut<WorldRes>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    chunk_material: Res<ChunkMaterialHandle>,
    query: Query<(Entity, &ChunkMesh)>,
) {
    let player_block_pos = get_player_block_pos(&player);
    let changes = world.generate_and_unload_chunks_around_position(player_block_pos, 4096);
    if changes.loaded.is_empty() && changes.unloaded.is_empty() {
        return;
    }
    let to_unload: HashSet<_> = HashSet::from_iter(changes.unloaded);
    for mesh in query {
        if to_unload.contains(&mesh.1.0) {
            commands.entity(mesh.0).despawn();
        }
    }

    for chunk_pos in changes.loaded {
        let chunk = world.world.store().get(chunk_pos).unwrap();
        setup_chunk_scene(
            chunk_pos,
            chunk,
            &mut commands,
            &mut meshes,
            chunk_material.0.clone(),
        );
    }
}
