use std::collections::HashSet;

use bevy::prelude as b;

use nortech_core::{BlockPos, CHUNK_SIZE, ChunkPos, World};

use nortech_server::world_gen::{WorldGen, noise_gen::NoiseGen};

#[cfg(test)]
pub mod test;

#[derive(b::Resource)]
pub struct WorldRes {
    pub world: World,
    pub generator: Box<dyn WorldGen>,
    last_update: Option<(BlockPos, usize)>,
}

pub fn get_default_world_res() -> WorldRes {
    WorldRes {
        world: World::empty(),
        generator: Box::new(NoiseGen::new(12345)),
        last_update: None,
    }
}

/// Chunks whose loaded state changed during a call to
/// `WorldRes::generate_and_unload_chunks_around_position`, so the renderer
/// knows which meshes to spawn and despawn.
#[derive(Debug, Default)]
pub struct ChunkChanges {
    pub loaded: Vec<ChunkPos>,
    pub unloaded: Vec<ChunkPos>,
}

impl WorldRes {
    /// Keeps the `capacity` chunks closest to `position` loaded, generating the
    /// ones that were never generated, and unloads every other loaded chunk.
    /// Unloaded chunks stay in the world store.
    pub fn generate_and_unload_chunks_around_position(
        &mut self,
        position: BlockPos,
        capacity: usize,
    ) -> ChunkChanges {
        if self.last_update == Some((position, capacity)) {
            return ChunkChanges::default(); // nothing loaded, nothing unloaded
        }
        self.last_update = Some((position, capacity));

        let wanted = closest_chunks(position, capacity);
        let mut changes = ChunkChanges::default();

        let to_unload: Vec<ChunkPos> = self
            .world
            .chunks()
            .map(|(pos, _)| pos)
            .filter(|pos| !wanted.contains(pos))
            .collect();
        for pos in to_unload {
            self.world.unload_chunk(pos);
            changes.unloaded.push(pos);
        }

        for &pos in &wanted {
            if self.world.is_loaded(pos) {
                continue;
            }
            // Reload it from the store if it was generated before, otherwise
            // generate it now (which also loads it).
            if !self.world.load_chunk(pos) {
                let chunk = self.generator.generate_chunk(pos);
                self.world.add_chunk_unchecked(pos, chunk);
            }
            changes.loaded.push(pos);
        }

        changes
    }
}

fn closest_chunks(position: BlockPos, count: usize) -> HashSet<ChunkPos> {
    let center = position.chunk();

    let mut cube_radius: i32 = 0;
    while usize::try_from(2 * cube_radius + 1).unwrap().pow(3) < count {
        cube_radius += 1;
    }
    let search_radius = 3.0_f32.sqrt().mul_add(cube_radius as f32 + 0.5, 0.5).ceil() as i32;

    let player = [
        2 * i64::from(position.x()) + 1,
        2 * i64::from(position.y()) + 1,
        2 * i64::from(position.z()) + 1,
    ];
    let squared_distance_to_player = |chunk: ChunkPos| {
        let origin = chunk.origin();
        let chunk_center = [
            2 * i64::from(origin.x()) + i64::from(CHUNK_SIZE),
            2 * i64::from(origin.y()) + i64::from(CHUNK_SIZE),
            2 * i64::from(origin.z()) + i64::from(CHUNK_SIZE),
        ];
        (0..3)
            .map(|i| (chunk_center[i] - player[i]).pow(2))
            .sum::<i64>()
    };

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
    candidates.sort_by_key(|&chunk| squared_distance_to_player(chunk));
    candidates.into_iter().take(count).collect()
}
