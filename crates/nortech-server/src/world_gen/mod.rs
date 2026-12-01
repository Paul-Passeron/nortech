use nortech_core::{Chunk, ChunkPos, registry::blocks::BlockRegistry};

pub mod noise_gen;
pub mod superflat;

pub trait WorldGen: Send + Sync {
    fn generate_chunk(
        &mut self,
        pos: ChunkPos,
        registry: &BlockRegistry,
    ) -> Chunk;

    fn surface_height(&self, x: i32, z: i32) -> i32;
}
