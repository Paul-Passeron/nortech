use std::ops::{Add, Mul};

use glam::{IVec3, UVec3};

#[cfg(test)]
mod test;

pub const CHUNK_SIZE: i32 = 16;

const IVEC3_CHUNK_SIZE: IVec3 = IVec3::new(CHUNK_SIZE, CHUNK_SIZE, CHUNK_SIZE);

const MID_CHUNK: i32 = (CHUNK_SIZE - 1) / 2;

/// Position of a block in the world
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BlockPos(IVec3);

/// Position of a chunk in the world, with a granularity of `CHUNK_SIZE`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChunkPos(IVec3);

/// Position of a block **within** a chunk. Its components are
/// clampled between `0` and `CHUNK_SIZE - 1`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LocalPos(UVec3);

impl BlockPos {
    pub fn new(x: i32, y: i32, z: i32) -> Self {
        Self(IVec3::new(x, y, z))
    }

    /// Returns the chunk position the block is in. This loses precision,
    /// to be regained with `local`
    pub fn chunk(&self) -> ChunkPos {
        ChunkPos(self.0.div_euclid(IVEC3_CHUNK_SIZE))
    }

    /// Returns the position of the block within its chunk. Known to be
    /// within the chunk
    pub fn local(&self) -> LocalPos {
        LocalPos(self.0.rem_euclid(IVEC3_CHUNK_SIZE).as_uvec3())
    }
}

impl ChunkPos {
    pub fn new(x: i32, y: i32, z: i32) -> Self {
        Self(IVec3::new(x, y, z))
    }

    /// Returns the origin of the chunk. This means a block position at
    /// `self` chunk with a local position of zero
    pub fn origin(&self) -> BlockPos {
        BlockPos(self.0.mul(IVEC3_CHUNK_SIZE))
    }
}

impl LocalPos {
    /// Local position representing the middle block of the chunk.
    pub const CHUNK_CENTER: Self = Self(UVec3::new(
        MID_CHUNK as u32,
        MID_CHUNK as u32,
        MID_CHUNK as u32,
    ));

    /// Converts `self` to index into the block array of the chunk.
    pub fn index(&self) -> usize {
        (self.0.x + self.0.y * CHUNK_SIZE as u32 + self.0.z * (CHUNK_SIZE * CHUNK_SIZE) as u32)
            as usize
    }

    /// Creates a new local position. `x`, `y` and `z` will be clamped to `CHUNK_SIZE - 1`.
    pub fn new(x: u32, y: u32, z: u32) -> Self {
        Self(UVec3::new(
            x % CHUNK_SIZE as u32,
            y % CHUNK_SIZE as u32,
            z % CHUNK_SIZE as u32,
        ))
    }
}

impl Add<LocalPos> for BlockPos {
    type Output = BlockPos;

    fn add(self, rhs: LocalPos) -> Self::Output {
        BlockPos(IVec3::new(
            self.0.x + rhs.0.x as i32,
            self.0.y + rhs.0.y as i32,
            self.0.z + rhs.0.z as i32,
        ))
    }
}

impl Add<BlockPos> for BlockPos {
    type Output = BlockPos;

    fn add(self, rhs: BlockPos) -> Self::Output {
        BlockPos(IVec3::new(
            self.0.x + rhs.0.x,
            self.0.y + rhs.0.y,
            self.0.z + rhs.0.z,
        ))
    }
}

impl Add<LocalPos> for ChunkPos {
    type Output = BlockPos;

    fn add(self, rhs: LocalPos) -> Self::Output {
        self.origin() + rhs
    }
}

impl Add<ChunkPos> for ChunkPos {
    type Output = ChunkPos;

    fn add(self, rhs: ChunkPos) -> Self::Output {
        Self(IVec3::new(
            self.0.x + rhs.0.x,
            self.0.y + rhs.0.y,
            self.0.z + rhs.0.z,
        ))
    }
}

impl From<ChunkPos> for BlockPos {
    fn from(value: ChunkPos) -> Self {
        value.origin()
    }
}
