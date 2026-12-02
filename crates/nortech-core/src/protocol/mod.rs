use std::fmt;

use glam::Vec3;
use macros::messages;
use serde::{Deserialize, Serialize};

use crate::{
    BlockId, BlockPos, Chunk, ChunkPos,
    items::{Inventory, ItemStack},
    player::PlayerId,
    registry::Registries,
};

pub mod channel;
mod macros;
pub mod network;
pub mod transport;

messages! {
    #[derive(PartialEq)]
    pub enum ClientMsg {

        #[derive(PartialEq, Eq)]
        Hello(HelloMsg) {
            pub name: String,
        },

        #[derive(Copy, PartialEq)]
        PlayerMove(PlayerMoveMsg) {
            pub pos: Vec3,
            pub yaw: f32,
            pub pitch: f32,
        },

        #[derive(Copy, PartialEq, Eq)]
        BreakBlock(BreakBlockMsg) {
            pub id: EditId,
            pub pos: BlockPos,
        },

        /// Places the block of the item in inventory slot `slot` at `pos`,
        /// using up one of that item. The server works out the block from the
        /// slot's item, so a client can only place what it actually holds.
        #[derive(Copy, PartialEq, Eq)]
        PlaceBlock(PlaceBlockMsg) {
            pub id: EditId,
            pub pos: BlockPos,
            pub slot: usize,
        },

        #[derive(Copy, PartialEq, Eq)]
        Bye(ByeMsg) {},
    }
}

messages! {
    pub enum ServerMsg {
        #[derive(PartialEq)]
        Welcome(WelcomeMsg) {
            pub player_id: PlayerId,
            pub spawn: Vec3,
            pub registries: Registries,
            pub inventory: Inventory,
        },

        ChunkData(ChunkDataMsg) custom_debug {
            pub pos: ChunkPos,
            pub chunk: Chunk,
        },

        #[derive(Copy, PartialEq, Eq)]
        ChunkUnload(ChunkUnloadMsg) {
            pub pos: ChunkPos,
        },

        /// A block changed because of something else than this client's own
        /// edits (those are answered with `EditResult`).
        #[derive(Copy, PartialEq, Eq)]
        BlockChanged(BlockChangedMsg) {
            pub pos: BlockPos,
            pub block: BlockId,
        },

        /// Answer to the client's `BreakBlock` / `PlaceBlock` with this `id`,
        /// accepted or not: `block` is what is really at `pos` afterwards.
        #[derive(Copy, PartialEq, Eq)]
        EditResult(EditResultMsg) {
            pub id: EditId,
            pub pos: BlockPos,
            pub block: BlockId,
        },

        #[derive(PartialEq, Eq)]
        InventoryUpdate(InventoryUpdateMsg) {
           pub action: InventoryUpdateAction
        },

        #[derive(PartialEq, Eq)]
        InventorySync(InventorySyncMsg) {
            pub inventory: Inventory,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InventoryUpdateAction {
    Insert { slot: usize, item_stack: ItemStack },
    Extract { slot: usize, max_ammount: u32 },
}

/// Numbers a client's block edits, so that its predictions can be matched
/// with the server's `EditResult`s. Only compared for equality, so wrapping
/// around is fine.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize,
)]
pub struct EditId(pub u32);

impl EditId {
    /// The id following this one.
    #[must_use]
    pub const fn next(self) -> Self {
        Self(self.0.wrapping_add(1))
    }
}

impl fmt::Debug for ChunkDataMsg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let _ = &self.chunk;
        f.debug_struct("ChunkDataMsg")
            .field("pos", &self.pos)
            .field_with("chunk", |fmt| write!(fmt, "[...]"))
            .finish()
    }
}
