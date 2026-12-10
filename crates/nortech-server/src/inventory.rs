use nortech_core::{
    BlockId,
    inventory::{InsertResponse, Inventory, SlotRule},
    items::ItemStack,
    player::PlayerId,
};

use crate::Server;

impl Server {
    pub fn get_first_free_slot_in_client_inventory_accepting(
        &self,
        stack: &ItemStack,
        player: PlayerId,
    ) -> Option<usize> {
        let state = self.player_state(player);
        (0..state.inventory.slot_count()).find(|&slot| {
            state.inventory.preview_insert(
                &self.registries.items,
                slot,
                stack.clone(),
            ) == Ok(InsertResponse { leftover: None })
        })
    }

    /// The block placed by the item in `slot` of `player`'s inventory, or
    /// `None` if the slot is empty or invalid, or its item places no block.
    pub fn block_of_slot(
        &self,
        player: PlayerId,
        slot: usize,
    ) -> Option<BlockId> {
        let stack = self.player_state(player).inventory.get(slot)?;
        self.registries.items.get_from_id(stack.id())?.block
    }
}

pub fn crafting_inventory() -> Inventory {
    const GRID_SIZE: usize = 4;
    Inventory::new(GRID_SIZE + 1)
        .with_slot_rule(GRID_SIZE, SlotRule::CannotInsertByClick)
}
