use crate::{
    BlockId, BlockPos, Chunk, LocalPos, World, registry::BlockRegistry,
};

#[track_caller]
fn try_set_then_get(w: &mut World, pos: BlockPos, block: BlockId) {
    w.set_block(pos, block);
    assert_eq!(w.get_block(pos).unwrap(), block);
}

#[test]
fn set_then_get_returns_the_same_block() {
    let registry = BlockRegistry::default();
    let dirt = registry.get_id("dirt").unwrap();
    let stone = registry.get_id("stone").unwrap();
    let mut w = World::empty();
    try_set_then_get(&mut w, BlockPos::new(0, 0, 0), dirt);
    try_set_then_get(&mut w, BlockPos::new(100, 30, 40), stone);
    try_set_then_get(&mut w, BlockPos::new(-1, 0, 0), dirt);
    try_set_then_get(&mut w, BlockPos::new(-10, -2, -4), stone);
}

fn try_get_then_set_then_get_then_set(
    w: &mut World,
    pos: BlockPos,
    block: BlockId,
) {
    assert_eq!(None, w.get_block(pos));
    w.set_block(pos, block).unwrap();
    assert_eq!(w.get_block(pos).unwrap(), block);
    assert_eq!(None, w.set_block(pos, block));
}

#[test]
fn set_creates_chunks() {
    let registry = BlockRegistry::default();
    let dirt = registry.get_id("dirt").unwrap();
    let stone = registry.get_id("stone").unwrap();

    try_get_then_set_then_get_then_set(
        &mut World::empty(),
        BlockPos::new(0, 0, 0),
        dirt,
    );
    try_get_then_set_then_get_then_set(
        &mut World::empty(),
        BlockPos::new(100, 30, 40),
        stone,
    );
    try_get_then_set_then_get_then_set(
        &mut World::empty(),
        BlockPos::new(-1, 0, 0),
        dirt,
    );
    try_get_then_set_then_get_then_set(
        &mut World::empty(),
        BlockPos::new(-10, -2, -4),
        stone,
    );
}

#[test]
fn blocks_in_unloaded_chunks_do_not_exist() {
    let w = World::empty();
    assert_eq!(None, w.get_block(BlockPos::new(0, 0, 0)));
    assert_eq!(None, w.get_block(BlockPos::new(100, 30, 40)));
    assert_eq!(None, w.get_block(BlockPos::new(-1, 0, 0)));
    assert_eq!(None, w.get_block(BlockPos::new(-10, -2, -4)));
}

#[test]
fn blocks_in_unloaded_chunks_are_air() {
    let w = World::empty();
    assert_eq!(BlockId::AIR, w.get_block_or_air(BlockPos::new(0, 0, 0)));
    assert_eq!(BlockId::AIR, w.get_block_or_air(BlockPos::new(100, 30, 40)));
    assert_eq!(BlockId::AIR, w.get_block_or_air(BlockPos::new(-1, 0, 0)));
    assert_eq!(BlockId::AIR, w.get_block_or_air(BlockPos::new(-10, -2, -4)));
}

#[test]
fn unloaded_chunks_keep_their_blocks() {
    let registry = BlockRegistry::default();
    let dirt = registry.get_id("dirt").unwrap();
    let stone = registry.get_id("stone").unwrap();

    let mut w = World::empty();
    let pos = BlockPos::new(3, 4, 5);
    let chunk_pos = w.set_block(pos, stone).unwrap();

    assert!(w.unload_chunk(chunk_pos));
    assert!(!w.is_loaded(chunk_pos));
    assert_eq!(w.chunks().count(), 0);
    assert_eq!(w.get_block(pos), Some(stone));

    assert_eq!(w.set_block(BlockPos::new(0, 0, 0), dirt), None);
    assert_eq!(w.get_block(pos), Some(stone));

    assert!(w.load_chunk(chunk_pos));
    assert_eq!(w.chunks().count(), 1);
}

#[test]
fn only_generated_chunks_can_be_loaded() {
    let mut w = World::empty();
    let chunk_pos = BlockPos::new(0, 0, 0).chunk();
    assert!(!w.load_chunk(chunk_pos));
    assert!(!w.is_loaded(chunk_pos));
    assert!(!w.unload_chunk(chunk_pos));
}

#[test]
fn removed_chunks_leave_store_and_loaded_set() {
    let registry = BlockRegistry::default();
    let dirt = registry.get_id("dirt").unwrap();

    let mut w = World::empty();
    let pos = BlockPos::new(0, 0, 0);
    let chunk_pos = w.set_block(pos, dirt).unwrap();

    assert!(w.remove_chunk(chunk_pos).is_some());
    assert!(!w.is_loaded(chunk_pos));
    assert!(w.store().is_empty());
    assert_eq!(w.get_block(pos), None);
    assert!(!w.load_chunk(chunk_pos));
}

#[test]
fn chunk_serde_roundtrip() {
    let registry = BlockRegistry::default();
    let dirt = registry.get_id("dirt").unwrap();
    let stone = registry.get_id("stone").unwrap();
    let grass = registry.get_id("grass").unwrap();

    let pattern = [BlockId::AIR, dirt, stone, grass];
    let chunk =
        Chunk::from_function(|pos| pattern[pos.index() % pattern.len()]);

    let bytes = bincode::serialize(&chunk).unwrap();
    let decoded: Chunk = bincode::deserialize(&bytes).unwrap();

    for pos in LocalPos::all() {
        assert_eq!(decoded.get(pos), chunk.get(pos));
    }
}

#[test]
fn chunk_deserialize_rejects_wrong_block_count() {
    let registry = BlockRegistry::default();
    let dirt = registry.get_id("dirt").unwrap();

    let bytes = bincode::serialize(&vec![dirt; 3]).unwrap();
    assert!(bincode::deserialize::<Chunk>(&bytes).is_err());
}
