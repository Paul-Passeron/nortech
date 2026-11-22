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
    pub const AIR: Self = Self(0);
    pub const DIRT: Self = Self(1);
    pub const STONE: Self = Self(2);

    pub fn get_texture_id(&self) -> u32 {
        self.0 as u32
    }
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

    /// Sets `block` at `pos` and returns the block it replaced.
    pub fn set(&mut self, pos: LocalPos, block: BlockId) -> BlockId {
        let res = self.blocks[pos.index()];
        self.blocks[pos.index()] = block;
        res
    }

    /// Returns an empty chunk. All blocks will be set to `AIR`.
    pub fn empty() -> Self {
        Self {
            // We are using a vec here so the array isn't created on the stack and then
            // moved in the box, as would `Box::new([...])`.
            blocks: vec![BlockId::AIR; CHUNK_BLOCK_COUNT as usize]
                .into_boxed_slice()
                .into_array()
                .unwrap(),
        }
    }

    /// Creates a chunk from `f` where `f` returns the block corresponding to the
    /// local position within the chunk.
    pub fn from_function(mut f: impl FnMut(LocalPos) -> BlockId) -> Self {
        let mut this = Self::empty();
        for pos in LocalPos::all() {
            this.set(pos, f(pos));
        }
        this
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

    /// Removes chunk at `at`. If there was no chunk to remove `None` is eturned,
    /// otherwise the removed chunk is.
    ///
    /// This method is to be called everytime you want to remove a chunk as it
    /// may have side effects you don't want to ignore on the world.
    pub fn remove_chunk(&mut self, at: ChunkPos) -> Option<Chunk> {
        self.chunks.remove(&at)
    }

    /// Adds or replace the chunk at `pos`. If a chunk was replaced, it is returned.
    pub fn add_or_replace_chunk(&mut self, pos: ChunkPos, chunk: Chunk) -> Option<Chunk> {
        let res = self.remove_chunk(pos);
        self.add_chunk_unchecked(pos, chunk);
        res
    }

    /// Adds chunk `chunk` at `pos`. Does not care about whether the chunk
    /// was already populated or not.
    ///
    /// This method or one that supersedes it (`World::add_or_replace_chunk`,
    /// `World::add_chunk`) is to be called everytime you want to add a chunk
    /// as it may have side effects you don't want to ignore on the world.
    pub fn add_chunk_unchecked(&mut self, pos: ChunkPos, chunk: Chunk) {
        self.chunks.insert(pos, chunk);
    }

    /// Adds chunk `chunk` at `pos`. Gives back the chunk if it couldn't be added
    pub fn add_chunk(&mut self, pos: ChunkPos, chunk: Chunk) -> Result<(), Chunk> {
        if self.chunks.contains_key(&pos) {
            return Err(chunk);
        }
        self.add_chunk_unchecked(pos, chunk);
        Ok(())
    }

    /// Sets the block value at `pos`, creating a chunk with `chunk` and returning
    /// the chunk position of the generated chunk.
    pub fn set_block_with(
        &mut self,
        pos: BlockPos,
        block: BlockId,
        chunk: impl Fn(&Self, ChunkPos) -> Chunk,
    ) -> Option<ChunkPos> {
        // Try to set the block if its chunk is already generated
        if self.set_block_in_generated_chunks(pos, block) {
            return None;
        }

        // Otherwise, we create the chunk, set the block and register it into
        // the world
        let chunk_pos = pos.chunk();
        let mut chunk = chunk(self, chunk_pos);
        chunk.blocks[pos.local().index()] = block;
        self.add_chunk_unchecked(chunk_pos, chunk);
        Some(chunk_pos)
    }

    /// Sets the block value at `pos`, creating an empty containing chunk before
    /// if needed.
    pub fn set_block(&mut self, pos: BlockPos, block: BlockId) -> Option<ChunkPos> {
        self.set_block_with(pos, block, |_, _| Chunk::empty())
    }

    /// Get an iterator over the chunks loaded in the world, along with their
    /// position.
    pub fn chunks<'a>(&'a self) -> impl Iterator<Item = (ChunkPos, &'a Chunk)> {
        self.chunks.iter().map(|(k, v)| (*k, v))
    }
}
