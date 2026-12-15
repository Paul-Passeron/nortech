use noise::{NoiseFn, Perlin};
use nortech_core::{
    BlockId, BlockPos, CHUNK_SIZE, Chunk, ChunkPos, LocalPos,
    registry::blocks::BlockRegistry,
};

use crate::world_gen::{
    WorldGen,
    noise_gen::trees::{TreePart, cells_reaching},
};

#[cfg(test)]
mod test;

mod trees;

const BASE_HEIGHT: i32 = 8;

const DETAIL_AMPLITUDE: f64 = 3.0;
const DETAIL_SCALE: f64 = 1.0 / 13.0;

const TERRAIN_AMPLITUDE: f64 = 20.0;
const TERRAIN_SCALE: f64 = 1.0 / 97.0;

const DIRT_DEPTH: i32 = 3;

const GRASS_SCALE: f64 = 1.0 / 9.70;
const GRASS_THRESHOLD: f64 = 0.2;

const COLUMN_COUNT: usize = (CHUNK_SIZE * CHUNK_SIZE) as usize;

const IRON_ORE_SCALE: f64 = 1.0 / 5.0;

/// Iron ore spawns in stone with `MIN_IRON_ORE_SPAWN <= y <
/// MAX_IRON_ORE_SPAWN`.
const MAX_IRON_ORE_SPAWN: i32 = -10;
const MIN_IRON_ORE_SPAWN: i32 = -40;

/// Iron ore spawns where its noise is above this. Perlin noise is centered on
/// 0, so the higher this is, the rarer and smaller the veins.
const IRON_ORE_THRESHOLD: f64 = 0.6;

const COAL_ORE_SCALE: f64 = 1.0 / 3.0;

const MAX_COAL_ORE_SPAWN: i32 = -10;
const MIN_COAL_ORE_SPAWN: i32 = -40;

const COAL_ORE_THRESHOLD: f64 = 0.5;

pub struct Config {
    pub surface_main: BlockId,
    pub surface_detail: BlockId,
    pub filler: BlockId,
    pub tree_log: BlockId,
    pub tree_leave: BlockId,
    pub ores: Vec<BlockId>,
}

/// Heightmap terrain: every `(x, z)` column gets a surface height from two
/// layers of Perlin noise, stone below it with a few blocks of dirt on top.
pub struct NoiseGen {
    /// Large, smooth hills.
    terrain: Perlin,
    /// Small bumps on top of the hills.
    detail: Perlin,
    // Chooses whether to use grass or dirt for the terrain
    grass: Perlin,
    /// Where iron ore veins are.
    iron_ore: Perlin,
    /// Where coal ore veins are.
    coal_ore: Perlin,

    /// Seed of the tree hash (see `trees`).
    tree_seed: u32,
}

impl NoiseGen {
    pub fn new(seed: u32) -> Self {
        let terrain = seed;
        let grass = terrain.wrapping_mul(31).wrapping_add(1);
        let detail = grass.wrapping_mul(31).wrapping_add(1);
        let iron_ore = detail.wrapping_mul(31).wrapping_add(1);
        let coal_ore = iron_ore.wrapping_mul(31).wrapping_add(1);
        let tree_seed = coal_ore.wrapping_mul(31).wrapping_add(1);
        Self {
            terrain: Perlin::new(terrain),
            grass: Perlin::new(grass),
            detail: Perlin::new(detail),
            iron_ore: Perlin::new(iron_ore),
            coal_ore: Perlin::new(coal_ore),
            tree_seed,
        }
    }

    fn grass(&self, x: i32, z: i32) -> bool {
        let (x, z) = (f64::from(x), f64::from(z));
        let grass = self.grass.get([x * GRASS_SCALE, z * GRASS_SCALE]);
        grass < GRASS_THRESHOLD
    }

    fn iron_ore(&self, pos: BlockPos) -> bool {
        if !(MIN_IRON_ORE_SPAWN..MAX_IRON_ORE_SPAWN).contains(&pos.y()) {
            return false;
        }
        let (x, y, z) =
            (f64::from(pos.x()), f64::from(pos.y()), f64::from(pos.z()));
        let ore = self.iron_ore.get([
            x * IRON_ORE_SCALE,
            y * IRON_ORE_SCALE,
            z * IRON_ORE_SCALE,
        ]);
        ore > IRON_ORE_THRESHOLD
    }

