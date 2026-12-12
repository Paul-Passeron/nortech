use std::{fmt, num::NonZeroU32};

use glam::Vec3;
use macros::messages;
use serde::{Deserialize, Serialize};

use crate::{
    BlockId, BlockPos, Chunk, ChunkPos,
    inventory::Inventory,
    items::ItemStack,
    menu::{ClickButton, MenuId, MenuView, SlotRef},
    player::{PlayerId, PlayerPosition},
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
            pub id: MoveId,
            pub pos: Vec3,
            pub yaw: f32,
            pub pitch: f32,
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

        /// Right click on the block at `pos`: open its menu, flip its lever,
        /// ... Unlike `PlaceBlock` it isn't predicted, the client waits for
        /// the server (an `OpenMenu`, a `BlockChanged`, or nothing).
        #[derive(Copy, PartialEq, Eq)]
        UseBlock(UseBlockMsg) {
            pub pos: BlockPos,
        },

        /// Click on a slot of the open menu `menu`. Dropped by the server if
        /// `menu` isn't the menu this client has open.
        #[derive(Copy, PartialEq, Eq)]
        MenuClick(MenuClickMsg) {
            pub menu: MenuId,
            pub slot: SlotRef,
            pub button: ClickButton,
        },

        #[derive(Copy, PartialEq, Eq)]
        InventoryClick(InventoryClickMsg) {
            pub slot: u16,
            pub button: ClickButton,
        },

        /// The player closed `menu` (Escape, E, ...).
        #[derive(Copy, PartialEq, Eq)]
        CloseMenu(CloseMenuMsg) {
            pub menu: MenuId,
        },

        #[derive(PartialEq, Eq)]
        DropItem(DropItemMsg) {
            pub slot: u16,
            pub amount: NonZeroU32,
        },

        #[derive(PartialEq, Eq)]
        ToggleInventory(ToggleInventoryMsg) {
        },

        #[derive(Copy, PartialEq, Eq)]
        Bye(ByeMsg) {},

        #[derive(Copy, PartialEq, Eq)]
        StartBreaking(StartBreakingMsg) {
            pub pos: BlockPos,
        },

        #[derive(Copy, PartialEq, Eq)]
        AbortBreaking(AbortBreakingMsg) {},

        #[derive(Copy, PartialEq, Eq)]
        SelectSlot(SelectSlotMsg) {
            pub slot: usize,
        },

        #[derive(Copy, PartialEq, Eq)]
        BreakBlock(BreakBlockMsg) {
            pub id: EditId,
            pub pos: BlockPos,
        },
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerInfo {
    pub id: PlayerId,
    pub name: String,
    pub position: PlayerPosition,
}

messages! {
    pub enum ServerMsg {
        Welcome(WelcomeMsg) {
            pub player_id: PlayerId,
            pub spawn: Vec3,
            pub registries: Box<Registries>,
            pub inventory: Inventory,
            pub players: Vec<PlayerInfo>

        },

        ChunkData(ChunkDataMsg) custom_debug {
            pub pos: ChunkPos,
            pub chunk: Chunk,
            pub players_in_chunk: Vec<PlayerInfo>,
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
        },

        /// Opens a menu, replacing the one already open if any.
        #[derive(PartialEq, Eq)]
        OpenMenu(OpenMenuMsg) {
            pub menu: MenuId,
            pub view: MenuView,
        },

        /// New contents for the open menu `menu`. Ignored by the client if
        /// that menu isn't open anymore.
        #[derive(PartialEq, Eq)]
        MenuUpdate(MenuUpdateMsg) {
            pub menu: MenuId,
            pub view: MenuView,
        },

        /// The server closed `menu`: its block was broken, the player walked
        /// away, ... Not sent back as an answer to the client's `CloseMenu`.
        #[derive(Copy, PartialEq, Eq)]
        MenuClosed(MenuClosedMsg) {
            pub menu: MenuId,
        },

        /// What the player holds on the cursor.
        #[derive(PartialEq, Eq)]
        HeldSync(HeldSyncMsg) {
            pub held: Option<ItemStack>,
        },


        /// A new player connected to the server
        PlayerConnected(PlayerConnectedMsg) {
            pub player: PlayerId,
            pub name: String,
            pub position: PlayerPosition,
        },

        /// A player just disconnected from the server
        PlayerDisconnected(PlayerDisconnectedMsg) {
            pub player: PlayerId,
        },

        /// This player moved. This is broadcasted to all players within range,
        /// and can include this client as well.
        PlayerMoved(PlayerMovedMsg) {
           pub player: PlayerId,
           pub id: MoveId,
           pub translation: Vec3,
           pub yaw: f32,
           pub pitch: f32,
        },

        ItemDropped(ItemDroppedMsg) {
            pub id: DroppedItemId,
            pub pos: Vec3,
            pub item: ItemStack,
        },

        DroppedItemUpdate(DroppedItemUpdateMsg) {
            pub id: DroppedItemId,
            pub pos: Vec3,
        },

        DroppedItemsMerge(DroppedItemMergeMsg) {
            pub items: [DroppedItemId; 2],
            pub new_id: DroppedItemId,
            pub pos: Vec3,
        },

        DroppedItemsDelete(DroppedItemDeleteMsg) {
            pub id: DroppedItemId,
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

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize,
)]
pub struct MoveId(pub u32);

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Default,
    Serialize,
    Deserialize,
)]
pub struct DroppedItemId(pub u32);

impl MoveId {
    /// That assumes that two ids meaningfully compared are at least `u32::MAX /
    /// 2` apart
    pub const fn is_newer(self, than: Self) -> bool {
        self.0.wrapping_sub(than.0).cast_signed() > 0
    }

    pub fn is_newer_or_same(self, than: Self) -> bool {
        self == than || self.is_newer(than)
    }

    #[must_use]
    pub const fn next(self) -> Self {
        Self(self.0.wrapping_add(1))
    }
}

impl EditId {
    /// The id following this one.
    #[must_use]
    pub const fn next(self) -> Self {
        Self(self.0.wrapping_add(1))
    }
}

impl DroppedItemId {
    /// The id following this one.
    #[must_use]
    pub const fn next(self) -> Self {
        Self(self.0.wrapping_add(1))
    }
}

impl fmt::Debug for ChunkDataMsg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let _ = &self.chunk;
        let _ = &self.players_in_chunk;
        f.debug_struct("ChunkDataMsg")
            .field("pos", &self.pos)
            .field_with("chunk", |fmt| write!(fmt, "[...]"))
            .field_with("players_in_chunk", |fmt| write!(fmt, "[...]"))
            .finish()
    }
}
