use noise::{NoiseFn, Perlin};
use nortech_core::{
    BlockId, CHUNK_SIZE, Chunk, ChunkPos, LocalPos, registry::BlockRegistry,
};

use crate::world_gen::WorldGen;

/// Heightmap terrain: every `(x, z)` column gets a surface height from two
/// layers of Perlin noise, stone below it with a few blocks of dirt on top.
pub struct NoiseGen {
    /// Large, smooth hills.
    terrain: Perlin,
    /// Small bumps on top of the hills.
    detail: Perlin,
    // Chooses whether to use grass or dirt for the terrain
    grass: Perlin,
}

impl NoiseGen {
    pub fn new(seed: u32) -> Self {
        let terrain = seed;
        let grass = terrain.wrapping_mul(31).wrapping_add(1);
        let detail = grass.wrapping_mul(31).wrapping_add(1);
        Self {
            // Wrapping so big seeds don't overflow (which panics in debug).
            terrain: Perlin::new(terrain),
            grass: Perlin::new(grass),
            detail: Perlin::new(detail),
        }
    }

    fn grass(&self, x: i32, z: i32) -> bool {
        let (x, z) = (f64::from(x), f64::from(z));
        let grass = self.grass.get([x * GRASS_SCALE, z * GRASS_SCALE]);
        grass < GRASS_THRESHOLD
    }
}

const BASE_HEIGHT: i32 = 8;
const TERRAIN_AMPLITUDE: f64 = 20.0;
const TERRAIN_SCALE: f64 = 1.0 / 97.0;
const GRASS_SCALE: f64 = 1.0 / 9.70;
const DETAIL_AMPLITUDE: f64 = 3.0;
const DETAIL_SCALE: f64 = 1.0 / 13.0;
const DIRT_DEPTH: i32 = 3;
const GRASS_THRESHOLD: f64 = 0.2;

const COLUMN_COUNT: usize = (CHUNK_SIZE * CHUNK_SIZE) as usize;

const fn column_index(x: u32, z: u32) -> usize {
    (x + z * CHUNK_SIZE as u32) as usize
}

impl WorldGen for NoiseGen {
    fn surface_height(&self, x: i32, z: i32) -> i32 {
        let (x, z) = (f64::from(x), f64::from(z));
        let terrain = self.terrain.get([x * TERRAIN_SCALE, z * TERRAIN_SCALE]);
        let detail = self.detail.get([x * DETAIL_SCALE, z * DETAIL_SCALE]);
        let height =
            terrain.mul_add(TERRAIN_AMPLITUDE, detail * DETAIL_AMPLITUDE);
        BASE_HEIGHT + height.round() as i32
    }

    fn generate_chunk(
        &mut self,
        pos: ChunkPos,
        registry: &BlockRegistry,
    ) -> Chunk {
        let origin = pos.origin();

        let mut heights = [0; COLUMN_COUNT];
        for x in 0..CHUNK_SIZE {
            for z in 0..CHUNK_SIZE {
                heights[column_index(x as u32, z as u32)] =
                    self.surface_height(origin.x() + x, origin.z() + z);
            }
        }

        let stone_id = registry.get_id("stone").unwrap();
        let dirt_id = registry.get_id("dirt").unwrap();
        let grass_id = registry.get_id("grass").unwrap();

        let chunk_bottom = origin.y();
        let chunk_top = origin.y() + CHUNK_SIZE - 1;
        let lowest_surface = *heights.iter().min().unwrap();
        let highest_surface = *heights.iter().max().unwrap();

        if chunk_bottom > highest_surface {
            return Chunk::empty();
        }
        if chunk_top <= lowest_surface - DIRT_DEPTH {
            return Chunk::from_function(|_| stone_id);
        }

        Chunk::from_function(|local: LocalPos| {
            let surface = heights[column_index(local.x(), local.z())];
            let y = (pos + local).y();
            if y > surface {
                BlockId::AIR
            } else if y > surface - DIRT_DEPTH {
                let grass = self.grass((pos + local).x(), (pos + local).z());
                if grass { grass_id } else { dirt_id }
            } else {
                stone_id
            }
        })
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn same_seed_same_chunk() {
        let pos = ChunkPos::new(3, 0, -2);
        let r = BlockRegistry::default();
        let a = NoiseGen::new(42).generate_chunk(pos, &r);
        let b = NoiseGen::new(42).generate_chunk(pos, &r);
        assert!(LocalPos::all().all(|p| a.get(p) == b.get(p)));
    }

    #[test]
    fn columns_are_air_above_dirt_above_stone() {
        let mut generator = NoiseGen::new(7);
        let r = BlockRegistry::default();
        for chunk_y in -3..=3 {
            let pos = ChunkPos::new(1, chunk_y, 1);
            let chunk = generator.generate_chunk(pos, &r);
            for p in LocalPos::all() {
                let surface =
                    generator.surface_height((pos + p).x(), (pos + p).z());
                let y = (pos + p).y();
                let expected = if y > surface {
                    vec![BlockId::AIR]
                } else if y > surface - DIRT_DEPTH {
                    vec![r.get_id("dirt").unwrap(), r.get_id("grass").unwrap()]
                } else {
                    vec![r.get_id("stone").unwrap()]
                };
                assert!(expected.contains(&chunk.get(p)));
            }
        }
    }

    #[test]
    fn surface_is_continuous_across_chunk_borders() {
        let generator = NoiseGen::new(1234);
        // Neighbouring columns never differ by more than a couple of blocks,
        // including across chunk borders (x = 15 -> 16).
        for x in -64..64 {
            let step = (generator.surface_height(x + 1, 5)
                - generator.surface_height(x, 5))
            .abs();
            assert!(step <= 2, "cliff of {step} blocks at x = {x}");
        }
    }

    #[test]
    fn big_seeds_do_not_overflow() {
        let _ = NoiseGen::new(u32::MAX);
    }
}
