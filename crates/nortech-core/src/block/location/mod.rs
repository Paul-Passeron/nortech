use std::ops::{Add, Index, IndexMut, Mul, Sub};

use glam::{IVec3, UVec3, Vec3, vec3};
use serde::{Deserialize, Serialize};

use crate::aabb::Aabb;

#[cfg(test)]
mod test;

pub mod face;

/// Size of a chunk in blocks. A chunk is a cube, so
/// the number of blocks within a chunk is `CHUNK_SIZE^3`
pub const CHUNK_SIZE: i32 = 16;

const IVEC3_CHUNK_SIZE: IVec3 = IVec3::new(CHUNK_SIZE, CHUNK_SIZE, CHUNK_SIZE);

const MID_CHUNK: i32 = (CHUNK_SIZE - 1) / 2;

/// Position of a block in the world
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BlockPos(IVec3);

impl Ord for BlockPos {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0
            .x
            .cmp(&other.0.x)
            .then(self.0.y.cmp(&other.0.y))
            .then(self.0.z.cmp(&other.0.z))
    }
}

impl PartialOrd for BlockPos {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(Ord::cmp(self, other))
    }
}

/// Position of a chunk in the world, with a granularity of `CHUNK_SIZE`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ChunkPos(IVec3);

impl Ord for ChunkPos {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0
            .x
            .cmp(&other.0.x)
            .then(self.0.y.cmp(&other.0.y))
            .then(self.0.z.cmp(&other.0.z))
    }
}

impl PartialOrd for ChunkPos {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(Ord::cmp(self, other))
    }
}

/// Position of a block **within** a chunk. Its components are
/// clampled between `0` and `CHUNK_SIZE - 1`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LocalPos(UVec3);

impl Ord for LocalPos {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0
            .x
            .cmp(&other.0.x)
            .then(self.0.y.cmp(&other.0.y))
            .then(self.0.z.cmp(&other.0.z))
    }
}

impl PartialOrd for LocalPos {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(Ord::cmp(self, other))
    }
}

impl BlockPos {
    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self(IVec3::new(x, y, z))
    }

    /// Returns the chunk position the block is in. This loses precision,
    /// to be regained with `local`
    pub const fn chunk(&self) -> ChunkPos {
        ChunkPos(IVec3::new(
            self.0.x.div_euclid(CHUNK_SIZE),
            self.0.y.div_euclid(CHUNK_SIZE),
            self.0.z.div_euclid(CHUNK_SIZE),
        ))
    }

    /// Returns the position of the block within its chunk. Known to be
    /// within the chunk
    pub const fn local(&self) -> LocalPos {
        LocalPos(UVec3::new(
            self.0.x.rem_euclid(CHUNK_SIZE) as u32,
            self.0.y.rem_euclid(CHUNK_SIZE) as u32,
            self.0.z.rem_euclid(CHUNK_SIZE) as u32,
        ))
    }

    pub const fn x(&self) -> i32 {
        self.0.x
    }

    pub const fn y(&self) -> i32 {
        self.0.y
    }

    pub const fn z(&self) -> i32 {
        self.0.z
    }

    pub const fn as_vec3(&self) -> Vec3 {
        vec3(self.x() as f32, self.y() as f32, self.z() as f32)
    }

    pub fn dist(&self, other: Self) -> f32 {
        self.as_vec3().distance(other.as_vec3())
    }

    pub fn aabb(&self) -> Aabb {
        let v3 = self.as_vec3();
        Aabb::new(v3, v3 + Vec3::ONE)
    }

    pub fn aabb_for_placing(&self) -> Aabb {
        let aabb = self.aabb();
        let center = aabb.center();
        let scale = Vec3::splat(0.999);
        Aabb::new(
            (aabb.min - center) * scale + center,
            (aabb.max - center) * scale + center,
        )
    }
}

impl ChunkPos {
    /// Creates a new chunk position at chunk coordinates (x, y, z). Note
    /// that these aren't world coordinate. If you want to get the chunk
    /// at world coordinates `x', y', z'`, you should rather call
    /// `BlockPos::new(x', y', z').chunk()` or `ChunkPos::from_world(x', y',
    /// z')`
    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self(IVec3::new(x, y, z))
    }

    /// Returns the chunk position of chunk at world coordinates (x, y, z).
    pub const fn from_world(x: i32, y: i32, z: i32) -> Self {
        BlockPos::new(x, y, z).chunk()
    }

    /// Returns the origin of the chunk. This means a block position at
    /// `self` chunk with a local position of zero
    pub fn origin(&self) -> BlockPos {
        BlockPos(self.0.mul(IVEC3_CHUNK_SIZE))
    }

    pub const fn x(&self) -> i32 {
        self.0.x
    }

    pub const fn y(&self) -> i32 {
        self.0.y
    }

    pub const fn z(&self) -> i32 {
        self.0.z
    }

    pub const fn as_vec3(&self) -> Vec3 {
        vec3(self.x() as f32, self.y() as f32, self.z() as f32)
    }

    pub fn dist(&self, other: Self) -> f32 {
        self.as_vec3().distance(other.as_vec3())
    }
}

