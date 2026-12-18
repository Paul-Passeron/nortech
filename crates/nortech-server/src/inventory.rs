use std::{collections::VecDeque, num::NonZeroU32};

use glam::Vec3;
use itertools::Itertools;
use nortech_core::{
    BlockId,
    inventory::{InsertResponse, Inventory, SlotRule},
    items::{ItemStack, dropped::DroppedItem},
    player::{INVENTORY_CAPACITY, PlayerId},
    protocol::InventorySyncMsg,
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

    /// If all slots are full, returns the first one. Otherwise, returns
    /// the first non-full one. None if no slot for this item was found
    pub fn get_first_slot_with_item(
        &self,
        stack: &ItemStack,
        player: PlayerId,
    ) -> Option<FirstSlotWithItemResult> {
        let state = self.player_state(player);
        let stack_size =
            Inventory::get_stack_size(&self.registries.items, &stack.item);
        let (slot, contents) = (0..INVENTORY_CAPACITY as usize)
            .filter_map(|slot| {
                let contents = state.inventory.get(slot)?;
                if contents.item_type() != stack.item_type() {
                    return None;
                }
                Some((slot, contents))
            })
            .find_or_first(|(_slot, contents)| contents.count() < stack_size)?;
        let insertable = stack_size.get() - contents.count.get();
        let insertable = insertable.min(stack.count().get());
        let leftover = stack.count().get() - insertable;

        let stack_with_count = |count| {
            let mut s = stack.clone();
            s.count = count;
            s
        };

        Some(FirstSlotWithItemResult {
            slot,
            insertable: (NonZeroU32::try_from(insertable)
                .ok()
                .map(stack_with_count)),
            leftover: (NonZeroU32::try_from(leftover)
                .ok()
                .map(stack_with_count)),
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

    pub fn give_to_player(
        &self,
        player_id: PlayerId,
        items: Vec<ItemStack>,
    ) -> GiveToPlayerResult {
        let mut worklist = VecDeque::from(items);
        let mut commands = Vec::new();
        let mut old_worklist = VecDeque::new();
        let mut impossible = Vec::new();
        while !worklist.is_empty() && worklist != old_worklist {
            let Some(stack) = worklist.pop_front() else {
                break;
            };
            let worked = if let Some(response) =
                self.get_first_slot_with_item(&stack, player_id)
            {
                let worked = response.insertable.is_some();
                if let Some(discarded) = response.leftover {
                    worklist.push_back(discarded);
                }
                if let Some(insertable) = response.insertable {
                    commands.push(Insertion {
                        slot: response.slot,
                        item_stack: insertable,
                    });
                }
                worked
            } else {
                false
            };

            if worked {
                continue;
            }

            if let Some(slot) = self
                .get_first_free_slot_in_client_inventory_accepting(
                    &stack, player_id,
                )
            {
                commands.push(Insertion { slot, item_stack: stack });
            } else {
                // Split the stack and move it back to the worklist or put in
                // impossible if a single item
                let (a, b) = split(stack);
                if let Some(b) = b {
                    worklist.push_back(a);
                    worklist.push_back(b);
                } else {
                    impossible.push(a);
                }
            }
            old_worklist = worklist.clone();
        }
        GiveToPlayerResult {
            commands,
            remaining: Vec::from_iter(worklist.into_iter().chain(impossible)),
        }
    }

    pub fn give_to_player_and_drop_remaining(
        &mut self,
        player: PlayerId,
        items: Vec<ItemStack>,
    ) {
        let GiveToPlayerResult { commands, mut remaining } =
            self.give_to_player(player, items);

        let Some(state) = self.players.get_mut(&player) else {
            return;
        };
        let pos = state.pos;
        let inventory = &mut state.inventory;
        for command in commands {
            let Ok(response) = inventory.insert(
                &self.registries.items,
                command.slot,
                command.item_stack,
            ) else {
                continue;
            };
            if let Some(leftover) = response.leftover {
                remaining.push(leftover);
            }
        }

        let inventory = inventory.clone();

        for remaining in remaining {
            let id = self.world.add_dropped_item(
                DroppedItem::new(remaining, pos, Vec3::ZERO)
                    .with_thrown_delay(),
            );
            self.announce_dropped_item(id);
        }
        let client = self.client_of_player(player);
        self.send(Client(client), InventorySyncMsg { inventory });
    }
}

fn split(stack: ItemStack) -> (ItemStack, Option<ItemStack>) {
    let count = stack.count().get();
    if count == 1 {
        return (stack, None);
    }
    let a_count = count / 2;
    let b_count = count - a_count;
    let mut a = stack.clone();
    let mut b = stack;
    a.count = a_count.try_into().unwrap();
    b.count = b_count.try_into().unwrap();
    (a, Some(b))
}

#[derive(Debug, Clone)]
pub struct Insertion {
    pub slot: usize,
    pub item_stack: ItemStack,
}

#[derive(Debug, Clone, Default)]
pub struct GiveToPlayerResult {
    pub commands: Vec<Insertion>,
    pub remaining: Vec<ItemStack>,
}

#[derive(Debug, Clone, Default)]
pub struct FirstSlotWithItemResult {
    pub slot: usize,
    pub insertable: Option<ItemStack>,
    pub leftover: Option<ItemStack>,
}

pub fn crafting_inventory() -> Inventory {
    const GRID_SIZE: usize = 4;
    Inventory::new(GRID_SIZE + 1)
        .with_slot_rule(GRID_SIZE, SlotRule::CannotInsertByClick)
}
