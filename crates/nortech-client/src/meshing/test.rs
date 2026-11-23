use crate::{meshing::mesh_data_to_bevy, world::get_default_world_res};

use bevy::mesh::MeshCompressionArgs;

use nortech_core::{BlockId, Chunk, LocalPos, meshing::build_chunk_mesh};

#[test]
fn default_chunks_mesh() {
    let default_world = get_default_world_res().0;
    for (_, chunk) in default_world.chunks() {
        let mesh_data = build_chunk_mesh(chunk);
        let bevy_mesh = mesh_data_to_bevy(&mesh_data);
        bevy_mesh
            .compressed_mesh(&MeshCompressionArgs::none())
            .ok()
            .unwrap();
    }
}

#[test]
fn empty_chunk_has_no_triangles() {
    let mesh = build_chunk_mesh(&Chunk::empty());
    let mesh = mesh_data_to_bevy(&mesh);
    let vertices = mesh.count_vertices();
    let triangles = mesh.triangles().unwrap().count();
    assert_eq!(vertices, 0);
    assert_eq!(triangles, 0);
}

#[test]
fn single_block_has_12_triangles() {
    let p = LocalPos::new(7, 7, 7);
    let c = Chunk::from_function(|pos| {
        if p == pos {
            BlockId::DIRT
        } else {
            BlockId::AIR
        }
    });
    let mesh = build_chunk_mesh(&c);
    let mesh = mesh_data_to_bevy(&mesh);
    let triangles = mesh.triangles().unwrap().count();
    let vertices = mesh.count_vertices();
    let indices = mesh.indices().unwrap().len();
    assert_eq!(triangles, 12);
    assert_eq!(vertices, 24);
    assert_eq!(indices, 36);
}

#[test]
fn two_contiguous_blocks_have_20_triangles() {
    let poses = [
        LocalPos::new(8, 7, 7),
        LocalPos::new(6, 7, 7),
        LocalPos::new(7, 8, 7),
        LocalPos::new(7, 6, 7),
        LocalPos::new(7, 7, 8),
        LocalPos::new(7, 7, 6),
    ];
    let p1 = LocalPos::new(7, 7, 7);
    for p2 in poses {
        let c = Chunk::from_function(|pos| {
            if p1 == pos || p2 == pos {
                BlockId::DIRT
            } else {
                BlockId::AIR
            }
        });
        let mesh = build_chunk_mesh(&c);
        let mesh = mesh_data_to_bevy(&mesh);
        let triangles = mesh.triangles().unwrap().count();
        assert_eq!(triangles, 20);
    }
}

#[test]
fn two_non_contiguous_blocks_have_24_triangles() {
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
    let mesh = mesh_data_to_bevy(&mesh);
    let triangles = mesh.triangles().unwrap().count();
    let vertices = mesh.count_vertices();
    let indices = mesh.indices().unwrap().len();
    assert_eq!(triangles, 24);
    assert_eq!(vertices, 48);
    assert_eq!(indices, 72);
}

#[test]
fn edges_have_all_their_triangles() {
    for pos in LocalPos::all() {
        if pos.x() != 0 && pos.y() != 0 && pos.z() != 0 {
            continue;
        }
        let chunk = Chunk::from_function(|p| {
            if p == pos {
                BlockId::DIRT
            } else {
                BlockId::AIR
            }
        });
        let mesh = build_chunk_mesh(&chunk);
        let mesh = mesh_data_to_bevy(&mesh);
        let triangles = mesh.triangles().unwrap().count();
        let vertices = mesh.count_vertices();
        let indices = mesh.indices().unwrap().len();
        assert_eq!(triangles, 12);
        assert_eq!(vertices, 24);
        assert_eq!(indices, 36);
    }
}
