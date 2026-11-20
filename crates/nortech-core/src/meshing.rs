use crate::{BlockId, Chunk, LocalPos};

struct DiscreteMeshData {
    positions: Vec<[u32; 3]>,
    normals: Vec<[i32; 3]>,
    uvs: Vec<[u32; 2]>,
    indices: Vec<[u32; 3]>,
}

pub struct MeshData {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<[u32; 3]>,
}

impl DiscreteMeshData {
    pub fn new() -> Self {
        Self {
            positions: Vec::new(),
            normals: Vec::new(),
            uvs: Vec::new(),
            indices: Vec::new(),
        }
    }

    pub fn into_mesh_data(self) -> MeshData {
        MeshData {
            positions: self
                .positions
                .into_iter()
                .map(|v| [v[0] as f32, v[1] as f32, v[2] as f32])
                .collect(),
            normals: self
                .normals
                .into_iter()
                .map(|v| [v[0] as f32, v[1] as f32, v[2] as f32])
                .collect(),
            uvs: self
                .uvs
                .into_iter()
                .map(|v| [v[0] as f32, v[1] as f32])
                .collect(),
            indices: self.indices,
        }
    }

    pub fn add_face(
        &mut self,
        positions: [[u32; 3]; 3],
        normals: [[i32; 3]; 3],
        uvs: [[u32; 2]; 3],
    ) {
        // Naive: just allocate indices
        let base = self.positions.len() as u32;
        for p in positions {
            self.positions.push(p);
        }
        for n in normals {
            self.normals.push(n);
        }
        for u in uvs {
            self.uvs.push(u);
        }
        self.indices.push([base, base + 1, base + 2]);
    }
}

fn build_discrete_chunk_mesh(chunk: &Chunk) -> DiscreteMeshData {
    let mut mesh = DiscreteMeshData::new();
    for pos in LocalPos::all() {
        let block = chunk.get(pos);
        if block == BlockId::AIR {
            continue;
        }

        // Add +y
        if pos.add_y(1).is_none_or(|py| chunk.get(py) == BlockId::AIR) {
            mesh.add_face(
                [
                    [pos.x(), pos.y() + 1, pos.z()],
                    [pos.x() + 1, pos.y() + 1, pos.z()],
                    [pos.x(), pos.y() + 1, pos.z() + 1],
                ],
                [[0, 1, 0], [0, 1, 0], [0, 1, 0]],
                [[0, 0], [1, 0], [0, 1]],
            );

            mesh.add_face(
                [
                    [pos.x() + 1, pos.y() + 1, pos.z() + 1],
                    [pos.x() + 1, pos.y() + 1, pos.z()],
                    [pos.x(), pos.y() + 1, pos.z() + 1],
                ],
                [[0, 1, 0], [0, 1, 0], [0, 1, 0]],
                [[1, 1], [1, 0], [0, 1]],
            );
        }

        // Add -y face
        if pos.sub_y(1).is_none_or(|my| chunk.get(my) == BlockId::AIR) {
            mesh.add_face(
                [
                    [pos.x(), pos.y(), pos.z()],
                    [pos.x() + 1, pos.y(), pos.z()],
                    [pos.x(), pos.y(), pos.z() + 1],
                ],
                [[0, -1, 0], [0, -1, 0], [0, -1, 0]],
                [[0, 0], [1, 0], [0, 1]],
            );

            mesh.add_face(
                [
                    [pos.x() + 1, pos.y(), pos.z() + 1],
                    [pos.x() + 1, pos.y(), pos.z()],
                    [pos.x(), pos.y(), pos.z() + 1],
                ],
                [[0, -1, 0], [0, -1, 0], [0, -1, 0]],
                [[1, 1], [1, 0], [0, 1]],
            );
        }

        // Add +x face
        if pos.add_x(1).is_none_or(|px| chunk.get(px) == BlockId::AIR) {
            mesh.add_face(
                [
                    [pos.x() + 1, pos.y(), pos.z()],
                    [pos.x() + 1, pos.y() + 1, pos.z()],
                    [pos.x() + 1, pos.y(), pos.z() + 1],
                ],
                [[1, 0, 0], [1, 0, 0], [1, 0, 0]],
                [[0, 0], [1, 0], [0, 1]],
            );

            mesh.add_face(
                [
                    [pos.x(), pos.y() + 1, pos.z() + 1],
                    [pos.x(), pos.y() + 1, pos.z()],
                    [pos.x(), pos.y(), pos.z() + 1],
                ],
                [[1, 0, 0], [1, 0, 0], [1, 0, 0]],
                [[1, 1], [1, 0], [0, 1]],
            );
        }

        // Add -x face
        if pos.sub_x(1).is_none_or(|mx| chunk.get(mx) == BlockId::AIR) {
            mesh.add_face(
                [
                    [pos.x(), pos.y(), pos.z()],
                    [pos.x(), pos.y() + 1, pos.z()],
                    [pos.x(), pos.y(), pos.z() + 1],
                ],
                [[-1, 0, 0], [-1, 0, 0], [-1, 0, 0]],
                [[0, 0], [1, 0], [0, 1]],
            );

            mesh.add_face(
                [
                    [pos.x(), pos.y() + 1, pos.z() + 1],
                    [pos.x(), pos.y() + 1, pos.z()],
                    [pos.x(), pos.y(), pos.z() + 1],
                ],
                [[-1, 0, 0], [-1, 0, 0], [-1, 0, 0]],
                [[1, 1], [1, 0], [0, 1]],
            );
        }

        // Add +z face
        if pos.add_z(1).is_none_or(|pz| chunk.get(pz) == BlockId::AIR) {
            mesh.add_face(
                [
                    [pos.x(), pos.y(), pos.z()],
                    [pos.x() + 1, pos.y(), pos.z()],
                    [pos.x(), pos.y() + 1, pos.z()],
                ],
                [[0, 0, 1], [0, 0, 1], [0, 0, 1]],
                [[0, 0], [1, 0], [0, 1]],
            );

            mesh.add_face(
                [
                    [pos.x() + 1, pos.y() + 1, pos.z()],
                    [pos.x() + 1, pos.y(), pos.z()],
                    [pos.x(), pos.y() + 1, pos.z()],
                ],
                [[0, 0, -1], [0, 0, -1], [0, 0, -1]],
                [[1, 1], [1, 0], [0, 1]],
            );
        }

        // Add -z face
        if pos.sub_z(1).is_none_or(|mz| chunk.get(mz) == BlockId::AIR) {
            mesh.add_face(
                [
                    [pos.x(), pos.y(), pos.z()],
                    [pos.x() + 1, pos.y(), pos.z()],
                    [pos.x(), pos.y() + 1, pos.z()],
                ],
                [[0, 0, -1], [0, 0, -1], [0, 0, -1]],
                [[0, 0], [1, 0], [0, 1]],
            );

            mesh.add_face(
                [
                    [pos.x() + 1, pos.y() + 1, pos.z()],
                    [pos.x() + 1, pos.y(), pos.z()],
                    [pos.x(), pos.y() + 1, pos.z()],
                ],
                [[0, 0, -1], [0, 0, -1], [0, 0, -1]],
                [[1, 1], [1, 0], [0, 1]],
            );
        }
    }
    mesh
}

pub fn build_chunk_mesh(chunk: &Chunk) -> MeshData {
    build_discrete_chunk_mesh(chunk).into_mesh_data()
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
