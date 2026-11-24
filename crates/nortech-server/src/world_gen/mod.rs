use nortech_core::{Chunk, ChunkPos};

pub mod noise_gen;
pub mod superflat;

pub trait WorldGen: Send + Sync {
    fn generate_chunk(&mut self, pos: ChunkPos) -> Chunk;

    fn surface_height(&self, x: i32, z: i32) -> i32;
}
