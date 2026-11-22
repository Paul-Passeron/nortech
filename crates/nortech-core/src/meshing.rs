use crate::{BlockId, Chunk, LocalPos};

pub struct MeshData {
    pub positions: Vec<[u32; 3]>,
    pub normals: Vec<[i32; 3]>,
    pub uvs: Vec<[u32; 2]>,
    pub indices: Vec<[u32; 3]>,
    pub texture_ids: Vec<u32>,
}

impl MeshData {
    pub fn new() -> Self {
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
    pub fn add_quad(&mut self, corners: [[u32; 3]; 4], normal: [i32; 3], texture_id: u32) {
        let base = self.positions.len() as u32;
        self.positions.extend(corners);
        self.normals.extend([normal; 4]);
        self.uvs.extend([[0, 0], [1, 0], [1, 1], [0, 1]]);
        self.texture_ids.extend([texture_id; 4]);
        self.indices.push([base, base + 1, base + 2]);
        self.indices.push([base, base + 2, base + 3]);
    }
}

pub fn build_chunk_mesh(chunk: &Chunk) -> MeshData {
    let mut mesh = MeshData::new();
    for pos in LocalPos::all() {
        let block = chunk.get(pos);
        let texture_id = block.get_texture_id();

        if block == BlockId::AIR {
            continue;
        }

        let (x, y, z) = (pos.x(), pos.y(), pos.z());

        // Add +y face
        if pos.add_y(1).is_none_or(|py| chunk.get(py) == BlockId::AIR) {
            mesh.add_quad(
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
        if pos.sub_y(1).is_none_or(|my| chunk.get(my) == BlockId::AIR) {
            mesh.add_quad(
                [
                    [x, y, z],
                    [x + 1, y, z],
                    [x + 1, y, z + 1],
                    [x, y, z + 1],
                ],
                [0, -1, 0],
                texture_id,
            );
        }

        // Add +x face
        if pos.add_x(1).is_none_or(|px| chunk.get(px) == BlockId::AIR) {
            mesh.add_quad(
                [
                    [x + 1, y, z],
                    [x + 1, y + 1, z],
                    [x + 1, y + 1, z + 1],
                    [x + 1, y, z + 1],
                ],
                [1, 0, 0],
                texture_id,
            );
        }

        // Add -x face
        if pos.sub_x(1).is_none_or(|mx| chunk.get(mx) == BlockId::AIR) {
            mesh.add_quad(
                [
                    [x, y, z],
                    [x, y, z + 1],
                    [x, y + 1, z + 1],
                    [x, y + 1, z],
                ],
                [-1, 0, 0],
                texture_id,
            );
        }

        // Add +z face
        if pos.add_z(1).is_none_or(|pz| chunk.get(pz) == BlockId::AIR) {
            mesh.add_quad(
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
        if pos.sub_z(1).is_none_or(|mz| chunk.get(mz) == BlockId::AIR) {
            mesh.add_quad(
                [
                    [x, y, z],
                    [x, y + 1, z],
                    [x + 1, y + 1, z],
                    [x + 1, y, z],
                ],
                [0, 0, -1],
                texture_id,
            );
        }
    }
    mesh
}

#[test]
fn empty_chunk_has_no_faces() {
    let mesh = build_chunk_mesh(&Chunk::empty());
    assert_eq!(mesh.indices.len(), 0);
}

#[test]
fn single_block_has_12_faces() {
    let p = LocalPos::new(7, 7, 7);
    let c = Chunk::from_function(|pos| {
        if p == pos {
            BlockId::DIRT
        } else {
            BlockId::AIR
        }
    });
    let mesh = build_chunk_mesh(&c);
    assert_eq!(mesh.indices.len(), 12);
}

#[test]
fn two_contiguous_blocks_have_20_faces() {
    let p1 = LocalPos::new(7, 7, 7);
    let p2 = LocalPos::new(7, 8, 7);
    let c = Chunk::from_function(|pos| {
        if p1 == pos || p2 == pos {
            BlockId::DIRT
        } else {
            BlockId::AIR
        }
    });
    let mesh = build_chunk_mesh(&c);
    assert_eq!(mesh.indices.len(), 20);
}

#[test]
fn two_non_contiguous_blocks_have_24_faces() {
    let p1 = LocalPos::new(7, 7, 7);
    let p2 = LocalPos::new(7, 9, 7);
    let c = Chunk::from_function(|pos| {
        if p1 == pos || p2 == pos {
            BlockId::DIRT
        } else {
            BlockId::AIR
        }
    });
    let mesh = build_chunk_mesh(&c);
    assert_eq!(mesh.indices.len(), 24);
}

#[test]
fn edges_have_faces() {
    for pos in LocalPos::all() {
        if pos.x() != 0 && pos.y() != 0 && pos.z() != 0 {
            continue;
        }
        let chunk =
            Chunk::from_function(|p| (p == pos).then_some(BlockId::DIRT).unwrap_or(BlockId::AIR));
        let mesh = build_chunk_mesh(&chunk);
        assert_eq!(mesh.indices.len(), 12);
    }
}