    fn coal_ore(&self, pos: BlockPos) -> bool {
        if !(MIN_COAL_ORE_SPAWN..MAX_COAL_ORE_SPAWN).contains(&pos.y()) {
            return false;
        }
        let (x, y, z) =
            (f64::from(pos.x()), f64::from(pos.y()), f64::from(pos.z()));
        let ore = self.coal_ore.get([
            x * COAL_ORE_SCALE,
            y * COAL_ORE_SCALE,
            z * COAL_ORE_SCALE,
        ]);
        ore > COAL_ORE_THRESHOLD
    }
}

const fn column_index(x: u32, z: u32) -> usize {
    (x + z * CHUNK_SIZE as u32) as usize
}

impl NoiseGen {
    fn trees_reaching(
        &self,
        pos: ChunkPos,
    ) -> impl Iterator<Item = (i32, i32, i32, i32)> + '_ {
        let origin = pos.origin();
        let cells_x = cells_reaching(origin.x(), origin.x() + CHUNK_SIZE - 1);
        let cells_z = cells_reaching(origin.z(), origin.z() + CHUNK_SIZE - 1);
        cells_x
            .flat_map(move |cx| cells_z.clone().map(move |cz| (cx, cz)))
            .filter_map(|(cx, cz)| trees::candidate(self.tree_seed, cx, cz))
            .filter(|tree| self.grass(tree.x, tree.z))
            .map(|tree| {
                let base_y = self.surface_height(tree.x, tree.z) + 1;
                (tree.x, base_y, tree.z, tree.trunk_height)
            })
    }

    fn place_trees(
        &self,
        pos: ChunkPos,
        chunk: &mut Chunk,
        registry: &BlockRegistry,
    ) {
        let log_id = registry.get_id("nortech:log").unwrap();
        let leaves_id = registry.get_id("nortech:leaves").unwrap();
        let chunk_bottom = pos.origin().y();
        let chunk_top = chunk_bottom + CHUNK_SIZE - 1;

        for (x, base_y, z, trunk_height) in self.trees_reaching(pos) {
            if base_y > chunk_top || base_y + trunk_height < chunk_bottom {
                continue;
            }
            for ((dx, dy, dz), part) in trees::shape(trunk_height) {
                let block = BlockPos::new(x + dx, base_y + dy, z + dz);
                if block.chunk() != pos {
                    continue;
                }
                let local = block.local();
                if chunk.get(local) != BlockId::AIR {
                    continue;
                }
                let id = match part {
                    TreePart::Log => log_id,
                    TreePart::Leaves => leaves_id,
                };
                chunk.set(local, id);
            }
        }
    }

    fn terrain_chunk(&self, pos: ChunkPos, registry: &BlockRegistry) -> Chunk {
        let origin = pos.origin();

        let mut heights = [0; COLUMN_COUNT];
        for x in 0..CHUNK_SIZE {
            for z in 0..CHUNK_SIZE {
                heights[column_index(x as u32, z as u32)] =
                    self.surface_height(origin.x() + x, origin.z() + z);
            }
        }

        let stone_id = registry.get_id("nortech:stone").unwrap();
        let dirt_id = registry.get_id("nortech:dirt").unwrap();
        let grass_id = registry.get_id("nortech:grass").unwrap();
        let iron_ore_id = registry.get_id("nortech:iron_ore").unwrap();
        let coal_ore_id = registry.get_id("nortech:coal_ore").unwrap();

        let chunk_bottom = origin.y();
        let chunk_top = origin.y() + CHUNK_SIZE - 1;
        let lowest_surface = *heights.iter().min().unwrap();
        let highest_surface = *heights.iter().max().unwrap();

        if chunk_bottom > highest_surface {
            return Chunk::empty();
        }
        let overlaps_ore = chunk_bottom < MAX_IRON_ORE_SPAWN
            && chunk_top >= MIN_IRON_ORE_SPAWN;
        if chunk_top <= lowest_surface - DIRT_DEPTH && !overlaps_ore {
            return Chunk::from_function(|_| stone_id);
        }

        Chunk::from_function(|local: LocalPos| {
            let surface = heights[column_index(local.x(), local.z())];
            let current_pos = pos + local;
            let y = current_pos.y();
            if y > surface {
                BlockId::AIR
            } else if y > surface - DIRT_DEPTH {
                let grass = self.grass((pos + local).x(), (pos + local).z());
                if grass { grass_id } else { dirt_id }
            } else if self.iron_ore(current_pos) {
                iron_ore_id
            } else if self.coal_ore(current_pos) {
                coal_ore_id
            } else {
                stone_id
            }
        })
    }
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
        let mut chunk = self.terrain_chunk(pos, registry);
        self.place_trees(pos, &mut chunk, registry);
        chunk
    }
}
