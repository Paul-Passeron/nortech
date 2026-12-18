use std::collections::HashSet;

use nortech_core::{
    BlockPos, ChunkPos,
    player::PlayerId,
    protocol::{ChunkDataMsg, ChunkUnloadMsg},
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
        changed |= self.receive_generated_chunks();
        if changed {
            self.load_wanted_chunks();
        }
        self.request_missing_chunks();

        for player in players {
            self.send_wanted_chunks(self.client_of_player(player));
        }
    }

    /// Recomputes the chunks `player` wants if they moved to another block.
    /// Returns whether they did.
    fn update_wanted_chunks(&mut self, player: PlayerId) -> bool {
        let pos = BlockPos::from(self.player_state(player).pos);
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

    /// Loads every already generated chunk a player wants, and unloads every
    /// other chunk.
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
            self.world.load_chunk(pos);
        }
    }

    fn receive_generated_chunks(&mut self) -> bool {
        let mut received = false;
        while let Some((pos, chunk)) = self.chunk_generator.try_recv() {
            self.add_chunk_unchecked(pos, chunk);
            received = true;
        }
        received
    }

    fn request_missing_chunks(&mut self) {
        if self.chunk_generator.is_full() {
            return;
        }
        let mut missing: Vec<(usize, ChunkPos)> = self
            .playing_clients()
            .filter_map(|client| {
                self.client_state(client).wanted_chunks.as_ref()
            })
            .filter(|wanted| !wanted.complete)
            .flat_map(|wanted| wanted.chunks.iter().copied().enumerate())
            .filter(|&(_, pos)| {
                !self.world.store().contains(pos)
                    && !self.chunk_generator.is_pending(pos)
            })
            .collect();
        missing.sort_by_key(|&(rank, _)| rank);

        for (_, pos) in missing {
            if self.chunk_generator.is_full() {
                break;
            }
            self.chunk_generator.request(pos);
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
            self.forget_dropped_items_in_chunk(client, pos);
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

    /// Shows `client` every dropped item in the chunk it was just sent.
    fn send_all_dropped_items_in_chunk_to_client(
        &mut self,
        client: ClientId,
        pos: ChunkPos,
    ) {
        let Some(player) = self.player_of_client(client) else {
            return;
        };
        let in_chunk: Vec<_> = self
            .world
            .dropped_items()
            .filter(|&id| {
                self.world
                    .get_dropped_item(id)
                    .is_some_and(|item| item.chunk_pos() == pos)
            })
            .collect();
        for id in in_chunk {
            self.show_dropped_item(player, id);
        }
    }
}