impl LocalPos {
    /// Local position representing the middle block of the chunk.
    pub const CHUNK_CENTER: Self =
        Self(UVec3::new(MID_CHUNK as u32, MID_CHUNK as u32, MID_CHUNK as u32));

    /// Converts `self` to index into the block array of the chunk.
    pub const fn index(&self) -> usize {
        (self.0.x
            + self.0.y * CHUNK_SIZE as u32
            + self.0.z * (CHUNK_SIZE * CHUNK_SIZE) as u32) as usize
    }

    pub const fn from_index(mut index: usize) -> Option<Self> {
        const UCS: usize = CHUNK_SIZE as usize;
        if index >= UCS * UCS * UCS {
            return None;
        }
        let x = (index % UCS) as u32;
        index /= UCS;
        let y = (index % UCS) as u32;
        index /= UCS;
        let z = (index % UCS) as u32;
        Some(Self::new(x, y, z))
    }

    pub fn all() -> impl Iterator<Item = Self> {
        (0..CHUNK_SIZE).flat_map(|x| {
            (0..CHUNK_SIZE).flat_map(move |y| {
                (0..CHUNK_SIZE)
                    .map(move |z| Self::new(x as u32, y as u32, z as u32))
            })
        })
    }

    /// Creates a new local position. `x`, `y` and `z` will be clamped to
    /// `CHUNK_SIZE - 1`.
    pub const fn new(x: u32, y: u32, z: u32) -> Self {
        Self(UVec3::new(
            x % CHUNK_SIZE as u32,
            y % CHUNK_SIZE as u32,
            z % CHUNK_SIZE as u32,
        ))
    }

    pub const fn x(&self) -> u32 {
        self.0.x
    }

    pub const fn y(&self) -> u32 {
        self.0.y
    }

    pub const fn z(&self) -> u32 {
        self.0.z
    }

    pub const fn add_y(self, off: u32) -> Option<Self> {
        let new_y = self.y() + off;
        if new_y >= CHUNK_SIZE as u32 {
            return None;
        }
        Some(Self(UVec3 { y: new_y, ..self.0 }))
    }

    pub const fn sub_y(self, off: u32) -> Option<Self> {
        if self.y() < off {
            return None;
        }
        Some(Self(UVec3 { y: self.y() - off, ..self.0 }))
    }

    pub const fn add_z(self, off: u32) -> Option<Self> {
        let new_z = self.z() + off;
        if new_z >= CHUNK_SIZE as u32 {
            return None;
        }
        Some(Self(UVec3 { z: new_z, ..self.0 }))
    }

    pub const fn sub_z(self, off: u32) -> Option<Self> {
        if self.z() < off {
            return None;
        }
        Some(Self(UVec3 { z: self.z() - off, ..self.0 }))
    }

    pub const fn add_x(self, off: u32) -> Option<Self> {
        let new_x = self.x() + off;
        if new_x >= CHUNK_SIZE as u32 {
            return None;
        }
        Some(Self(UVec3 { x: new_x, ..self.0 }))
    }

    pub const fn sub_x(self, off: u32) -> Option<Self> {
        if self.x() < off {
            return None;
        }
        Some(Self(UVec3 { x: self.x() - off, ..self.0 }))
    }

    pub const fn as_vec3(&self) -> Vec3 {
        vec3(self.x() as f32, self.y() as f32, self.z() as f32)
    }

    pub fn dist(&self, other: Self) -> f32 {
        self.as_vec3().distance(other.as_vec3())
    }
}

impl Add<LocalPos> for BlockPos {
    type Output = Self;

    fn add(self, rhs: LocalPos) -> Self::Output {
        Self(IVec3::new(
            self.0.x + rhs.0.x as i32,
            self.0.y + rhs.0.y as i32,
            self.0.z + rhs.0.z as i32,
        ))
    }
}

impl Add<Self> for BlockPos {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self(IVec3::new(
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

impl Add<Self> for ChunkPos {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self(IVec3::new(
            self.0.x + rhs.0.x,
            self.0.y + rhs.0.y,
            self.0.z + rhs.0.z,
        ))
    }
}

impl Sub<Self> for BlockPos {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x() - rhs.x(), self.y() - rhs.y(), self.z() - rhs.z())
    }
}

impl From<ChunkPos> for BlockPos {
    fn from(value: ChunkPos) -> Self {
        value.origin()
    }
}

impl From<IVec3> for BlockPos {
    fn from(value: IVec3) -> Self {
        Self(value)
    }
}

impl From<Vec3> for BlockPos {
    fn from(value: Vec3) -> Self {
        value.floor().as_ivec3().into()
    }
}

impl IndexMut<usize> for BlockPos {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        match index {
            0 => &mut self.0.x,
            1 => &mut self.0.y,
            2 => &mut self.0.z,
            _ => panic!(
                "Index out of bounds in BlockPos: expected 0-2, but got {index}"
            ),
        }
    }
}

impl Index<usize> for BlockPos {
    type Output = i32;

    fn index(&self, index: usize) -> &Self::Output {
        match index {
            0 => &self.0.x,
            1 => &self.0.y,
            2 => &self.0.z,
            _ => panic!(
                "Index out of bounds in BlockPos: expected 0-2, but got {index}"
            ),
        }
    }
}
