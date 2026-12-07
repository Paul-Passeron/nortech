use std::collections::{BTreeMap, BTreeSet};

use glam::Vec3;
use nortech_core::{
    player::PlayerId,
    protocol::{
        DroppedItemDeleteMsg, DroppedItemId, DroppedItemMergeMsg,
        DroppedItemUpdateMsg, InventorySyncMsg,
    },
};

use crate::{Server, Target};

impl Server {
    fn tick_dropped_items_physics(&mut self) -> BTreeSet<DroppedItemId> {
        let (world, dropped_items) = self.world.dropped_items_and_world();
        dropped_items
            .filter_map(|(id, item)| {
                item.step(world, &self.registries.blocks).then_some(id)
            })
            .collect()
    }

    fn get_closest_player(&self, pos: Vec3) -> Option<PlayerId> {
        let dist = |player| self.player_state(player).pos.distance_squared(pos);
        self.players().min_by(|a, b| dist(*a).total_cmp(&dist(*b)))
    }

    fn try_to_pickup_dropped_items(
        &mut self,
        updates: &mut BTreeSet<DroppedItemId>,
    ) {
        let mut pick_ups: BTreeMap<PlayerId, Vec<DroppedItemId>> =
            BTreeMap::new();
        for dropped_id in self.world.dropped_items() {
            let Some(player) = self.get_player_picking_up(dropped_id) else {
                continue;
            };
            pick_ups.entry(player).or_default().push(dropped_id);
        }
        for (player, pick_ups) in pick_ups {
            let client = self.client_of_player(player);
            for pick_up in pick_ups {
                if !self.pick_up(player, pick_up) {
                    continue;
                }
                updates.remove(&pick_up);
                self.remove_dropped_item(pick_up);
                self.send(
                    Target::Client(client),
                    DroppedItemDeleteMsg { id: pick_up },
                );
            }
        }
    }

    fn remove_dropped_item(&mut self, dropped_id: DroppedItemId) {
        self.world.remove_dropped_item(dropped_id);
    }

    fn pick_up(&mut self, player: PlayerId, pick_up_id: DroppedItemId) -> bool {
        let Some(pick_up) = self.world.get_dropped_item(pick_up_id) else {
            return false;
        };
        let Some(slot) = self
            .get_first_free_slot_in_client_inventory_accepting(
                pick_up.stack(),
                player,
            )
        else {
            return false;
        };

        let _ = self.players.get_mut(&player).unwrap().inventory.insert(
            &self.registries.items,
            slot,
            pick_up.stack().clone(),
        );

        self.sync_player_inventory(player);

        true
    }

    fn sync_player_inventory(&mut self, player: PlayerId) {
        let client = self.client_of_player(player);
        let inventory = self.player_state(player).inventory.clone();
        self.send(Target::Client(client), InventorySyncMsg { inventory });
    }

    fn is_there_a_block_between(&self, a: Vec3, b: Vec3) -> bool {
        let Some(direction) = (b - a).try_normalize() else {
            return false;
        };
        let raycast = self.world.world().raycast(a, direction, a.distance(b));
        raycast.is_some()
    }

    fn get_player_picking_up(
        &self,
        dropped_id: DroppedItemId,
    ) -> Option<PlayerId> {
        let dropped = self.world.get_dropped_item(dropped_id)?;
        if !dropped.can_be_picked_up() {
            return None;
        }

        let closest_id = self.get_closest_player(dropped.pos())?;
        let closest = self.player_state(closest_id);

        if closest.pos.distance(dropped.pos()) > dropped.pickup_radius() {
            return None;
        }

        if self.is_there_a_block_between(closest.pos, dropped.pos()) {
            return None;
        }

        Some(closest_id)
    }

    fn try_to_merge_items(&mut self, updates: &mut BTreeSet<DroppedItemId>) {
        let mut pool: BTreeSet<_> = self.world.dropped_items().collect();
        while let Some(dropped_id) = pool.pop_first() {
            let Some(dropped) = self.world.get_dropped_item(dropped_id) else {
                continue;
            };
            let Some(&mergee_id) = pool.iter().find(|mergee| {
                self.world.get_dropped_item(**mergee).is_some_and(|val| {
                    dropped.can_merge(val, &self.registries.items)
                })
            }) else {
                continue;
            };

            let Some(mergee) = self.world.get_dropped_item(mergee_id) else {
                continue;
            };

            let new_id = self.world.add_dropped_item(dropped.merged(mergee));

            updates.remove(&dropped_id);
            updates.remove(&mergee_id);

            self.remove_dropped_item(dropped_id);
            self.remove_dropped_item(mergee_id);

            let Some(new) = self.world.get_dropped_item(new_id) else {
                continue;
            };

            self.send(
                Target::HasChunk(new.chunk_pos()),
                DroppedItemMergeMsg {
                    items: [dropped_id, mergee_id],
                    new_id,
                    pos: new.pos(),
                },
            );
        }
    }

    pub fn tick_dropped_items(&mut self) {
        let mut updates = self.tick_dropped_items_physics();
        self.try_to_pickup_dropped_items(&mut updates);
        self.try_to_merge_items(&mut updates);
        for update_id in updates {
            let Some(update) = self.world.get_dropped_item(update_id) else {
                continue;
            };
            let chunk = update.chunk_pos();
            let pos = update.pos();
            self.send(
                Target::HasChunk(chunk),
                DroppedItemUpdateMsg { id: update_id, pos },
            );
        }
    }
}
