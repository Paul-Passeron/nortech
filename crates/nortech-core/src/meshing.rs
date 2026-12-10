use crate::{
    BlockId, BlockPos, ChunkPos, LocalPos, World,
    registry::blocks::BlockRegistry,
    textures::{BlockTextures, MISSING_TEXTURE_LAYER, TextureLookup},
};

pub struct MeshData {
    pub positions: Vec<[u32; 3]>,
    pub normals: Vec<[i32; 3]>,
    pub uvs: Vec<[u32; 2]>,
    pub indices: Vec<[u32; 3]>,
    pub texture_ids: Vec<u32>,
}

impl MeshData {
    pub const fn new() -> Self {
        Self {
            positions: Vec::new(),
            normals: Vec::new(),
            uvs: Vec::new(),
            indices: Vec::new(),
            texture_ids: Vec::new(),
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

pub fn build_chunk_mesh(
    world: &World,
    textures: &BlockTextures,
    chunk_pos: ChunkPos,
    registry: &BlockRegistry,
) -> MeshData {
    let mut mesh = MeshData::new();
    for pos in LocalPos::all() {
        let block_pos = chunk_pos + pos;
        let block = world.get_block_or_air(block_pos);
        let Some(texture_id) = texture_layer(textures, block) else {
            continue;
        };
        mesh.add_block([pos.x(), pos.y(), pos.z()], texture_id, |offset| {
            let block = world.get_block_or_air(block_pos + offset);
            if block == BlockId::AIR {
                return true;
            }
            registry.get_from_id(block).is_none_or(|def| def.seethrough)
        });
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Chunk, registry::blocks::BlockRegistry};

    #[test]
    fn empty_chunk_has_no_faces() {
        let registry = BlockRegistry::with_test_blocks();
        let block_textures = BlockTextures::from_registry(&registry);
        let mut world = World::empty();
        let pos = ChunkPos::new(0, 0, 0);
        world.add_chunk_unchecked(pos, Chunk::empty());
        let mesh = build_chunk_mesh(&world, &block_textures, pos, &registry);
        assert_eq!(mesh.indices.len(), 0);
    }

    #[test]
    fn unknown_block_uses_missing_texture() {
        // Only air is registered, so dirt's id is unknown to this registry.
        let registry = BlockRegistry::with_test_blocks();
        let dirt = registry.get_id("dirt").unwrap();
        let block_textures =
            BlockTextures::from_registry(&BlockRegistry::with_air());

        let p = LocalPos::new(7, 7, 7);
        let mut world = World::empty();
        let pos = ChunkPos::new(0, 0, 0);
        world.add_chunk_unchecked(
            pos,
            Chunk::from_function(|q| if q == p { dirt } else { BlockId::AIR }),
        );
        let mesh = build_chunk_mesh(&world, &block_textures, pos, &registry);
        assert_eq!(mesh.indices.len(), 12);
        assert!(mesh.texture_ids.iter().all(|&t| t == MISSING_TEXTURE_LAYER));
    }

    #[test]
    fn known_textures_skip_missing_layer() {
        let registry = BlockRegistry::default();
        let block_textures = BlockTextures::from_registry(&registry);
        for name in ["dirt", "stone", "grass"] {
            let id = registry.get_id(name).unwrap();
            let TextureLookup::Some(layer) = block_textures.get(id) else {
                panic!("{name} should have a texture");
            };
            assert_ne!(layer, MISSING_TEXTURE_LAYER);
            let path = &block_textures.layer_paths()
                [(layer - MISSING_TEXTURE_LAYER - 1) as usize];
            assert_eq!(
                Some(path),
                registry.get(name).unwrap().texture.as_ref()
            );
        }
    }

    #[test]
    fn single_block_has_12_faces() {
        let registry = BlockRegistry::default();
        let dirt = registry.get_id("dirt").unwrap();
        let block_textures = BlockTextures::from_registry(&registry);

        let p = LocalPos::new(7, 7, 7);
        let c =
            Chunk::from_function(
                |pos| {
                    if p == pos { dirt } else { BlockId::AIR }
                },
            );
        let mut world = World::empty();
        let pos = ChunkPos::new(0, 0, 0);
        world.add_chunk_unchecked(pos, c);
        let mesh = build_chunk_mesh(&world, &block_textures, pos, &registry);
        assert_eq!(mesh.indices.len(), 12);
    }

    #[test]
    fn two_contiguous_blocks_have_20_faces() {
        let registry = BlockRegistry::default();
        let dirt = registry.get_id("dirt").unwrap();
        let block_textures = BlockTextures::from_registry(&registry);

        let p1 = LocalPos::new(7, 7, 7);
        let p2 = LocalPos::new(7, 8, 7);
        let c = Chunk::from_function(|pos| {
            if p1 == pos || p2 == pos { dirt } else { BlockId::AIR }
        });
        let mut world = World::empty();
        let pos = ChunkPos::new(0, 0, 0);
        world.add_chunk_unchecked(pos, c);
        let mesh = build_chunk_mesh(&world, &block_textures, pos, &registry);
        assert_eq!(mesh.indices.len(), 20);
    }

    #[test]
    fn two_non_contiguous_blocks_have_24_faces() {
        let registry = BlockRegistry::default();
        let dirt = registry.get_id("dirt").unwrap();
        let block_textures = BlockTextures::from_registry(&registry);

        let p1 = LocalPos::new(7, 7, 7);
        let p2 = LocalPos::new(7, 9, 7);
        let c = Chunk::from_function(|pos| {
            if p1 == pos || p2 == pos { dirt } else { BlockId::AIR }
        });
        let mut world = World::empty();
        let pos = ChunkPos::new(0, 0, 0);
        world.add_chunk_unchecked(pos, c);
        let mesh = build_chunk_mesh(&world, &block_textures, pos, &registry);
        assert_eq!(mesh.indices.len(), 24);
    }

    #[test]
    fn edges_have_faces() {
        let registry = BlockRegistry::default();
        let dirt = registry.get_id("dirt").unwrap();
        let block_textures = BlockTextures::from_registry(&registry);

        for pos in LocalPos::all() {
            if pos.x() != 0 && pos.y() != 0 && pos.z() != 0 {
                continue;
            }
            let chunk = Chunk::from_function(|p| {
                if p == pos { dirt } else { BlockId::AIR }
            });
            let mut world = World::empty();
            let pos = ChunkPos::new(0, 0, 0);
            world.add_chunk_unchecked(pos, chunk);
            let mesh =
                build_chunk_mesh(&world, &block_textures, pos, &registry);
            assert_eq!(mesh.indices.len(), 12);
        }
    }

    fn single_block_mesh() -> MeshData {
        let registry = BlockRegistry::default();
        let dirt = registry.get_id("dirt").unwrap();
        let block_textures = BlockTextures::from_registry(&registry);

        let p = LocalPos::new(7, 7, 7);
        let chunk =
            Chunk::from_function(
                |pos| {
                    if pos == p { dirt } else { BlockId::AIR }
                },
            );
        let mut world = World::empty();
        let pos = ChunkPos::new(0, 0, 0);
        world.add_chunk_unchecked(pos, chunk);
        build_chunk_mesh(&world, &block_textures, pos, &registry)
    }

    fn sub(a: [u32; 3], b: [u32; 3]) -> [i64; 3] {
        [0, 1, 2].map(|i| i64::from(a[i]) - i64::from(b[i]))
    }

    fn cross(a: [i64; 3], b: [i64; 3]) -> [i64; 3] {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    }

    #[test]
    fn triangles_face_their_normal() {
        let mesh = single_block_mesh();
        for [a, b, c] in &mesh.indices {
            let (a, b, c) = (*a as usize, *b as usize, *c as usize);
            let n = cross(
                sub(mesh.positions[b], mesh.positions[a]),
                sub(mesh.positions[c], mesh.positions[a]),
            );
            let normal = mesh.normals[a].map(i64::from);
            let dot: i64 = (0..3).map(|i| n[i] * normal[i]).sum();
            assert!(dot > 0, "triangle {a} {b} {c} faces away from {normal:?}");
        }
    }

    #[test]
    fn side_faces_are_upright() {
        let mesh = single_block_mesh();
        for quad in mesh
            .positions
            .chunks(4)
            .zip(mesh.uvs.chunks(4))
            .zip(mesh.normals.chunks(4))
        {
            let ((positions, uvs), normals) = quad;
            if normals[0][1] != 0 {
                continue; // top / bottom
            }
            let normal = normals[0].map(i64::from);
            for (pos, uv) in positions.iter().zip(uvs) {
                // v = 0 (top of the image) exactly on the top edge.
                assert_eq!(
                    uv[1] == 0,
                    pos[1] == 8,
                    "{normal:?}: {pos:?} has uv {uv:?}"
                );
            }
            // u grows toward the right as seen from outside: right = up x
            // normal.
            let right = cross([0, 1, 0], normal);
            let (left_pos, right_pos) = (positions[0], positions[1]); // u = 0, u = 1
            let along: i64 =
                (0..3).map(|i| sub(right_pos, left_pos)[i] * right[i]).sum();
            assert!(along > 0, "{normal:?}: u runs the wrong way");
        }
    }
}
