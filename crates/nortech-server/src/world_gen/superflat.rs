use nortech_core::{BlockId, CHUNK_SIZE, Chunk, ChunkPos};

use crate::world_gen::WorldGen;

pub struct Superflat {
    slice: [BlockId; CHUNK_SIZE as usize],
}

impl Default for Superflat {
    fn default() -> Self {
        Self::empty().stack(BlockId::DIRT, 7).stack(BlockId::DIRT, 1)
    }
}

impl Superflat {
    pub const fn empty() -> Self {
        Self { slice: [BlockId::AIR; CHUNK_SIZE as usize] }
    }

    pub const fn set(&mut self, block: BlockId, height: usize) -> bool {
        if height >= CHUNK_SIZE as usize {
            return false;
        }
        self.slice[height] = block;
        true
    }

    #[must_use]
    pub fn stack(mut self, block: BlockId, height: usize) -> Self {
        let mut air: usize = (CHUNK_SIZE - 1) as usize;
        while air > 0 && self.slice[air] == BlockId::AIR {
            air -= 1;
        }
        for i in air..height.min(CHUNK_SIZE as usize) {
            self.set(block, i);
        }
        self
    }
}

impl WorldGen for Superflat {
    fn generate_chunk(&mut self, pos: ChunkPos) -> Chunk {
        if pos.y() != 0 {
            Chunk::empty()
        } else {
            Chunk::from_function(|local| self.slice[local.y() as usize])
        }
    }

    fn surface_height(&self, _x: i32, _z: i32) -> i32 {
        self.slice
            .iter()
            .rposition(|&block| block != BlockId::AIR)
            .map_or(-1, |y| y as i32)
    }
}
