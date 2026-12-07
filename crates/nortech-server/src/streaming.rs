use std::collections::HashSet;

use nortech_core::{
    BlockPos, ChunkPos,
    player::PlayerId,
    protocol::{ChunkDataMsg, ChunkUnloadMsg, ItemDroppedMsg},
    streaming::closest_chunks,
};

use crate::{Server, Target, clients::ClientId};

/// The chunks a client should have, computed for one block position of its
/// player.
#[derive(Debug, Clone)]
pub struct WantedChunks {
    pub around: BlockPos,
    pub chunks: Vec<ChunkPos>,
    pub complete: bool,
}

impl Server {
    /// Loads the chunks players want, unloads the others, and streams them
    /// to the clients. Players that haven't changed block and have all their
    /// chunks cost nothing.
    pub fn load_and_unload_chunks_around_players(&mut self) {
        let players: Vec<PlayerId> = self.players().collect();

        let mut changed = std::mem::take(&mut self.wanted_chunks_changed);
        for &player in &players {
            changed |= self.update_wanted_chunks(player);
        }
        if changed {
            self.load_wanted_chunks();
        }

        for player in players {
            self.send_wanted_chunks(self.client_of_player(player));
        }
    }

    /// Recomputes the chunks `player` wants if they moved to another block.
    /// Returns whether they did.
    fn update_wanted_chunks(&mut self, player: PlayerId) -> bool {
        let pos = self.player_state(player).pos.floor().as_ivec3();
        let pos = BlockPos::new(pos.x, pos.y, pos.z);
        let count = self.player_chunk_load_count as usize;
        let client = self.client_of_player(player);
        let state = self.clients.get_mut(&client).unwrap();

        if state.wanted_chunks.as_ref().is_some_and(|w| w.around == pos) {
            return false;
        }
        state.wanted_chunks = Some(WantedChunks {
            around: pos,
            chunks: closest_chunks(pos, count),
            complete: false,
        });
        true
    }

    /// Loads (generating it if needed) every chunk a player wants, and
    /// unloads every other chunk.
    fn load_wanted_chunks(&mut self) {
        let wanted: HashSet<ChunkPos> = self
            .playing_clients()
            .filter_map(|client| {
                self.client_state(client).wanted_chunks.as_ref()
            })
            .flat_map(|wanted| wanted.chunks.iter().copied())
            .collect();

        let to_unload: Vec<ChunkPos> = self
            .world
            .chunks()
            .map(|(pos, _)| pos)
            .filter(|pos| !wanted.contains(pos))
            .collect();
        for pos in to_unload {
            self.world.unload_chunk(pos);
        }

        for pos in wanted {
            if !self.world.load_chunk(pos) {
                let chunk =
                    self.generator.generate_chunk(pos, &self.registries.blocks);
                self.add_chunk_unchecked(pos, chunk);
            }
        }
    }

    /// Tells `client` to unload the chunks it no longer wants, and sends it
    /// up to `chunks_per_tick` of the ones it is missing, closest first.
    fn send_wanted_chunks(&mut self, client: ClientId) {
        let state = self.client_state(client);
        let Some(wanted) = &state.wanted_chunks else {
            return;
        };
        if wanted.complete {
            return;
        }

        let wanted_set: HashSet<ChunkPos> =
            wanted.chunks.iter().copied().collect();
        let to_unload: Vec<ChunkPos> =
            state.sent_chunks.difference(&wanted_set).copied().collect();
        let missing: Vec<ChunkPos> = wanted
            .chunks
            .iter()
            .copied()
            .filter(|pos| !state.sent_chunks.contains(pos))
            .collect();

        for pos in to_unload {
            self.send(Target::Client(client), ChunkUnloadMsg { pos });
            self.clients.get_mut(&client).unwrap().sent_chunks.remove(&pos);
        }

        let mut sent = 0;
        for &pos in &missing {
            if sent == self.chunks_per_tick as usize {
                break;
            }
            let Some(chunk) = self.world.store().get(pos) else {
                continue;
            };
            self.send(
                Target::Client(client),
                ChunkDataMsg {
                    pos,
                    chunk: chunk.clone(),
                    players_in_chunk: self.players_in_chunk(pos),
                },
            );

            self.send_all_dropped_items_in_chunk_to_client(client, pos);

            self.clients.get_mut(&client).unwrap().sent_chunks.insert(pos);
            sent += 1;
        }

        if sent == missing.len() {
            let state = self.clients.get_mut(&client).unwrap();
            if let Some(wanted) = &mut state.wanted_chunks {
                wanted.complete = true;
            }
        }
    }

    fn send_all_dropped_items_in_chunk_to_client(
        &mut self,
        client: ClientId,
        pos: ChunkPos,
    ) {
        for dropped_item_id in self.world.dropped_items().collect::<Vec<_>>() {
            let Some(dropped_item) =
                self.world.get_dropped_item(dropped_item_id)
            else {
                continue;
            };
            if dropped_item.chunk_pos() != pos {
                continue;
            }
            let drop_pos = dropped_item.pos();
            let drop_item = dropped_item.stack().clone();
            self.send(
                Target::Client(client),
                ItemDroppedMsg {
                    id: dropped_item_id,
                    pos: drop_pos,
                    item: drop_item,
                },
            );
        }
    }
}
