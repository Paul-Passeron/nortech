use glam::{BVec3, Vec3, vec3};

use crate::{BlockId, BlockPos, World, aabb::Aabb};

#[cfg(test)]
mod test;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlayerId(pub u32);

pub const PLAYER_HEIGHT: f32 = 1.8;

pub const PLAYER_EYE_HEIGHT: f32 = 1.7;

pub const PLAYER_WIDTH: f32 = 0.6;

pub const PLAYER_AABB: Aabb = Aabb::new(
    vec3(-PLAYER_WIDTH / 2.0, 0.0, -PLAYER_WIDTH / 2.0),
    vec3(PLAYER_WIDTH / 2.0, PLAYER_HEIGHT, PLAYER_WIDTH / 2.0),
);

pub fn player_feet_from_eye_position(eye: Vec3) -> Vec3 {
    vec3(eye.x, eye.y - PLAYER_EYE_HEIGHT, eye.z)
}

pub fn player_aabb_from_eye_position(eye: Vec3) -> Aabb {
    PLAYER_AABB + player_feet_from_eye_position(eye)
}

const EPSILON: f32 = 1e-3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockRect {
    pub min: BlockPos,
    pub max: BlockPos,
}

impl BlockRect {
    pub fn iter(self) -> impl Iterator<Item = BlockPos> {
        let (min, max) = (self.min, self.max);
        (min.x()..=max.x()).flat_map(move |x| {
            (min.y()..=max.y()).flat_map(move |y| {
                (min.z()..=max.z()).map(move |z| BlockPos::new(x, y, z))
            })
        })
    }
}

const fn axis_of(pos: BlockPos, axis: usize) -> i32 {
    [pos.x(), pos.y(), pos.z()][axis]
}

fn swept_blocks(aabb: Aabb, axis: usize, distance: f32) -> BlockRect {
    let mut min = aabb.min.floor().as_ivec3();
    let mut max = (aabb.max - EPSILON).floor().as_ivec3();
    if distance > 0.0 {
        min[axis] = (aabb.max[axis] - EPSILON).floor() as i32 + 1;
        max[axis] = (aabb.max[axis] + distance - EPSILON).floor() as i32;
    } else {
        min[axis] = (aabb.min[axis] + distance).floor() as i32;
        max[axis] = (aabb.min[axis] + EPSILON).floor() as i32 - 1;
    }
    BlockRect {
        min: BlockPos::new(min.x, min.y, min.z),
        max: BlockPos::new(max.x, max.y, max.z),
    }
}

fn is_solid(world: &World, pos: BlockPos) -> bool {
    world.get_block(pos).is_none_or(BlockId::is_solid)
}

pub fn move_and_collide(
    world: &World,
    aabb: Aabb,
    delta: Vec3,
) -> (Aabb, BVec3) {
    let mut next = aabb;
    let mut hit = BVec3::FALSE;
    for axis in [1, 0, 2] {
        let distance = delta[axis];
        if distance == 0.0 {
            continue;
        }

        let solid = swept_blocks(next, axis, distance)
            .iter()
            .filter(|&pos| is_solid(world, pos))
            .map(|pos| axis_of(pos, axis));
        // The first solid block in the way along the movement.
        let blocker = if distance > 0.0 { solid.min() } else { solid.max() };

        let mut offset = Vec3::ZERO;
        offset[axis] = match blocker {
            None => distance,
            Some(block) => {
                hit.set(axis, true);
                // Stop flush against the face of the block.
                if distance > 0.0 {
                    block as f32 - next.max[axis]
                } else {
                    (block + 1) as f32 - next.min[axis]
                }
            }
        };
        next = next + offset;
    }
    (next, hit)
}
