use bevy::{
    DefaultPlugins,
    app::{App, Startup},
    asset::{Assets, Handle},
    camera::Camera3d,
    color::Color,
    ecs::system::{Commands, Res, ResMut},
    math::Vec3,
    mesh::{Mesh, Mesh3d},
    pbr::{MeshMaterial3d, StandardMaterial},
    shape::Cuboid,
    transform::components::Transform,
};

use nortech_core::{BlockId, Chunk, ChunkPos, LocalPos};

use world::WorldRes;

pub mod world;

fn main() {
    App::new()
        .insert_resource(world::get_default_world_res())
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup_scene)
        .run();
}

fn material_of_block(
    block: BlockId,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) -> Option<Handle<StandardMaterial>> {
    if block == BlockId::AIR {
        None
    } else if block == BlockId::DIRT {
        Some(materials.add(Color::srgb_u8(140, 106, 76)))
    } else if block == BlockId::STONE {
        Some(materials.add(Color::srgb_u8(120, 120, 120)))
    } else {
        None
    }
}

fn setup_chunk_scene(
    chunk_pos: ChunkPos,
    chunk: &Chunk,
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) {
    for local in LocalPos::all() {
        let block_pos = chunk_pos + local;
        let block = chunk.get(local);
        if let Some(m) = material_of_block(block, materials) {
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::from_length(1.0))),
                MeshMaterial3d(m),
                Transform::from_xyz(
                    block_pos.x() as f32,
                    block_pos.y() as f32,
                    block_pos.z() as f32,
                ),
            ));
        }
    }
}

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    world: Res<WorldRes>,
) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(-32.0, 16.0, 9.0).looking_at(Vec3::ZERO, Vec3::Z),
    ));

    for (chunk_pos, chunk) in world.0.chunks() {
        setup_chunk_scene(chunk_pos, chunk, &mut commands, &mut meshes, &mut materials);
    }
}
