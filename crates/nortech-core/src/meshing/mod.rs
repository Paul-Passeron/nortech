use std::collections::VecDeque;

use crate::{
    BlockId, BlockPos, CHUNK_SIZE, ChunkPos, LocalPos, World,
    registry::blocks::BlockRegistry,
    textures::{BlockTextures, MISSING_TEXTURE_LAYER, TextureLookup},
};

#[cfg(test)]
mod test;

pub struct MeshData {
    pub positions: Vec<[u32; 3]>,
    pub normals: Vec<[i32; 3]>,
    pub uvs: Vec<[u32; 2]>,
    pub indices: Vec<[u32; 3]>,
    pub texture_ids: Vec<u32>,
    pub sky_light: Vec<f32>,
}

impl MeshData {
    pub const fn new() -> Self {
        Self {
            positions: Vec::new(),
            normals: Vec::new(),
            uvs: Vec::new(),
            indices: Vec::new(),
            texture_ids: Vec::new(),
            sky_light: Vec::new(),
        }
    }

    /// Adds a quad from its 4 corners `[A, B, C, D]`, listed counter-clockwise
    /// when seen from outside the block (Bevy's front face). The 4 vertices are
    /// shared by the two triangles (A, B, C) and (A, C, D).
    pub fn add_quad(
        &mut self,
        corners: [[u32; 3]; 4],
        normal: [i32; 3],
        texture_id: u32,
    ) {
        let base = self.positions.len() as u32;
        self.positions.extend(corners);
        self.normals.extend([normal; 4]);
        self.uvs.extend([[0, 1], [1, 1], [1, 0], [0, 0]]);
        self.texture_ids.extend([texture_id; 4]);
        self.sky_light.extend([1.0; 4]);
        self.indices.push([base, base + 1, base + 2]);
        self.indices.push([base, base + 2, base + 3]);
    }

    pub fn add_block(
        &mut self,
        [x, y, z]: [u32; 3],
        texture_id: u32,
        mut is_open: impl FnMut(BlockPos) -> bool,
    ) {
        // Add +y face
        if is_open(BlockPos::new(0, 1, 0)) {
            self.add_quad(
                [
                    [x, y + 1, z],
                    [x, y + 1, z + 1],
                    [x + 1, y + 1, z + 1],
                    [x + 1, y + 1, z],
                ],
                [0, 1, 0],
                texture_id,
            );
        }

        // Add -y face
        if is_open(BlockPos::new(0, -1, 0)) {
            self.add_quad(
                [[x, y, z], [x + 1, y, z], [x + 1, y, z + 1], [x, y, z + 1]],
                [0, -1, 0],
                texture_id,
            );
        }

        // Add +x face
        if is_open(BlockPos::new(1, 0, 0)) {
            self.add_quad(
                // Seen from outside, "right" is -z.
                [
                    [x + 1, y, z + 1],
                    [x + 1, y, z],
                    [x + 1, y + 1, z],
                    [x + 1, y + 1, z + 1],
                ],
                [1, 0, 0],
                texture_id,
            );
        }

        // Add -x face
        if is_open(BlockPos::new(-1, 0, 0)) {
            self.add_quad(
                [[x, y, z], [x, y, z + 1], [x, y + 1, z + 1], [x, y + 1, z]],
                [-1, 0, 0],
                texture_id,
            );
        }

        // Add +z face
        if is_open(BlockPos::new(0, 0, 1)) {
            self.add_quad(
                [
                    [x, y, z + 1],
                    [x + 1, y, z + 1],
                    [x + 1, y + 1, z + 1],
                    [x, y + 1, z + 1],
                ],
                [0, 0, 1],
                texture_id,
            );
        }

        // Add -z face
        if is_open(BlockPos::new(0, 0, -1)) {
            self.add_quad(
                // Seen from outside, "right" is -x.
                [[x + 1, y, z], [x, y, z], [x, y + 1, z], [x + 1, y + 1, z]],
                [0, 0, -1],
                texture_id,
            );
        }
    }
}

