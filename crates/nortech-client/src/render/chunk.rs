use std::collections::HashSet;

use bevy::prelude::*;
use nortech_core::{ChunkPos, meshing::build_chunk_mesh};

use crate::{
    render::{
        mesh::{ChunkMaterial, mesh_data_to_bevy},
        textures::BlockTexturesRes,
    },
    sets::ClientSet,
    world::WorldRes,
};

pub struct ChunkRenderPlugin;

#[derive(Component)]
struct ChunkMesh(ChunkPos);

/// Material for chunk meshes. Absent while the block texture array is being
/// built, which pauses chunk meshing.
#[derive(Resource)]
pub struct ChunkMaterialHandle(pub Handle<ChunkMaterial>);

impl ChunkRenderPlugin {
    fn setup_chunk_scene(
        chunk_pos: ChunkPos,
        world: &nortech_core::World,
        commands: &mut Commands,
        meshes: &mut ResMut<Assets<Mesh>>,
        material: Handle<ChunkMaterial>,
        textures: &Res<BlockTexturesRes>,
    ) {
        let mesh_data = build_chunk_mesh(world, textures, chunk_pos);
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
        textures: Res<BlockTexturesRes>,
    ) {
        if world.chunks_to_mesh.is_empty() && world.chunks_received.is_empty()
        {
            return;
        }
        let edited = std::mem::take(&mut world.chunks_to_mesh);
        let received = std::mem::take(&mut world.chunks_received);
        let meshed: HashSet<ChunkPos> =
            query.iter().map(|(_, chunk)| chunk.0).collect();

        let mut to_mesh_and_neighbours = HashSet::new();
        for pos in edited {
            to_mesh_and_neighbours.insert(pos);
            for neighbour in Self::neighbouring_chunks(pos) {
                if world.world.is_loaded(neighbour) {
                    to_mesh_and_neighbours.insert(neighbour);
                }
            }
        }
        for pos in received {
            to_mesh_and_neighbours.insert(pos);
            for neighbour in Self::neighbouring_chunks(pos) {
                if meshed.contains(&neighbour) {
                    to_mesh_and_neighbours.insert(neighbour);
                }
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
                &textures,
            );
        }
    }
}

impl Plugin for ChunkRenderPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<ChunkMaterial>::default())
            .add_systems(
                Update,
                Self::update_chunk_meshes
                    .run_if(resource_exists::<ChunkMaterialHandle>)
                    .in_set(ClientSet::Render),
            );
    }
}
