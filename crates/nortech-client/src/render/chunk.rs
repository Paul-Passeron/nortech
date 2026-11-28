use std::collections::HashSet;

use bevy::{
    image::{ImageArrayLayout, ImageLoaderSettings, ImageSampler},
    prelude::*,
};
use nortech_core::{ChunkPos, meshing::build_chunk_mesh};

use crate::{
    registry::BlockRegistryRes,
    render::mesh::{ChunkMaterial, chunk_material, mesh_data_to_bevy},
    sets::ClientSet,
    world::WorldRes,
};

pub struct ChunkRenderPlugin;

#[derive(Component)]
struct ChunkMesh(ChunkPos);

#[derive(Resource)]
struct ChunkMaterialHandle(Handle<ChunkMaterial>);

impl ChunkRenderPlugin {
    fn setup_chunk_scene(
        chunk_pos: ChunkPos,
        world: &nortech_core::World,
        commands: &mut Commands,
        meshes: &mut ResMut<Assets<Mesh>>,
        material: Handle<ChunkMaterial>,
        registry: &Res<BlockRegistryRes>,
    ) {
        let mesh_data = build_chunk_mesh(world, registry.as_ref(), chunk_pos);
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

    fn setup_chunk_material(
        mut commands: Commands,
        mut materials: ResMut<Assets<ChunkMaterial>>,
        asset_server: Res<AssetServer>,
    ) {
        let array_texture = asset_server
            .load_builder()
            .with_settings(|settings: &mut ImageLoaderSettings| {
                settings.array_layout =
                    Some(ImageArrayLayout::GridCount { columns: 3, rows: 1 });

                settings.sampler = ImageSampler::nearest();
            })
            .load("textures/blocks/atlas.png");
        let handle = materials.add(chunk_material(array_texture));
        commands.insert_resource(ChunkMaterialHandle(handle));
    }

    const fn neighbouring_chunks(chunk: ChunkPos) -> [ChunkPos; 6] {
        [
            ChunkPos::new(chunk.x() + 1, chunk.y(), chunk.z()),
            ChunkPos::new(chunk.x() - 1, chunk.y(), chunk.z()),
            ChunkPos::new(chunk.x(), chunk.y() + 1, chunk.z()),
            ChunkPos::new(chunk.x(), chunk.y() - 1, chunk.z()),
            ChunkPos::new(chunk.x(), chunk.y(), chunk.z() + 1),
            ChunkPos::new(chunk.x(), chunk.y(), chunk.z() - 1),
        ]
    }

    fn update_chunk_meshes(
        mut commands: Commands,
        mut meshes: ResMut<Assets<Mesh>>,
        mut world: ResMut<WorldRes>,
        chunk_material: Res<ChunkMaterialHandle>,
        query: Query<(Entity, &ChunkMesh)>,
        registry: Res<BlockRegistryRes>,
    ) {
        if world.chunks_to_mesh.is_empty() {
            return;
        }
        let to_mesh = std::mem::take(&mut world.chunks_to_mesh);
        let mut to_mesh_and_neighbours = HashSet::new();
        for pos in to_mesh {
            to_mesh_and_neighbours.insert(pos);
            for neighbour in Self::neighbouring_chunks(pos) {
                if !world.world.is_loaded(neighbour) {
                    continue;
                }
                to_mesh_and_neighbours.insert(neighbour);
            }
        }

        for chunk in query {
            if !world.world.is_loaded(chunk.1.0)
                || to_mesh_and_neighbours.contains(&chunk.1.0)
            {
                commands.entity(chunk.0).despawn();
            }
        }

        for chunk_pos in to_mesh_and_neighbours {
            Self::setup_chunk_scene(
                chunk_pos,
                &world.world,
                &mut commands,
                &mut meshes,
                chunk_material.0.clone(),
                &registry,
            );
        }
    }
}

impl Plugin for ChunkRenderPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<ChunkMaterial>::default())
            .add_systems(Startup, Self::setup_chunk_material)
            .add_systems(
                Update,
                Self::update_chunk_meshes.in_set(ClientSet::Render),
            );
    }
}
