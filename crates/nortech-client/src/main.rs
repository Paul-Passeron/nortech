use bevy::{
    dev_tools::fps_overlay::FpsOverlayPlugin,
    image::{ImageArrayLayout, ImageLoaderSettings, ImageSampler},
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};

use nortech_core::{ChunkPos, meshing::build_chunk_mesh, player::PlayerId};

use crate::{
    movement::{update_look, update_position},
    net::NetPlugin,
    player::PlayerPlugin,
    render::mesh::{ChunkMaterial, mesh_data_to_bevy},
    world::WorldRes,
};

mod loading;
mod movement;
mod net;
mod player;
mod render;
mod world;

#[derive(Event)]
pub struct Welcomed {
    pub player_id: PlayerId,
    pub spawn: Vec3,
}

fn main() {
    App::new()
        .insert_resource(WorldRes::default())
        .insert_resource(ClearColor(Color::srgb(0.4, 0.7, 1.0)))
        .add_plugins((
            DefaultPlugins,
            MaterialPlugin::<ChunkMaterial>::default(),
            FpsOverlayPlugin::default(),
            NetPlugin,
            PlayerPlugin,
        ))
        .add_systems(Startup, cursor_grab)
        .add_systems(Startup, setup_chunk_material)
        .add_systems(Update, update_chunk_meshes)
        .add_systems(Update, (update_look, update_position))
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
