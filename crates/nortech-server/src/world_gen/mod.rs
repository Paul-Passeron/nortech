use nortech_core::{Chunk, ChunkPos};

pub trait WorldGen {
    fn generate_chunk(&mut self, pos: ChunkPos) -> Chunk;
}
