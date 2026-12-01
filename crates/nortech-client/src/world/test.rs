use nortech_core::{
    BlockId, CHUNK_SIZE, Chunk, ChunkPos, registry::blocks::BlockRegistry,
};

use super::*;

fn get_chunk(
    pos: nortech_core::LocalPos,
    flip_x: bool,
    flip_z: bool,
    registry: &BlockRegistry,
) -> BlockId {
    let stone = registry.registry().get_id("stone").unwrap();
    let dirt = registry.registry().get_id("dirt").unwrap();
    let x = if flip_x { CHUNK_SIZE as u32 - pos.x() } else { pos.x() };
    let y = pos.y();
    let z = if flip_z { CHUNK_SIZE as u32 - pos.z() } else { pos.z() };
    if x > 6 {
        if y < 6 {
            stone
        } else if x >= y {
            if x % 2 == 0 { stone } else { dirt }
        } else {
            BlockId::AIR
        }
    } else {
        if y < 6 {
            stone
        } else if y < 7 {
            if (x + z) % 2 == 0 { stone } else { dirt }
        } else {
            BlockId::AIR
        }
    }
}

pub fn get_default_world() -> World {
    let registry = BlockRegistry::default();
    let mut w = World::empty();

    let chunk_poses = [
        ChunkPos::new(0, 0, 0),
        ChunkPos::new(1, 0, 0),
        ChunkPos::new(0, 0, 1),
        ChunkPos::new(1, 0, 1),
    ];

    let chunks = chunk_poses.iter().map(|cp| {
        (
            cp,
            Chunk::from_function(|pos| {
                get_chunk(pos, cp.z() % 2 == 1, cp.x() % 2 == 0, &registry)
            }),
        )
    });
    for chunk in chunks {
        w.add_chunk_unchecked(*chunk.0, chunk.1);
    }
    w
}
