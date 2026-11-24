use bevy::{platform::collections::HashSet, prelude::*};
use nortech_core::{BlockPos, ChunkPos};

use crate::{ChunkMaterialHandle, ChunkMesh, Player, setup_chunk_scene, world::WorldRes};

fn get_player_block_pos(player: &Single<&Transform, With<Player>>) -> BlockPos {
    BlockPos::new(
        player.translation.x as i32,
        player.translation.y as i32,
        player.translation.z as i32,
    )
}

pub fn load_and_unload_chunks_around_player(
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

    let loaded: HashSet<ChunkPos> = changes.loaded.iter().copied().collect();
    let to_remesh: HashSet<ChunkPos> = loaded
        .iter()
        .flat_map(|&pos| face_neighbors(pos))
        .filter(|pos| !loaded.contains(pos) && world.world.is_loaded(*pos))
        .collect();

    let to_despawn: HashSet<ChunkPos> =
        changes.unloaded.iter().chain(&to_remesh).copied().collect();
    for (entity, ChunkMesh(pos)) in query {
        if to_despawn.contains(pos) {
            commands.entity(entity).despawn();
        }
    }

    for chunk_pos in loaded.into_iter().chain(to_remesh) {
        setup_chunk_scene(
            chunk_pos,
            &world.world,
            &mut commands,
            &mut meshes,
            chunk_material.0.clone(),
        );
    }
}

const fn face_neighbors(pos: ChunkPos) -> [ChunkPos; 6] {
    let (x, y, z) = (pos.x(), pos.y(), pos.z());
    [
        ChunkPos::new(x + 1, y, z),
        ChunkPos::new(x - 1, y, z),
        ChunkPos::new(x, y + 1, z),
        ChunkPos::new(x, y - 1, z),
        ChunkPos::new(x, y, z + 1),
        ChunkPos::new(x, y, z - 1),
    ]
}
