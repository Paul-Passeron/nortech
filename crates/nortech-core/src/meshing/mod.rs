use crate::{
    BlockId, BlockPos, ChunkPos, LocalPos, World,
    meshing::lighting::SkyLight,
    registry::blocks::BlockRegistry,
    textures::{BlockTextures, MISSING_TEXTURE_LAYER, TextureLookup},
};

#[cfg(test)]
mod test;

pub mod lighting;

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
