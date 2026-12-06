use nortech_core::{
    BlockId, BlockPos, Chunk, ChunkPos, World, registry::blocks::BlockRegistry,
};

use crate::world::prediction::edits::PendingEdits;

fn setup() -> (World, BlockPos, BlockId) {
    let mut world = World::empty();
    world.add_chunk_unchecked(ChunkPos::new(0, 0, 0), Chunk::empty());
    let stone = BlockRegistry::default().get_id("stone").unwrap();
    (world, BlockPos::new(3, 4, 5), stone)
}

#[test]
fn prediction_is_applied_straight_away() {
    let (mut world, pos, stone) = setup();
    let mut edits = PendingEdits::default();
    edits.predict(&mut world, pos, stone);
    assert_eq!(world.get_block(pos), Some(stone));
}

#[test]
fn ids_increase() {
    let (mut world, pos, stone) = setup();
    let mut edits = PendingEdits::default();
    let a = edits.predict(&mut world, pos, stone);
    let b = edits.predict(&mut world, pos, BlockId::AIR);
    assert_eq!(b, a.next());
}

#[test]
fn right_prediction_changes_nothing() {
    let (mut world, pos, stone) = setup();
    let mut edits = PendingEdits::default();
    let id = edits.predict(&mut world, pos, stone);
    assert!(!edits.answered(&mut world, id, pos, stone));
    assert_eq!(world.get_block(pos), Some(stone));
}

#[test]
fn refused_prediction_is_corrected() {
    let (mut world, pos, stone) = setup();
    let mut edits = PendingEdits::default();
    let id = edits.predict(&mut world, pos, stone);
    assert!(edits.answered(&mut world, id, pos, BlockId::AIR));
    assert_eq!(world.get_block(pos), Some(BlockId::AIR));
}

#[test]
fn late_answer_does_not_overwrite_newer_prediction() {
    let (mut world, pos, stone) = setup();
    let mut edits = PendingEdits::default();
    let place = edits.predict(&mut world, pos, stone);
    let brk = edits.predict(&mut world, pos, BlockId::AIR);

    // The answer to the place arrives while the break is pending.
    assert!(!edits.answered(&mut world, place, pos, stone));
    assert_eq!(world.get_block(pos), Some(BlockId::AIR));

    assert!(!edits.answered(&mut world, brk, pos, BlockId::AIR));
    assert_eq!(world.get_block(pos), Some(BlockId::AIR));
}

#[test]
fn others_changes_wait_for_our_answer() {
    let (mut world, pos, stone) = setup();
    let dirt = BlockRegistry::default().get_id("dirt").unwrap();
    let mut edits = PendingEdits::default();
    let id = edits.predict(&mut world, pos, stone);

    // Someone placed dirt there first: ignored while our edit is pending,
    // and our refused edit's answer brings the dirt.
    assert!(!edits.server_changed(&mut world, pos, dirt));
    assert_eq!(world.get_block(pos), Some(stone));
    assert!(edits.answered(&mut world, id, pos, dirt));
    assert_eq!(world.get_block(pos), Some(dirt));

    // Nothing pending any more: applied directly.
    assert!(edits.server_changed(&mut world, pos, BlockId::AIR));
    assert_eq!(world.get_block(pos), Some(BlockId::AIR));
}

#[test]
fn snapshot_keeps_pending_predictions() {
    let (mut world, pos, stone) = setup();
    let mut edits = PendingEdits::default();
    edits.predict(&mut world, pos, stone);

    let chunk = pos.chunk();
    world.add_or_replace_chunk(chunk, Chunk::empty());
    edits.reapply(&mut world, chunk);
    assert_eq!(world.get_block(pos), Some(stone));
}

#[test]
fn unknown_chunks_are_ignored() {
    let mut world = World::empty();
    let edits = PendingEdits::default();
    let pos = BlockPos::new(100, 0, 0);
    assert!(!edits.server_changed(&mut world, pos, BlockId::AIR));
    assert_eq!(world.get_block(pos), None);
}
