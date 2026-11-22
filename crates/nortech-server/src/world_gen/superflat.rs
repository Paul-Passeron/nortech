use nortech_core::{BlockId, CHUNK_SIZE, Chunk};

use crate::world_gen::WorldGen;

pub struct Superflat {
    slice: [BlockId; CHUNK_SIZE as usize],
}

impl Default for Superflat {
    fn default() -> Self {
        Self {
            slice: [
                BlockId::STONE,
                BlockId::STONE,
                BlockId::STONE,
                BlockId::STONE,
                BlockId::STONE,
                BlockId::STONE,
                BlockId::STONE,
                BlockId::DIRT,
                BlockId::AIR,
                BlockId::AIR,
                BlockId::AIR,
                BlockId::AIR,
                BlockId::AIR,
                BlockId::AIR,
                BlockId::AIR,
                BlockId::AIR,
            ],
        }
    }
}

impl WorldGen for Superflat {
    fn generate_chunk(&mut self, _: nortech_core::ChunkPos) -> Chunk {
        Chunk::from_function(|local| self.slice[local.y() as usize])
    }
}
