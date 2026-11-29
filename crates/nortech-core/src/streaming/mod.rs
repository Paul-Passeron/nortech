//! Which chunks a player should have around them.

use crate::{BlockPos, CHUNK_SIZE, ChunkPos};

#[cfg(test)]
mod test;

pub fn closest_chunks(pos: BlockPos, count: usize) -> Vec<ChunkPos> {
    let center = pos.chunk();

    let mut cube_radius: i32 = 0;
    while usize::try_from(2 * cube_radius + 1).unwrap().pow(3) < count {
        cube_radius += 1;
    }
    let search_radius =
        3.0_f32.sqrt().mul_add(cube_radius as f32 + 0.5, 0.5).ceil() as i32;

    let mut candidates = Vec::new();
    for dx in -search_radius..=search_radius {
        for dy in -search_radius..=search_radius {
            for dz in -search_radius..=search_radius {
                candidates.push(ChunkPos::new(
                    center.x() + dx,
                    center.y() + dy,
                    center.z() + dz,
                ));
            }
        }
    }

    candidates.sort_by_key(|&chunk| doubled_squared_distance(pos, chunk));
    candidates.truncate(count);
    candidates
}

fn doubled_squared_distance(pos: BlockPos, chunk: ChunkPos) -> i64 {
    let origin = chunk.origin();
    let d = |block: i32, chunk_origin: i32| {
        let block_center = 2 * i64::from(block) + 1;
        let chunk_center = 2 * i64::from(chunk_origin) + i64::from(CHUNK_SIZE);
        (chunk_center - block_center).pow(2)
    };
    d(pos.x(), origin.x()) + d(pos.y(), origin.y()) + d(pos.z(), origin.z())
}
