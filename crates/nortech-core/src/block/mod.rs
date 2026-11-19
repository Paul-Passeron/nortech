use std::collections::HashMap;

pub use location::*;

mod location;

#[cfg(test)]
mod test;

/// Represents a block. The inner u16 field changes with the kind of block
/// it represents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BlockId(u16);

impl BlockId {
    pub const AIR: BlockId = BlockId(0);

    pub const DIRT: BlockId = BlockId(1);

    pub const STONE: BlockId = BlockId(2);
}

const CHUNK_BLOCK_COUNT: u32 = (CHUNK_SIZE * CHUNK_SIZE * CHUNK_SIZE) as u32;

/// Describes a single chunk. It contains `CHUNK_SIZE^3`
/// blocks.
pub struct Chunk {
    blocks: Box<[BlockId; CHUNK_BLOCK_COUNT as usize]>,
}

/// Describes the `World`. This is the main datastructure of the project
/// holding the chunks.
pub struct World {
    chunks: HashMap<ChunkPos, Chunk>,
}

impl Chunk {
    /// Returns the `BlockId` at `pos`. This cannot fail as `pos` is
    /// known to be within the chunk.
    pub fn get(&self, pos: LocalPos) -> BlockId {
        self.blocks[pos.index()]
    }

    /// Returns an empty chunk. All blocks will be set to `AIR`.
    pub fn empty() -> Self {
        Self {
            blocks: vec![BlockId::AIR; CHUNK_BLOCK_COUNT as usize]
                .into_boxed_slice()
                .into_array()
                .unwrap(),
        }
    }
}

impl World {
    /// Tries to get the `BlockId` at `pos`. Returns `None` if the chunk
    /// supposed to contain the block has not been generated / exists in
    /// the world described by `self`
    pub fn get_block(&self, pos: BlockPos) -> Option<BlockId> {
        let chunk_pos = pos.chunk();
        let chunk = self.chunks.get(&chunk_pos)?;
        Some(chunk.get(pos.local()))
    }

    // Like `World::get_block` but returns an air block if the chunk
    /// supposed to contain the block has not been generated / exists in
    /// the world described by `self`
    pub fn get_block_or_air(&self, pos: BlockPos) -> BlockId {
        self.get_block(pos).unwrap_or(BlockId::AIR)
    }

    /// Returns an empty world. This doesn't contain any chunk and
    /// all calls to `Self::get_block` wil therefore return `None`.
    pub fn empty() -> Self {
        Self {
            chunks: HashMap::new(),
        }
    }

    /// Tries to set the block value at `pos` but only if its containing chunk is loaded
    pub fn set_block_in_generated_chunks(&mut self, pos: BlockPos, block: BlockId) -> bool {
        let Some(chunk) = self.chunks.get_mut(&pos.chunk()) else {
            return false;
        };
        chunk.blocks[pos.local().index()] = block;
        true
    }

    /// Sets the block value at `pos`, creating a chunk with `chunk` and returning
    /// the chunk position of the generated chunk.
    pub fn set_block_with(
        &mut self,
        pos: BlockPos,
        block: BlockId,
        chunk: impl Fn(&World, ChunkPos) -> Chunk,
    ) -> Option<ChunkPos> {
        if self.set_block_in_generated_chunks(pos, block) {
            return None;
        }
        let chunk_pos = pos.chunk();
        let mut chunk = chunk(self, chunk_pos);
        chunk.blocks[pos.local().index()] = block;
        self.chunks.insert(chunk_pos, chunk);
        Some(chunk_pos)
    }

    /// Sets the block value at `pos`, creating an empty containing chunk before
    /// if needed.
    pub fn set_block(&mut self, pos: BlockPos, block: BlockId) -> Option<ChunkPos> {
        self.set_block_with(pos, block, |_, _| Chunk::empty())
    }
}
