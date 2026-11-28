use std::collections::{HashMap, HashSet};

pub use location::*;
use serde::{Deserialize, Serialize};

use crate::registry::BlockRegistry;

mod location;
pub mod raycast;

#[cfg(test)]
mod test;

/// Represents a block. The inner u16 field changes with the kind of block
/// it represents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BlockId(pub(crate) u16);

impl BlockId {
    pub const AIR: Self = Self(0);

    pub fn get_texture_id(&self) -> u32 {
        u32::from(self.0)
    }

    /// Whether entities collide with this block. Only air isn't solid for now;
    /// this becomes data-driven with the block registry (M8).
    pub fn is_solid(self, registry: &BlockRegistry) -> bool {
        if self.0 == Self::AIR.0 {
            return false;
        }
        let Some(def) = registry.get_from_id(self) else {
            return false;
        };

        def.solid
    }
}

const CHUNK_BLOCK_COUNT: u32 = (CHUNK_SIZE * CHUNK_SIZE * CHUNK_SIZE) as u32;

/// Describes a single chunk. It contains `CHUNK_SIZE^3`
/// blocks.
#[derive(Clone)]
pub struct Chunk {
    blocks: Box<[BlockId; CHUNK_BLOCK_COUNT as usize]>,
}

// Serialized as a plain sequence of `BlockId`s. Deserialization goes through
// a `Vec` so the (large) block array is built on the heap, like
// `Chunk::empty`, rather than on the stack.
impl Serialize for Chunk {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.collect_seq(self.blocks.iter())
    }
}

impl<'de> Deserialize<'de> for Chunk {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let blocks = Vec::<BlockId>::deserialize(deserializer)?;
        let len = blocks.len();
        let blocks = blocks.into_boxed_slice().into_array().map_err(|_| {
            serde::de::Error::invalid_length(
                len,
                &"exactly CHUNK_BLOCK_COUNT blocks",
            )
        })?;
        Ok(Self { blocks })
    }
}

/// Every chunk that has been generated so far, whether it is loaded or not.
#[derive(Default)]
pub struct WorldStore {
    chunks: HashMap<ChunkPos, Chunk>,
}

/// Describes the `World`. This is the main datastructure of the project
/// holding the chunks.
///
/// Invariant: every position in `loaded_chunks` has a chunk in `store`.
pub struct World {
    /// Chunks currently loaded (simulated / rendered). A subset of the store.
    loaded_chunks: HashSet<ChunkPos>,
    store: WorldStore,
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
            // We are using a vec here so the array isn't created on the stack
            // and then moved in the box, as would `Box::new([...])`.
            blocks: vec![BlockId::AIR; CHUNK_BLOCK_COUNT as usize]
                .into_boxed_slice()
                .into_array()
                .unwrap(),
        }
    }

    /// Creates a chunk from `f` where `f` returns the block corresponding to
    /// the local position within the chunk.
    pub fn from_function(mut f: impl FnMut(LocalPos) -> BlockId) -> Self {
        let mut this = Self::empty();
        for pos in LocalPos::all() {
            this.set(pos, f(pos));
        }
        this
    }
}

impl WorldStore {
    /// Returns an empty store.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the chunk at `pos`, if it has been generated.
    pub fn get(&self, pos: ChunkPos) -> Option<&Chunk> {
        self.chunks.get(&pos)
    }

    /// Returns the chunk at `pos` mutably, if it has been generated.
    pub fn get_mut(&mut self, pos: ChunkPos) -> Option<&mut Chunk> {
        self.chunks.get_mut(&pos)
    }

    /// Returns whether a chunk has been generated at `pos`.
    pub fn contains(&self, pos: ChunkPos) -> bool {
        self.chunks.contains_key(&pos)
    }

    /// Stores `chunk` at `pos`, returning the chunk it replaced, if any.
    pub fn insert(&mut self, pos: ChunkPos, chunk: Chunk) -> Option<Chunk> {
        self.chunks.insert(pos, chunk)
    }

    /// Removes and returns the chunk at `pos`, if any.
    pub fn remove(&mut self, pos: ChunkPos) -> Option<Chunk> {
        self.chunks.remove(&pos)
    }

    /// Number of generated chunks.
    pub fn len(&self) -> usize {
        self.chunks.len()
    }

    /// Returns whether no chunk has been generated yet.
    pub fn is_empty(&self) -> bool {
        self.chunks.is_empty()
    }

    /// Iterator over every generated chunk, along with its position.
    pub fn iter(&self) -> impl Iterator<Item = (ChunkPos, &Chunk)> {
        self.chunks.iter().map(|(pos, chunk)| (*pos, chunk))
    }
}

impl World {
    /// Tries to get the `BlockId` at `pos`. Returns `None` if the chunk
    /// supposed to contain the block has not been generated / exists in
    /// the world described by `self`. Works whether the chunk is loaded or not.
    pub fn get_block(&self, pos: BlockPos) -> Option<BlockId> {
        let chunk = self.store.get(pos.chunk())?;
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
        Self { loaded_chunks: HashSet::new(), store: WorldStore::new() }
    }

    /// Tries to set the block value at `pos` but only if its containing chunk
    /// has been generated (loaded or not).
    pub fn set_block_in_generated_chunks(
        &mut self,
        pos: BlockPos,
        block: BlockId,
    ) -> bool {
        let Some(chunk) = self.store.get_mut(pos.chunk()) else {
            return false;
        };
        chunk.set(pos.local(), block);
        true
    }

