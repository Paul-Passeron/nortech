use std::collections::VecDeque;

use bevy::prelude::Resource;
use nortech_core::{BlockId, BlockPos, ChunkPos, World, protocol::EditId};

#[derive(Debug, Clone, Copy)]
struct PendingEdit {
    id: EditId,
    pos: BlockPos,
    block: BlockId,
}

/// Edits applied by the client that the server hasn't answered yet, oldest
/// first.
#[derive(Debug, Default, Resource)]
pub struct PendingEdits {
    next_id: EditId,
    pending: VecDeque<PendingEdit>,
}

impl PendingEdits {
    /// Applies the client's own edit to `world` and returns the id to send
    /// with it.
    pub fn predict(
        &mut self,
        world: &mut World,
        pos: BlockPos,
        block: BlockId,
    ) -> EditId {
        let id = self.next_id;
        self.next_id = id.next();
        world.set_block(pos, block);
        self.pending.push_back(PendingEdit { id, pos, block });
        id
    }

    /// Applies a `BlockChanged` from the server, unless one of our edits at
    /// `pos` is pending. Returns whether `world` changed.
    pub fn server_changed(
        &self,
        world: &mut World,
        pos: BlockPos,
        block: BlockId,
    ) -> bool {
        !self.is_pending(pos) && set_if_different(world, pos, block)
    }

    /// Applies the server's answer to our edit `id`: `block` is what is
    /// really at `pos`. Only applied if no newer edit at `pos` is pending.
    /// Returns whether `world` changed, i.e. whether the prediction was wrong.
    pub fn answered(
        &mut self,
        world: &mut World,
        id: EditId,
        pos: BlockPos,
        block: BlockId,
    ) -> bool {
        self.pending.retain(|edit| edit.id != id);
        !self.is_pending(pos) && set_if_different(world, pos, block)
    }

    /// Puts the pending predictions in `chunk` back after the chunk was
    /// replaced by a snapshot from the server.
    pub fn reapply(&self, world: &mut World, chunk: ChunkPos) {
        for edit in self.pending.iter().filter(|e| e.pos.chunk() == chunk) {
            world.set_block(edit.pos, edit.block);
        }
    }

    fn is_pending(&self, pos: BlockPos) -> bool {
        self.pending.iter().any(|edit| edit.pos == pos)
    }
}

/// Sets the block at `pos` if its chunk is known and the block differs.
/// Returns whether `world` changed.
fn set_if_different(world: &mut World, pos: BlockPos, block: BlockId) -> bool {
    world.get_block(pos).is_some_and(|current| current != block)
        && world.set_block(pos, block)
}

#[cfg(test)]
mod test {
    use nortech_core::{Chunk, registry::blocks::BlockRegistry};

    use super::*;

    fn setup() -> (World, BlockPos, BlockId) {
        let mut world = World::empty();
        world.add_chunk_unchecked(ChunkPos::new(0, 0, 0), Chunk::empty());
        let stone =
            BlockRegistry::default().registry().get_id("stone").unwrap();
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
        let dirt = BlockRegistry::default().registry().get_id("dirt").unwrap();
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
}
