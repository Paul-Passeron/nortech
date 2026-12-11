use std::collections::{BTreeMap, BTreeSet};

use glam::Vec3;
use nortech_core::{
    ChunkPos,
    player::PlayerId,
    protocol::{
        DroppedItemDeleteMsg, DroppedItemId, DroppedItemMergeMsg,
        DroppedItemUpdateMsg, InventorySyncMsg, ItemDroppedMsg, ServerMsg,
    },
};

use crate::{Server, Target, clients::ClientId};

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
            for pick_up in pick_ups {
                if !self.pick_up(player, pick_up) {
                    continue;
                }
                updates.remove(&pick_up);
                self.delete_dropped_item(pick_up);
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

            self.send_dropped_items_merge([dropped_id, mergee_id], new_id);
        }
    }

    pub fn tick_dropped_items(&mut self) {
        let mut updates = self.tick_dropped_items_physics();
        self.try_to_pickup_dropped_items(&mut updates);
        self.try_to_merge_items(&mut updates);
        for update_id in updates {
            self.send_dropped_item_update(update_id);
        }
    }

    fn send_to_player(&mut self, player: PlayerId, msg: impl Into<ServerMsg>) {
        let client = self.client_of_player(player);
        self.send(Target::Client(client), msg);
    }

    fn has_seen(&self, player: PlayerId, id: DroppedItemId) -> bool {
        self.player_state(player).seen_dropped_items.contains(&id)
    }

    fn set_seen(&mut self, player: PlayerId, id: DroppedItemId, seen: bool) {
        let seen_items =
            &mut self.players.get_mut(&player).unwrap().seen_dropped_items;
        if seen {
            seen_items.insert(id);
        } else {
            seen_items.remove(&id);
        }
    }

    fn players_who_saw(&self, id: DroppedItemId) -> Vec<PlayerId> {
        self.players().filter(|&p| self.has_seen(p, id)).collect()
    }

    /// Sends `player` the full state of `id` and marks it as seen.
    pub(crate) fn show_dropped_item(
        &mut self,
        player: PlayerId,
        id: DroppedItemId,
    ) {
        let Some(item) = self.world.get_dropped_item(id) else {
            return;
        };
        let msg =
            ItemDroppedMsg { id, pos: item.pos(), item: item.stack().clone() };
        self.send_to_player(player, msg);
        self.set_seen(player, id, true);
    }

    /// Shows `id` to every player that has its chunk but hasn't seen it yet.
    pub(crate) fn announce_dropped_item(&mut self, id: DroppedItemId) {
        let Some(item) = self.world.get_dropped_item(id) else {
            return;
        };
        let chunk = item.chunk_pos();
        let newcomers: Vec<_> = self
            .players()
            .filter(|&p| {
                !self.has_seen(p, id)
                    && self
                        .client_state(self.client_of_player(p))
                        .sent_chunks
                        .contains(&chunk)
            })
            .collect();
        for player in newcomers {
            self.show_dropped_item(player, id);
        }
    }

    /// Sends the new position of `id` to every player that saw it, and shows
    /// it to the players whose chunks it just entered.
    pub(crate) fn send_dropped_item_update(&mut self, id: DroppedItemId) {
        let Some(item) = self.world.get_dropped_item(id) else {
            return;
        };
        let msg = DroppedItemUpdateMsg { id, pos: item.pos() };
        for player in self.players_who_saw(id) {
            self.send_to_player(player, msg.clone());
        }
        self.announce_dropped_item(id);
    }

    /// Removes `id` from the world and tells every player that saw it.
    pub(crate) fn delete_dropped_item(&mut self, id: DroppedItemId) {
        self.remove_dropped_item(id);
        for player in self.players_who_saw(id) {
            self.send_to_player(player, DroppedItemDeleteMsg { id });
            self.set_seen(player, id, false);
        }
    }

    fn send_dropped_items_merge(
        &mut self,
        items: [DroppedItemId; 2],
        new_id: DroppedItemId,
    ) {
        let Some(new) = self.world.get_dropped_item(new_id) else {
            return;
        };
        let merge = DroppedItemMergeMsg { items, new_id, pos: new.pos() };

        let players: Vec<_> = self.players().collect();
        for player in players {
            let seen = items.map(|id| self.has_seen(player, id));
            for id in items {
                self.set_seen(player, id, false);
            }
            match seen {
                [true, true] => {
                    self.send_to_player(player, merge.clone());
                    self.set_seen(player, new_id, true);
                }
                [true, false] | [false, true] => {
                    let old = if seen[0] { items[0] } else { items[1] };
                    self.send_to_player(
                        player,
                        DroppedItemDeleteMsg { id: old },
                    );
                    self.show_dropped_item(player, new_id);
                }
                [false, false] => (),
            }
        }
        self.announce_dropped_item(new_id);
    }

    pub(crate) fn forget_dropped_items_in_chunk(
        &mut self,
        client: ClientId,
        chunk: ChunkPos,
    ) {
        let Some(player) = self.player_of_client(client) else {
            return;
        };
        let in_chunk: Vec<_> = self
            .player_state(player)
            .seen_dropped_items
            .iter()
            .copied()
            .filter(|&id| {
                self.world
                    .get_dropped_item(id)
                    .is_some_and(|item| item.chunk_pos() == chunk)
            })
            .collect();
        for id in in_chunk {
            self.send_to_player(player, DroppedItemDeleteMsg { id });
            self.set_seen(player, id, false);
        }
    }
}