    /// Removes chunk at `at` from the world entirely (store and loaded set). If
    /// there was no chunk to remove `None` is returned, otherwise the removed
    /// chunk is. To stop rendering / simulating a chunk while keeping it, use
    /// `World::unload_chunk` instead.
    ///
    /// This method is to be called everytime you want to remove a chunk as it
    /// may have side effects you don't want to ignore on the world.
    pub fn remove_chunk(&mut self, at: ChunkPos) -> Option<Chunk> {
        self.loaded_chunks.remove(&at);
        self.store.remove(at)
    }

    /// Adds or replace the chunk at `pos`. If a chunk was replaced, it is
    /// returned.
    pub fn add_or_replace_chunk(
        &mut self,
        pos: ChunkPos,
        chunk: Chunk,
    ) -> Option<Chunk> {
        let res = self.remove_chunk(pos);
        self.add_chunk_unchecked(pos, chunk);
        res
    }

    /// Adds chunk `chunk` at `pos` and loads it. Does not care about whether
    /// the chunk was already populated or not.
    ///
    /// This method or one that supersedes it (`World::add_or_replace_chunk`,
    /// `World::add_chunk`) is to be called everytime you want to add a chunk
    /// as it may have side effects you don't want to ignore on the world.
    pub fn add_chunk_unchecked(&mut self, pos: ChunkPos, chunk: Chunk) {
        self.store.insert(pos, chunk);
        self.loaded_chunks.insert(pos);
    }

    /// Adds chunk `chunk` at `pos`. Gives back the chunk if it couldn't be
    /// added
    pub fn add_chunk(
        &mut self,
        pos: ChunkPos,
        chunk: Chunk,
    ) -> Result<(), Chunk> {
        if self.store.contains(pos) {
            return Err(chunk);
        }
        self.add_chunk_unchecked(pos, chunk);
        Ok(())
    }

    /// Sets the block value at `pos`, creating a chunk with `chunk` and
    /// returning the chunk position of the generated chunk.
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
        chunk.set(pos.local(), block);
        self.add_chunk_unchecked(chunk_pos, chunk);
        Some(chunk_pos)
    }

    /// Sets the block value at `pos`, creating an empty containing chunk before
    /// if needed.
    pub fn set_block(
        &mut self,
        pos: BlockPos,
        block: BlockId,
    ) -> Option<ChunkPos> {
        self.set_block_with(pos, block, |_, _| Chunk::empty())
    }

    /// Marks the already generated chunk at `pos` as loaded. Returns `false`
    /// if there is no such chunk in the store.
    pub fn load_chunk(&mut self, pos: ChunkPos) -> bool {
        if !self.store.contains(pos) {
            return false;
        }
        self.loaded_chunks.insert(pos);
        true
    }

    /// Unloads the chunk at `pos`. It stays in the store, so its blocks are
    /// kept. Returns `false` if it wasn't loaded.
    pub fn unload_chunk(&mut self, pos: ChunkPos) -> bool {
        self.loaded_chunks.remove(&pos)
    }

    /// Returns whether the chunk at `pos` is loaded.
    pub fn is_loaded(&self, pos: ChunkPos) -> bool {
        self.loaded_chunks.contains(&pos)
    }

    /// Every generated chunk, loaded or not.
    pub const fn store(&self) -> &WorldStore {
        &self.store
    }

    /// Get an iterator over the chunks loaded in the world, along with their
    /// position.
    pub fn chunks(&self) -> impl Iterator<Item = (ChunkPos, &Chunk)> {
        self.loaded_chunks.iter().map(|&pos| {
            let chunk = self
                .store
                .get(pos)
                .expect("loaded chunks are always in the store");
            (pos, chunk)
        })
    }

    /// Adds `chunk` to the loaded chunks as well as the store.
    ///
    /// If the chunk at `chunk_pos` is unloaded and there are more
    /// than `cap` loaded chunks, the chunk furthest away from the
    /// player is unloaded and "replaced" by `chunk`. If the chunk
    /// was already present in the store or the `cap` is zero, it
    /// is returned back to the caller as an error.
    pub fn add_chunk_by_appending_or_unloading_if_capacity_exceeded(
        &mut self,
        cap: usize,
        chunk_pos: ChunkPos,
        chunk: Chunk,
        player_position: BlockPos,
    ) -> Result<Option<Vec<ChunkPos>>, Chunk> {
        if cap == 0 || self.store.contains(chunk_pos) {
            return Err(chunk);
        }
        let cap = cap.min(self.loaded_chunks.len());

        let ppos = player_position.chunk();

        let mut poses = Vec::with_capacity(self.loaded_chunks.len() - cap);
        while self.loaded_chunks.len() > cap {
            let mut maxi = None;
            for (p, _) in self.chunks() {
                let v = ppos.dist(p);
                if let Some((maxi_p, maxi_v)) = maxi.as_mut()
                    && *maxi_v < v
                {
                    *maxi_v = v;
                    *maxi_p = p;
                } else {
                    maxi = Some((p, v));
                }
            }
            let pos = maxi.unwrap().0;
            poses.push(pos);
            self.unload_chunk(pos);
        }
        self.add_chunk(chunk_pos, chunk)
            .map(|()| if poses.is_empty() { None } else { Some(poses) })
    }
}
