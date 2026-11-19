use crate::{BlockId, BlockPos, World};

#[track_caller]
fn try_set_then_get(w: &mut World, pos: BlockPos, block: BlockId) {
    w.set_block(pos, block);
    assert_eq!(w.get_block(pos).unwrap(), block);
}

#[test]
fn set_then_get_returns_the_same_block() {
    let mut w = World::empty();
    try_set_then_get(&mut w, BlockPos::new(0, 0, 0), BlockId::DIRT);
    try_set_then_get(&mut w, BlockPos::new(100, 30, 40), BlockId::STONE);
    try_set_then_get(&mut w, BlockPos::new(-1, 0, 0), BlockId::DIRT);
    try_set_then_get(&mut w, BlockPos::new(-10, -2, -4), BlockId::STONE);
}

fn try_get_then_set_then_get_then_set(w: &mut World, pos: BlockPos, block: BlockId) {
    assert_eq!(None, w.get_block(pos));
    w.set_block(pos, block).unwrap();
    assert_eq!(w.get_block(pos).unwrap(), block);
    assert_eq!(None, w.set_block(pos, block));
}

#[test]
fn set_creates_chunks() {
    try_get_then_set_then_get_then_set(&mut World::empty(), BlockPos::new(0, 0, 0), BlockId::DIRT);
    try_get_then_set_then_get_then_set(
        &mut World::empty(),
        BlockPos::new(100, 30, 40),
        BlockId::STONE,
    );
    try_get_then_set_then_get_then_set(&mut World::empty(), BlockPos::new(-1, 0, 0), BlockId::DIRT);
    try_get_then_set_then_get_then_set(
        &mut World::empty(),
        BlockPos::new(-10, -2, -4),
        BlockId::STONE,
    );
}
