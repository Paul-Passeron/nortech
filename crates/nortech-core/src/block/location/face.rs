use std::ops::Add;

use glam::{IVec3, ivec3};

use crate::BlockPos;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlockFace {
    North,
    South,
    East,
    West,
    Top,
    Bottom,
}

impl BlockFace {
    pub const fn as_ivec3(self) -> IVec3 {
        match self {
            Self::North => ivec3(0, 0, -1),
            Self::South => ivec3(0, 0, 1),
            Self::East => ivec3(1, 0, 0),
            Self::West => ivec3(-1, 0, 0),
            Self::Top => ivec3(0, 1, 0),
            Self::Bottom => ivec3(0, -1, 0),
        }
    }

    pub const fn from_axis(axis: usize, positive: bool) -> Self {
        match (axis, positive) {
            (0, true) => Self::East,
            (0, false) => Self::West,
            (1, true) => Self::Top,
            (1, false) => Self::Bottom,
            (2, true) => Self::South,
            (2, false) => Self::North,
            _ => panic!("axis must be 0, 1 or 2"),
        }
    }
}

impl BlockPos {
    #[must_use]
    pub fn facing(self, face: BlockFace) -> Self {
        let offset = face.as_ivec3();
        self + Self::new(offset.x, offset.y, offset.z)
    }
}

impl Add<BlockFace> for BlockPos {
    type Output = Self;

    fn add(self, rhs: BlockFace) -> Self {
        self.facing(rhs)
    }
}
