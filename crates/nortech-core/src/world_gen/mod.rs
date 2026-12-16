use crate::{Chunk, ChunkPos, registry::blocks::BlockRegistry};

pub mod noise_gen;
pub mod superflat;

/// Config of a generator, read from a data file.
pub trait WorldGenConfig {
    /// Every block name in the config.
    fn block_names(&self) -> impl Iterator<Item = &str>;

    fn block_names_mut(&mut self) -> impl Iterator<Item = &mut String>;
}

pub trait WorldGen: Send + Sync {
    fn generate_chunk(
        &mut self,
        pos: ChunkPos,
        registry: &BlockRegistry,
    ) -> Chunk;

    fn surface_height(&self, x: i32, z: i32) -> i32;
}
