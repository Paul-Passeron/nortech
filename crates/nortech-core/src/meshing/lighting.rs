use std::collections::VecDeque;

use crate::{
    BlockId, BlockPos, CHUNK_SIZE, ChunkPos, World,
    meshing::{SKY_LIGHT_SPREAD, SKY_SCAN_HEIGHT},
};

/// Sky light levels (`0..=SKY_LIGHT_SPREAD`) of the blocks of a chunk and of
/// the ones around it close enough to light it. `None` for opaque blocks.
pub struct SkyLight {
    levels: Vec<Option<u8>>,
}

impl SkyLight {
    const MARGIN: i32 = SKY_LIGHT_SPREAD as i32 + 1;
    const SIZE: i32 = CHUNK_SIZE + 2 * Self::MARGIN;

    fn index([x, y, z]: [i32; 3]) -> Option<usize> {
        let range = 0..Self::SIZE;
        (range.contains(&x) && range.contains(&y) && range.contains(&z))
            .then(|| ((x * Self::SIZE + y) * Self::SIZE + z) as usize)
    }

    /// Lights every non-opaque block that sees the sky straight up, then
    /// spreads that light, losing a level per block.
    pub fn new(
        world: &World,
        chunk_pos: ChunkPos,
        is_opaque: impl Fn(BlockId) -> bool,
    ) -> Self {
        let o = chunk_pos.origin();
        let origin = BlockPos::new(
            o.x() - Self::MARGIN,
            o.y() - Self::MARGIN,
            o.z() - Self::MARGIN,
        );
        // Neighbouring lookups mostly hit the same chunk, so cache it.
        let mut cached = None;
        let opaque_at = |x: i32, y: i32, z: i32| {
            let pos =
                BlockPos::new(origin.x() + x, origin.y() + y, origin.z() + z);
            let (chunk_pos, chunk) = *cached.get_or_insert_with(|| {
                (pos.chunk(), world.store().get(pos.chunk()))
            });
            let chunk = if chunk_pos == pos.chunk() {
                chunk
            } else {
                let chunk = world.store().get(pos.chunk());
                cached = Some((pos.chunk(), chunk));
                chunk
            };
            chunk.is_some_and(|chunk| is_opaque(chunk.get(pos.local())))
        };

        let (mut levels, mut queue) =
            Self::get_original_level_and_queues(opaque_at);

        while let Some(p) = queue.pop_front() {
            Self::do_stuff(&mut levels, &mut queue, p);
        }

        Self { levels }
    }

    const OFFSETS: &[[i32; 2]] = &[[0, 0], [0, 1], [1, 0], [1, 1]];

    /// Smooth sky light of a face corner: the average light of the
    /// non-opaque blocks touching the corner in front of the face.
    pub fn vertex_light(&self, corner: [u32; 3], normal: [i32; 3]) -> f32 {
        let m = Self::MARGIN;
        let corner = corner.map(|c| c as i32 + m);
        average(Self::OFFSETS.iter().filter_map(|&offset| {
            self.get_level(normal, corner, offset).map(f32::from)
        })) / f32::from(SKY_LIGHT_SPREAD)
    }

    fn get_level(
        &self,
        normal: [i32; 3],
        corner: [i32; 3],
        offsets: [i32; 2],
    ) -> Option<u8> {
        let mut tangent = offsets.into_iter();
        let block: [i32; 3] = std::array::from_fn(|axis| {
            if normal[axis] != 0 {
                corner[axis] - i32::from(normal[axis] < 0)
            } else {
                corner[axis] - tangent.next().unwrap()
            }
        });
        Self::index(block).and_then(|i| self.levels[i])
    }

    fn offsets_for([x, y, z]: [i32; 3]) -> impl Iterator<Item = [i32; 3]> {
        [
            [x + 1, y, z],
            [x - 1, y, z],
            [x, y + 1, z],
            [x, y - 1, z],
            [x, y, z + 1],
            [x, y, z - 1],
        ]
        .into_iter()
    }

    fn do_stuff(
        levels: &mut [Option<u8>],
        queue: &mut VecDeque<[i32; 3]>,
        p: [i32; 3],
    ) {
        let level = levels[Self::index(p).unwrap()].unwrap_or(0);
        if level <= 1 {
            return;
        }
        for n in Self::offsets_for(p) {
            let Some(i) = Self::index(n) else { continue };
            let Some(l) = levels[i] else { continue };
            if l < level - 1 {
                levels[i] = Some(level - 1);
                queue.push_back(n);
            }
        }
    }

    fn get_original_level_and_queues(
        mut opaque_at: impl FnMut(i32, i32, i32) -> bool,
    ) -> (Vec<Option<u8>>, VecDeque<[i32; 3]>) {
        let mut levels = vec![None; Self::SIZE.pow(3) as usize];
        let mut queue = VecDeque::new();
        for x in 0..Self::SIZE {
            for z in 0..Self::SIZE {
                let mut sky = (Self::SIZE..Self::SIZE + SKY_SCAN_HEIGHT)
                    .all(|y| !opaque_at(x, y, z));
                for y in (0..Self::SIZE).rev() {
                    if opaque_at(x, y, z) {
                        sky = false;
                        continue;
                    }
                    let i = Self::index([x, y, z]).unwrap();
                    if sky {
                        levels[i] = Some(SKY_LIGHT_SPREAD);
                        queue.push_back([x, y, z]);
                    } else {
                        levels[i] = Some(0);
                    }
                }
            }
        }
        (levels, queue)
    }
}

fn average(x: impl Iterator<Item = f32>) -> f32 {
    let iter = x;
    let (sum, count) =
        iter.fold((0.0_f32, 0_usize), |(sum, count), x| (sum + x, count + 1));
    if count == 0 { 0.0 } else { sum / count as f32 }
}
