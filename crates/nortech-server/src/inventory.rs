use glam::Vec3;
use nortech_core::{
    BlockId,
    inventory::{InsertResponse, Inventory, SlotRule},
    items::{ItemStack, dropped::DroppedItem},
    player::PlayerId,
    protocol::InventorySyncMsg,
    registry::items::ItemRegistry,
};

use crate::{Server, Target::Client};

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

    /// Puts `items` in `player`'s inventory and drops at their feet what
    /// doesn't fit.
    pub fn give_to_player_and_drop_remaining(
        &mut self,
        player: PlayerId,
        items: Vec<ItemStack>,
    ) {
        let Some(state) = self.players.get_mut(&player) else {
            return;
        };
        let pos = state.pos;
        let remaining: Vec<_> = items
            .into_iter()
            .filter_map(|stack| {
                give(&mut state.inventory, &self.registries.items, stack)
            })
            .collect();
        let inventory = state.inventory.clone();

        for stack in remaining {
            let id = self.world.add_dropped_item(
                DroppedItem::new(stack, pos, Vec3::ZERO).with_thrown_delay(),
            );
            self.announce_dropped_item(id);
        }
        let client = self.client_of_player(player);
        self.send(Client(client), InventorySyncMsg { inventory });
    }
}

/// Puts `stack` in `inventory`: first in slots holding the same item, then in
/// empty ones. Returns what doesn't fit.
pub fn give(
    inventory: &mut Inventory,
    registry: &ItemRegistry,
    stack: ItemStack,
) -> Option<ItemStack> {
    let holds = |slot| inventory.get(slot).map(|s: &ItemStack| s.item.clone());
    let (same, empty): (Vec<_>, Vec<_>) = (0..inventory.slot_count())
        .filter(|&slot| holds(slot).is_none_or(|item| item == stack.item))
        .partition(|&slot| holds(slot).is_some());

    let mut left = Some(stack);
    for slot in same.into_iter().chain(empty) {
        let stack = left?;
        left = inventory
            .insert(registry, slot, stack)
            .expect("slot is in the inventory")
            .leftover;
    }
    left
}

pub fn crafting_inventory() -> Inventory {
    const GRID_SIZE: usize = 4;
    Inventory::new(GRID_SIZE + 1)
        .with_slot_rule(GRID_SIZE, SlotRule::CannotInsertByClick)
}
