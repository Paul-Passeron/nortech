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
        assert_eq!(Some(path), registry.get(name).unwrap().texture.as_ref());
    }
}

#[test]
fn single_block_has_12_faces() {
    let registry = BlockRegistry::default();
    let dirt = registry.get_id("dirt").unwrap();
    let block_textures = BlockTextures::from_registry(&registry);

    let p = LocalPos::new(7, 7, 7);
    let c =
        Chunk::from_function(|pos| if p == pos { dirt } else { BlockId::AIR });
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
        let chunk =
            Chunk::from_function(
                |p| {
                    if p == pos { dirt } else { BlockId::AIR }
                },
            );
        let mut world = World::empty();
        let pos = ChunkPos::new(0, 0, 0);
        world.add_chunk_unchecked(pos, chunk);
        let mesh = build_chunk_mesh(&world, &block_textures, pos, &registry);
        assert_eq!(mesh.indices.len(), 12);
    }
}

fn dirt_world(is_dirt: impl Fn(LocalPos) -> bool) -> MeshData {
    let registry = BlockRegistry::default();
    let dirt = registry.get_id("dirt").unwrap();
    let block_textures = BlockTextures::from_registry(&registry);
    let chunk =
        Chunk::from_function(|p| if is_dirt(p) { dirt } else { BlockId::AIR });
    let mut world = World::empty();
    let pos = ChunkPos::new(0, 0, 0);
    world.add_chunk_unchecked(pos, chunk);
    build_chunk_mesh(&world, &block_textures, pos, &registry)
}

#[test]
fn sky_light_matches_vertices() {
    let mesh = single_block_mesh();
    assert_eq!(mesh.sky_light.len(), mesh.positions.len());
}

#[test]
fn open_ground_is_fully_lit() {
    let mesh = dirt_world(|p| p.y() < 8);
    for (light, normal) in mesh.sky_light.iter().zip(&mesh.normals) {
        if normal[1] == 1 {
            assert!((light - 1.0).abs() < f32::EPSILON, "{light}");
        }
    }
}

#[test]
fn enclosed_cave_is_dark() {
    // Solid chunk with a hollow room in the middle.
    let room = 4..12;
    let mesh = dirt_world(|p| {
        !(room.contains(&p.x())
            && room.contains(&p.y())
            && room.contains(&p.z()))
    });
    let inside = mesh
        .positions
        .iter()
        .zip(&mesh.sky_light)
        .filter(|(p, _)| p.iter().all(|&c| (4..=12).contains(&c)));
    for (pos, light) in inside {
        assert!(light.abs() < f32::EPSILON, "{pos:?}: {light}");
    }
}

fn single_block_mesh() -> MeshData {
    let registry = BlockRegistry::default();
    let dirt = registry.get_id("dirt").unwrap();
    let block_textures = BlockTextures::from_registry(&registry);

    let p = LocalPos::new(7, 7, 7);
    let chunk =
        Chunk::from_function(|pos| if pos == p { dirt } else { BlockId::AIR });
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
