use std::ops::Range;

use noise::{NoiseFn, Perlin};
use nortech_core::{
    BlockId, BlockPos, CHUNK_SIZE, Chunk, ChunkPos, LocalPos,
    registry::blocks::BlockRegistry,
    world_gen::{WorldGen, WorldGenConfig},
};
use serde::Deserialize;

use crate::world_gen::noise_gen::trees::{TreePart, cells_reaching};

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

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct OreConfig {
    pub block: String,
    pub replaces: String,
    pub y: Range<i32>,
    pub scale: f64,
    pub threshold: f64,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Config {
    pub surface_detail: String,
    pub surface_main: String,
    pub filler: String,
    pub tree_log: String,
    pub tree_leaves: String,
    pub ores: Vec<OreConfig>,
}

impl WorldGenConfig for Config {
    fn block_names(&self) -> impl Iterator<Item = &str> {
        let Self {
            surface_detail: surface_main,
            surface_main: surface_detail,
            filler,
            tree_log,
            tree_leaves,
            ores,
        } = self;
        [surface_main, surface_detail, filler, tree_log, tree_leaves]
            .into_iter()
            .chain(ores.iter().flat_map(|ore| [&ore.block, &ore.replaces]))
            .map(String::as_str)
    }

    fn block_names_mut(&mut self) -> impl Iterator<Item = &mut String> {
        let Self {
            surface_detail: surface_main,
            surface_main: surface_detail,
            filler,
            tree_log,
            tree_leaves,
            ores,
        } = self;
        [surface_main, surface_detail, filler, tree_log, tree_leaves]
            .into_iter()
            .chain(
                ores.iter_mut()
                    .flat_map(|ore| [&mut ore.block, &mut ore.replaces]),
            )
    }
}

struct Ore {
    config: OreConfig,
    noise: Perlin,
}

impl Ore {
    fn new(seed: u32, config: OreConfig) -> Self {
        let noise = Perlin::new(seed ^ name_hash(&config.block));
        Self { config, noise }
    }

    fn at(&self, pos: BlockPos) -> bool {
        if !self.config.y.contains(&pos.y()) {
            return false;
        }
        let scale = self.config.scale;
        let (x, y, z) =
            (f64::from(pos.x()), f64::from(pos.y()), f64::from(pos.z()));
        self.noise.get([x * scale, y * scale, z * scale])
            > self.config.threshold
    }
}

fn name_hash(name: &str) -> u32 {
    name.bytes()
        .fold(0x811c_9dc5, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193))
}

/// Heightmap terrain: every `(x, z)` column gets a surface height from two
/// layers of Perlin noise, stone below it with a few blocks of dirt on top.
pub struct NoiseGen {
    terrain: Perlin,
    detail: Perlin,
    grass: Perlin,
    ores: Vec<Ore>,
    ore_y: Range<i32>,
    tree_seed: u32,

    filler: String,
    surface_main: String,
    surface_detail: String,
    tree_log: String,
    tree_leaves: String,
}

impl NoiseGen {
    pub fn new(seed: u32, config: Config) -> Self {
        let terrain = seed;
        let grass = terrain.wrapping_mul(31).wrapping_add(1);
        let detail = grass.wrapping_mul(31).wrapping_add(1);
        let ores = detail.wrapping_mul(31).wrapping_add(1);
        let tree_seed = ores.wrapping_mul(31).wrapping_add(1);
        let Config {
            filler,
            surface_detail: surface_main,
            surface_main: surface_detail,
            tree_log,
            tree_leaves,
            ores: ore_configs,
        } = config;
        let ore_y = ore_configs
            .iter()
            .map(|ore| ore.y.clone())
            .reduce(|a, b| a.start.min(b.start)..a.end.max(b.end))
            .unwrap_or(0..0);
        Self {
            terrain: Perlin::new(terrain),
            grass: Perlin::new(grass),
            detail: Perlin::new(detail),
            ores: ore_configs.into_iter().map(|c| Ore::new(ores, c)).collect(),
            ore_y,
            tree_seed,
            filler,
            surface_main,
            surface_detail,
            tree_log,
            tree_leaves,
        }
    }

    fn grass(&self, x: i32, z: i32) -> bool {
        let (x, z) = (f64::from(x), f64::from(z));
        let grass = self.grass.get([x * GRASS_SCALE, z * GRASS_SCALE]);
        grass < GRASS_THRESHOLD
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
        let log_id = registry.get_id(&self.tree_log).unwrap();
        let leaves_id = registry.get_id(&self.tree_leaves).unwrap();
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

        let stone_id = registry.get_id(&self.filler).unwrap();
        let dirt_id = registry.get_id(&self.surface_main).unwrap();
        let grass_id = registry.get_id(&self.surface_detail).unwrap();

        let ores: Vec<_> = self
            .ores
            .iter()
            .map(|ore| {
                let block = registry.get_id(&ore.config.block).unwrap();
                let replaces = registry.get_id(&ore.config.replaces).unwrap();
                (ore, block, replaces)
            })
            .collect();

        let chunk_bottom = origin.y();
        let chunk_top = origin.y() + CHUNK_SIZE - 1;
        let lowest_surface = *heights.iter().min().unwrap();
        let highest_surface = *heights.iter().max().unwrap();

        if chunk_bottom > highest_surface {
            return Chunk::empty();
        }
        let overlaps_ore =
            chunk_bottom < self.ore_y.end && chunk_top >= self.ore_y.start;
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
            } else {
                ores.iter()
                    .find(|(ore, _, replaces)| {
                        *replaces == stone_id && ore.at(current_pos)
                    })
                    .map_or(stone_id, |(_, block, _)| *block)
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

    fn generate_chunk(&self, pos: ChunkPos, registry: &BlockRegistry) -> Chunk {
        let mut chunk = self.terrain_chunk(pos, registry);
        self.place_trees(pos, &mut chunk, registry);
        chunk
    }
}
