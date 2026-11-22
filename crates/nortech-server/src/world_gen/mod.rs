use nortech_core::{Chunk, ChunkPos};

pub mod superflat;

pub trait WorldGen {
    fn generate_chunk(&mut self, pos: ChunkPos) -> Chunk;
}
