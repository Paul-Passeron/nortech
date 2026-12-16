use std::iter::repeat_n;

use serde::Deserialize;

use crate::{
    BlockId, CHUNK_SIZE, Chunk, ChunkPos,
    registry::blocks::BlockRegistry,
    world_gen::{WorldGen, WorldGenConfig},
};

#[cfg(test)]
mod test;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct LayerConfig {
    pub block: String,
    /// How many blocks thick the layer is.
    pub count: u16,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Config {
    /// From bottom to top, starting at `y = 0`.
    pub layers: Vec<LayerConfig>,
}

impl WorldGenConfig for Config {
    fn block_names(&self) -> impl Iterator<Item = &str> {
        self.layers.iter().map(|layer| layer.block.as_str())
    }

    fn block_names_mut(&mut self) -> impl Iterator<Item = &mut String> {
        self.layers.iter_mut().map(|layer| &mut layer.block)
    }
}

/// The same layers of blocks everywhere, with nothing above or below.
pub struct Superflat {
    /// Name of the block at each height, starting at `y = 0`.
    blocks: Vec<String>,
}

impl Superflat {
    pub fn new(config: Config) -> Self {
        let blocks = config
            .layers
            .into_iter()
            .flat_map(|layer| repeat_n(layer.block, layer.count.into()))
            .collect();
        Self { blocks }
    }

    fn block_at(&self, y: i32, registry: &BlockRegistry) -> BlockId {
        usize::try_from(y)
            .ok()
            .and_then(|y| self.blocks.get(y))
            .map_or(BlockId::AIR, |name| registry.get_id(name).unwrap())
    }
}

impl WorldGen for Superflat {
    fn generate_chunk(
        &mut self,
        pos: ChunkPos,
        registry: &BlockRegistry,
    ) -> Chunk {
        let bottom = pos.origin().y();
        let slice: [BlockId; CHUNK_SIZE as usize] =
            std::array::from_fn(|y| self.block_at(bottom + y as i32, registry));
        Chunk::from_function(|local| slice[local.y() as usize])
    }

    fn surface_height(&self, _x: i32, _z: i32) -> i32 {
        self.blocks.len() as i32 - 1
    }
}
