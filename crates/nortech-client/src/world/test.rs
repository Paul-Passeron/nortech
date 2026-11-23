use super::*;

#[test]
fn loads_exactly_capacity_chunks_around_position() {
    let mut w = get_default_world_res();
    let changes = w.generate_and_unload_chunks_around_position(BlockPos::new(8, 8, 8), 27);
    assert_eq!(changes.loaded.len(), 27);
    assert!(changes.unloaded.is_empty());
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
    assert!(changes.loaded.is_empty());
    assert!(changes.unloaded.is_empty());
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
