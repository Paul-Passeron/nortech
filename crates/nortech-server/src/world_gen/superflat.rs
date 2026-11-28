use std::array;

use nortech_core::{
    BlockId, CHUNK_SIZE, Chunk, ChunkPos, registry::BlockRegistry,
};

use crate::world_gen::WorldGen;

pub struct Superflat {
    slice: [Option<String>; CHUNK_SIZE as usize],
}

impl Default for Superflat {
    fn default() -> Self {
        Self::empty().stack(Some("dirt"), 7).stack(Some("grass"), 1)
    }
}

impl Superflat {
    pub fn empty() -> Self {
        Self { slice: array::from_fn(|_| None) }
    }

    pub fn set(
        &mut self,
        block: Option<impl Into<String>>,
        height: usize,
    ) -> bool {
        if height >= CHUNK_SIZE as usize {
            return false;
        }
        self.slice[height] = block.map(Into::into);
        true
    }

    #[must_use]
    pub fn stack(
        mut self,
        block: Option<impl Into<String> + Clone>,
        height: usize,
    ) -> Self {
        let mut air: usize = (CHUNK_SIZE - 1) as usize;
        while air > 0 && self.slice[air].is_none() {
            air -= 1;
        }
        for i in air..height.min(CHUNK_SIZE as usize) {
            self.set(block.clone(), i);
        }
        self
    }
}

impl WorldGen for Superflat {
    fn generate_chunk(
        &mut self,
        pos: ChunkPos,
        registry: &BlockRegistry,
    ) -> Chunk {
        if pos.y() != 0 {
            Chunk::empty()
        } else {
            Chunk::from_function(|local| {
                self.slice[local.y() as usize]
                    .as_ref()
                    .map_or(BlockId::AIR, |name| registry.get_id(name).unwrap())
            })
        }
    }

    fn surface_height(&self, _x: i32, _z: i32) -> i32 {
        self.slice.iter().rposition(Option::is_some).map_or(-1, |y| y as i32)
    }
}
