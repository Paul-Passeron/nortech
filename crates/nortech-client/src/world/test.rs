use nortech_core::{BlockId, Chunk};

use super::*;

const fn get_chunk(pos: nortech_core::LocalPos, flip_x: bool, flip_z: bool) -> BlockId {
    let x = if flip_x {
        CHUNK_SIZE as u32 - pos.x()
    } else {
        pos.x()
    };
    let y = pos.y();
    let z = if flip_z {
        CHUNK_SIZE as u32 - pos.z()
    } else {
        pos.z()
    };
    if x > 6 {
        if y < 6 {
            BlockId::STONE
        } else if x >= y {
            if x % 2 == 0 {
                BlockId::STONE
            } else {
                BlockId::DIRT
            }
        } else {
            BlockId::AIR
        }
    } else {
        if y < 6 {
            BlockId::STONE
        } else if y < 7 {
            if (x + z) % 2 == 0 {
                BlockId::STONE
            } else {
                BlockId::DIRT
            }
        } else {
            BlockId::AIR
        }
    }
}

pub fn get_default_world() -> World {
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
            Chunk::from_function(|pos| get_chunk(pos, cp.z() % 2 == 1, cp.x() % 2 == 0)),
        )
    });
    for chunk in chunks {
        w.add_chunk_unchecked(*chunk.0, chunk.1);
    }
    w
}

#[test]
fn loads_exactly_capacity_chunks_around_position() {
    let mut w = get_default_world_res();
    let changes = w.generate_and_unload_chunks_around_position(BlockPos::new(8, 8, 8), 27);
    assert_eq!(changes.loaded.len(), 27);
    assert_eq!(changes.unloaded, &[]);
    assert_eq!(w.world.chunks().count(), 27);
    assert!(w.world.is_loaded(ChunkPos::new(-1, -1, -1)));
    assert!(w.world.is_loaded(ChunkPos::new(1, 1, 1)));
}

#[test]
fn prefers_chunks_on_the_side_the_player_stands_on() {
    let mut w = get_default_world_res();
    w.generate_and_unload_chunks_around_position(BlockPos::new(15, 8, 8), 2);
    assert!(w.world.is_loaded(ChunkPos::new(0, 0, 0)));
    assert!(w.world.is_loaded(ChunkPos::new(1, 0, 0)));

    w.generate_and_unload_chunks_around_position(BlockPos::new(0, 8, 8), 2);
    assert!(w.world.is_loaded(ChunkPos::new(0, 0, 0)));
    assert!(w.world.is_loaded(ChunkPos::new(-1, 0, 0)));
    assert!(!w.world.is_loaded(ChunkPos::new(1, 0, 0)));
}

#[test]
fn small_moves_near_the_chunk_center_change_nothing() {
    let mut w = get_default_world_res();
    w.generate_and_unload_chunks_around_position(BlockPos::new(8, 8, 8), 27);
    let changes = w.generate_and_unload_chunks_around_position(BlockPos::new(7, 7, 7), 27);
    assert_eq!(&changes.loaded, &[]);
    assert_eq!(&changes.unloaded, &[]);
}

#[test]
fn moving_away_unloads_but_keeps_chunks_in_store() {
    let mut w = get_default_world_res();
    w.generate_and_unload_chunks_around_position(BlockPos::new(8, 8, 8), 27);
    w.world.set_block(BlockPos::new(-1, 0, 0), BlockId::STONE);

    let changes = w.generate_and_unload_chunks_around_position(BlockPos::new(24, 8, 8), 27);
    assert_eq!(changes.unloaded.len(), 9);
    assert_eq!(changes.loaded.len(), 9);
    assert_eq!(w.world.chunks().count(), 27);
    assert_eq!(w.world.store().len(), 36);
    assert!(!w.world.is_loaded(ChunkPos::new(-1, 0, 0)));

    w.generate_and_unload_chunks_around_position(BlockPos::new(8, 8, 8), 27);
    assert_eq!(w.world.store().len(), 36);
    assert!(w.world.is_loaded(ChunkPos::new(-1, 0, 0)));
    assert_eq!(
        w.world.get_block(BlockPos::new(-1, 0, 0)),
        Some(BlockId::STONE)
    );
}
