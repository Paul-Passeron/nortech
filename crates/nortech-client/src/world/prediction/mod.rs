use std::collections::VecDeque;

use bevy::prelude::Resource;
use nortech_core::{BlockId, BlockPos, ChunkPos, World, protocol::EditId};

#[cfg(test)]
mod test;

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
