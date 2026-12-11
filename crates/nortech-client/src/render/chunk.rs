use std::{
    collections::{HashMap, HashSet},
    time::{Duration, Instant},
};

use bevy::prelude::*;
use nortech_core::{
    BlockPos, ChunkPos, meshing::build_chunk_mesh,
    registry::blocks::BlockRegistry,
};

use crate::{
    player::Player,
    registry::BlockRegistryRes,
    render::{
        mesh::{ChunkMaterial, mesh_data_to_bevy},
        textures::BlockTexturesRes,
    },
    sets::ClientSet,
    world::WorldRes,
};

pub struct ChunkRenderPlugin;

const MESH_TIME_BUDGET: Duration = Duration::from_millis(4);

#[derive(Component)]
struct ChunkMesh(ChunkPos);

#[derive(Resource, Default, Deref, DerefMut)]
struct PendingChunkMeshes(HashSet<ChunkPos>);

/// Material for chunk meshes. Absent while the block texture array is being
/// built, which pauses chunk meshing.
#[derive(Resource)]
pub struct ChunkMaterialHandle(pub Handle<ChunkMaterial>);

impl ChunkRenderPlugin {
    /// Builds the mesh of `chunk_pos` and spawns it, replacing `old` (its
    /// previous mesh entity) if any. Chunks without any face get no entity.
    #[allow(clippy::too_many_arguments)]
    fn build_chunk_scene(
        chunk_pos: ChunkPos,
        old: Option<Entity>,
        world: &nortech_core::World,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        material: &Handle<ChunkMaterial>,
        textures: &BlockTexturesRes,
        registry: &BlockRegistry,
    ) {
        if let Some(old) = old {
            commands.entity(old).despawn();
        }
        let mesh_data = build_chunk_mesh(world, textures, chunk_pos, registry);
        if mesh_data.positions.is_empty() {
            return;
        }
        let bevy_mesh = mesh_data_to_bevy(&mesh_data);
        let p = chunk_pos.origin();
        commands.spawn((
            Mesh3d(meshes.add(bevy_mesh)),
            MeshMaterial3d(material.clone()),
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

    /// Moves the chunks `WorldRes` asks to mesh into `PendingChunkMeshes`,
    /// along with the neighbours they affect.
    fn queue_chunk_meshes(
        mut world: ResMut<WorldRes>,
        mut pending: ResMut<PendingChunkMeshes>,
        query: Query<&ChunkMesh>,
    ) {
        if world.chunks_to_mesh.is_empty() && world.chunks_received.is_empty() {
            return;
        }
        let edited = std::mem::take(&mut world.chunks_to_mesh);
        let received = std::mem::take(&mut world.chunks_received);

        for pos in edited {
            pending.insert(pos);
            for neighbour in Self::neighbouring_chunks(pos) {
                if world.world.is_loaded(neighbour) {
                    pending.insert(neighbour);
                }
            }
        }

        if received.is_empty() {
            return;
        }

        let meshed: HashSet<ChunkPos> = query.iter().map(|c| c.0).collect();
        for pos in received {
            pending.insert(pos);
            for neighbour in Self::neighbouring_chunks(pos) {
                if meshed.contains(&neighbour) {
                    pending.insert(neighbour);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn build_pending_chunk_meshes(
        mut commands: Commands,
        mut meshes: ResMut<Assets<Mesh>>,
        world: Res<WorldRes>,
        mut pending: ResMut<PendingChunkMeshes>,
        chunk_material: Res<ChunkMaterialHandle>,
        query: Query<(Entity, &ChunkMesh)>,
        textures: Res<BlockTexturesRes>,
        player: Single<&Transform, With<Player>>,
        registry: Res<BlockRegistryRes>,
    ) {
        let mut entities = HashMap::new();
        for (entity, chunk) in &query {
            if world.world.is_loaded(chunk.0) {
                entities.insert(chunk.0, entity);
            } else {
                commands.entity(entity).despawn();
            }
        }

        if pending.is_empty() {
            return;
        }
        let started = Instant::now();

        let p = player.translation.floor().as_ivec3();
        let center = BlockPos::new(p.x, p.y, p.z).chunk();
        let mut order: Vec<ChunkPos> = pending.iter().copied().collect();
        order.sort_unstable_by_key(|c| {
            let (dx, dy, dz) =
                (c.x() - center.x(), c.y() - center.y(), c.z() - center.z());
            dx * dx + dy * dy + dz * dz
        });

        for pos in order {
            if started.elapsed() >= MESH_TIME_BUDGET {
                break;
            }
            pending.remove(&pos);
            if !world.world.is_loaded(pos) {
                continue;
            }
            Self::build_chunk_scene(
                pos,
                entities.get(&pos).copied(),
                &world.world,
                &mut commands,
                &mut meshes,
                &chunk_material.0,
                &textures,
                &registry,
            );
        }
    }
}

impl Plugin for ChunkRenderPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<ChunkMaterial>::default())
            .init_resource::<PendingChunkMeshes>()
            .add_systems(
                Update,
                (Self::queue_chunk_meshes, Self::build_pending_chunk_meshes)
                    .chain()
                    .run_if(resource_exists::<ChunkMaterialHandle>)
                    .in_set(ClientSet::Render),
            );
    }
}
