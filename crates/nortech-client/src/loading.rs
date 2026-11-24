use bevy::prelude::*;
use nortech_core::{BlockPos, ChunkPos};

use crate::player::Player;

#[allow(unused)]
fn get_player_block_pos(player: &Single<&Transform, With<Player>>) -> BlockPos {
    BlockPos::new(
        player.translation.x as i32,
        player.translation.y as i32,
        player.translation.z as i32,
    )
}

#[allow(unused)]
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