impl Default for MeshData {
    fn default() -> Self {
        Self::new()
    }
}

fn texture_layer(textures: &BlockTextures, block: BlockId) -> Option<u32> {
    match textures.get(block) {
        TextureLookup::Some(id) => Some(id),
        TextureLookup::None => None,
        TextureLookup::Missing => Some(MISSING_TEXTURE_LAYER),
    }
}

/// How many blocks sky light travels away from where the sky is directly
/// visible, e.g. under overhangs and into cave mouths.
const SKY_LIGHT_SPREAD: u8 = 6;
/// How far above the lit area to look for a roof before assuming open sky.
const SKY_SCAN_HEIGHT: i32 = 32;

/// Sky light levels (`0..=SKY_LIGHT_SPREAD`) of the blocks of a chunk and of
/// the ones around it close enough to light it. `None` for opaque blocks.
struct SkyLight {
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
    fn new(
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
        let mut opaque_at = |x: i32, y: i32, z: i32| {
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

        while let Some(p @ [x, y, z]) = queue.pop_front() {
            let level = levels[Self::index(p).unwrap()].unwrap_or(0);
            if level <= 1 {
                continue;
            }
            for n in [
                [x + 1, y, z],
                [x - 1, y, z],
                [x, y + 1, z],
                [x, y - 1, z],
                [x, y, z + 1],
                [x, y, z - 1],
            ] {
                if let Some(i) = Self::index(n)
                    && let Some(l) = levels[i]
                    && l < level - 1
                {
                    levels[i] = Some(level - 1);
                    queue.push_back(n);
                }
            }
        }

        Self { levels }
    }

    /// Smooth sky light of a face corner: the average light of the
    /// non-opaque blocks touching the corner in front of the face.
    fn vertex_light(&self, corner: [u32; 3], normal: [i32; 3]) -> f32 {
        let m = Self::MARGIN;
        let corner = corner.map(|c| c as i32 + m);
        let (mut sum, mut count) = (0u32, 0u32);
        for offsets in [[0, 0], [0, 1], [1, 0], [1, 1]] {
            let mut tangent = offsets.into_iter();
            let block: [i32; 3] = std::array::from_fn(|axis| {
                if normal[axis] != 0 {
                    corner[axis] - i32::from(normal[axis] < 0)
                } else {
                    corner[axis] - tangent.next().unwrap()
                }
            });
            if let Some(level) = Self::index(block).and_then(|i| self.levels[i])
            {
                sum += u32::from(level);
                count += 1;
            }
        }
        if count == 0 {
            return 0.0;
        }
        sum as f32 / (count * u32::from(SKY_LIGHT_SPREAD)) as f32
    }
}

pub fn build_chunk_mesh(
    world: &World,
    textures: &BlockTextures,
    chunk_pos: ChunkPos,
    registry: &BlockRegistry,
) -> MeshData {
    let is_open = |block: BlockId| {
        block == BlockId::AIR
            || registry.get_from_id(block).is_none_or(|def| def.seethrough)
    };
    let mut mesh = MeshData::new();
    for pos in LocalPos::all() {
        let block_pos = chunk_pos + pos;
        let block = world.get_block_or_air(block_pos);
        let Some(texture_id) = texture_layer(textures, block) else {
            continue;
        };
        mesh.add_block([pos.x(), pos.y(), pos.z()], texture_id, |offset| {
            is_open(world.get_block_or_air(block_pos + offset))
        });
    }

    if !mesh.positions.is_empty() {
        let sky = SkyLight::new(world, chunk_pos, |block| !is_open(block));
        mesh.sky_light = mesh
            .positions
            .iter()
            .zip(&mesh.normals)
            .map(|(&corner, &normal)| sky.vertex_light(corner, normal))
            .collect();
    }
    mesh
}

pub fn build_block_mesh(
    textures: &BlockTextures,
    block: BlockId,
) -> Option<MeshData> {
    let texture_id = texture_layer(textures, block)?;
    let mut mesh = MeshData::new();
    mesh.add_block([0, 0, 0], texture_id, |_| true);
    Some(mesh)
}
