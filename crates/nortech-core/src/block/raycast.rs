use glam::Vec3;

use crate::{BlockId, BlockPos, World, face::BlockFace};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RaycastHitInfo {
    pub block: BlockPos,
    pub face: BlockFace,
}

impl World {
    pub fn raycast(
        &self,
        origin: Vec3,
        direction: Vec3,
        max_dist: f32,
    ) -> Option<RaycastHitInfo> {
        let dir = direction.try_normalize()?;

        let mut block = origin.floor().as_ivec3();
        let step = dir.signum().as_ivec3();
        let t_delta = dir.recip().abs();
        let next_boundary = block.as_vec3() + dir.signum().max(Vec3::ZERO);
        let mut t_max = (next_boundary - origin) / dir;
        for axis in 0..3 {
            if dir[axis] == 0.0 {
                t_max[axis] = f32::INFINITY;
            }
        }

        // Face of the current block the ray came in through. The starting
        // block wasn't entered through any face, so pick the one facing back
        // at the ray along its main axis.
        let main_axis = dir.abs().max_position();
        let mut entered = BlockFace::from_axis(main_axis, dir[main_axis] < 0.0);

        loop {
            let block_pos = BlockPos::new(block.x, block.y, block.z);
            if self.get_block(block_pos)? != BlockId::AIR {
                return Some(RaycastHitInfo {
                    block: block_pos,
                    face: entered,
                });
            }

            // Cross the nearest boundary, into the next block.
            let axis = t_max.min_position();
            if t_max[axis] > max_dist {
                return None;
            }
            t_max[axis] += t_delta[axis];
            block[axis] += step[axis];
            entered = BlockFace::from_axis(axis, step[axis] < 0);
        }
    }
}
