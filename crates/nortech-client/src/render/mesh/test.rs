use bevy::mesh::MeshCompressionArgs;
use nortech_core::{
    BlockId, Chunk, ChunkPos, LocalPos, World, meshing::build_chunk_mesh,
    registry::blocks::BlockRegistry, textures::BlockTextures,
};

use super::*;
use crate::world::test::get_default_world;

#[test]
fn default_chunks_mesh() {
    let registry = BlockRegistry::new();
    let textures = BlockTextures::from_registry(&registry);

    let default_world = get_default_world();
    for (pos, _) in default_world.chunks() {
        let mesh_data =
            build_chunk_mesh(&default_world, &textures, pos, &registry);
        let bevy_mesh = mesh_data_to_bevy(&mesh_data);
        bevy_mesh.compressed_mesh(&MeshCompressionArgs::none()).ok().unwrap();
    }
}

#[test]
fn empty_chunk_has_no_triangles() {
    let registry = BlockRegistry::with_air();
    let textures = BlockTextures::from_registry(&registry);

    let mut w = World::empty();
    let pos = ChunkPos::new(0, 0, 0);
    w.add_chunk_unchecked(pos, Chunk::empty());
    let mesh = build_chunk_mesh(&w, &textures, pos, &registry);
    let mesh = mesh_data_to_bevy(&mesh);
    let vertices = mesh.count_vertices();
    let triangles = mesh.triangles().unwrap().count();
    assert_eq!(vertices, 0);
    assert_eq!(triangles, 0);
}

#[test]
fn single_block_has_12_triangles() {
    let registry = BlockRegistry::default();
    let dirt = registry.get_id("dirt").unwrap();
    let textures = BlockTextures::from_registry(&registry);

    let p = LocalPos::new(7, 7, 7);
    let c =
        Chunk::from_function(|pos| if p == pos { dirt } else { BlockId::AIR });
    let mut w = World::empty();
    let pos = ChunkPos::new(0, 0, 0);
    w.add_chunk_unchecked(pos, c);
    let mesh = build_chunk_mesh(&w, &textures, pos, &registry);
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
    let registry = BlockRegistry::default();
    let dirt = registry.get_id("dirt").unwrap();
    let textures = BlockTextures::from_registry(&registry);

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
            if p1 == pos || p2 == pos { dirt } else { BlockId::AIR }
        });
        let mut w = World::empty();
        let pos = ChunkPos::new(0, 0, 0);
        w.add_chunk_unchecked(pos, c);
        let mesh = build_chunk_mesh(&w, &textures, pos, &registry);
        let mesh = mesh_data_to_bevy(&mesh);
        let triangles = mesh.triangles().unwrap().count();
        assert_eq!(triangles, 20);
    }
}

#[test]
fn two_non_contiguous_blocks_have_24_triangles() {
    let registry = BlockRegistry::default();
    let dirt = registry.get_id("dirt").unwrap();
    let textures = BlockTextures::from_registry(&registry);

    let p1 = LocalPos::new(7, 7, 7);
    let p2 = LocalPos::new(7, 9, 7);
    let c = Chunk::from_function(|pos| {
        if p1 == pos || p2 == pos { dirt } else { BlockId::AIR }
    });
    let mut w = World::empty();
    let pos = ChunkPos::new(0, 0, 0);
    w.add_chunk_unchecked(pos, c);
    let mesh = build_chunk_mesh(&w, &textures, pos, &registry);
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
    let registry = BlockRegistry::default();
    let dirt = registry.get_id("dirt").unwrap();
    let textures = BlockTextures::from_registry(&registry);

    for pos in LocalPos::all() {
        if pos.x() != 0 && pos.y() != 0 && pos.z() != 0 {
            continue;
        }
        let chunk =
            Chunk::from_function(
                |p| {
                    if p == pos { dirt } else { BlockId::AIR }
                },
            );
        let mut w = World::empty();
        let pos = ChunkPos::new(0, 0, 0);
        w.add_chunk_unchecked(pos, chunk);
        let mesh = build_chunk_mesh(&w, &textures, pos, &registry);
        let mesh = mesh_data_to_bevy(&mesh);
        let triangles = mesh.triangles().unwrap().count();
        let vertices = mesh.count_vertices();
        let indices = mesh.indices().unwrap().len();
        assert_eq!(triangles, 12);
        assert_eq!(vertices, 24);
        assert_eq!(indices, 36);
    }
}
