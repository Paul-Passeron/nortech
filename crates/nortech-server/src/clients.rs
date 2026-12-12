use std::collections::HashSet;

use glam::Vec3;
use nortech_core::{
    BlockPos, ChunkPos,
    inventory::Inventory,
    items::ItemStack,
    player::{PlayerId, PlayerPosition, default_player_inventory},
    protocol::{
        ClientMsg, DroppedItemId, PlayerDisconnectedMsg, PlayerInfo, ServerMsg,
        transport::Connection,
    },
};

use crate::{
    Server, Target, breaking::Breaking, inventory::crafting_inventory,
    streaming::WantedChunks,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ClientId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientPhase {
    Connecting,
    Playing(PlayerId),
    Disconnected,
}

#[derive(Debug, Clone)]
pub struct ClientState {
    pub phase: ClientPhase,
    pub sent_chunks: HashSet<ChunkPos>,
    pub wanted_chunks: Option<WantedChunks>,
}

pub struct PlayerState {
    pub name: String,
    pub client: ClientId,

    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,

    pub inventory: Inventory,
    pub crafting_inventory: Inventory,
    pub held: Option<ItemStack>,
    /// Hotbar slot whose item is in the player's hand.
    pub selected_slot: usize,

    /// Dropped items this player's client was told about and still shows.
    /// Every message about one of them goes to the players that saw it.
    pub seen_dropped_items: HashSet<DroppedItemId>,

    pub breaking: Option<Breaking>,
}

impl Server {
    pub fn players(&self) -> impl Iterator<Item = PlayerId> + '_ {
        self.clients
            .keys()
            .copied()
            .filter_map(|client| self.player_of_client(client))
    }

    pub fn playing_clients(&self) -> impl Iterator<Item = ClientId> + '_ {
        self.players().map(|p| self.client_of_player(p))
    }

    pub fn clients(&self) -> impl Iterator<Item = ClientId> + '_ {
        self.clients.iter().filter_map(|(id, state)| {
            if state.phase == ClientPhase::Disconnected {
                None
            } else {
                Some(*id)
            }
        })
    }

    pub fn all_clients_ever(&self) -> impl Iterator<Item = ClientId> + '_ {
        self.clients.keys().copied()
    }

    pub fn clients_with_chunk(&self, chunk_pos: ChunkPos) -> Vec<ClientId> {
        self.players()
            .map(|p| self.client_of_player(p))
            .filter(|client| {
                self.client_state(*client).sent_chunks.contains(&chunk_pos)
            })
            .collect::<Vec<_>>()
    }

    pub fn client_count(&self) -> usize {
        self.clients
            .values()
            .filter(|state| state.phase != ClientPhase::Disconnected)
            .count()
    }

    pub fn client_state(&self, client: ClientId) -> &ClientState {
        &self.clients[&client]
    }

    pub fn client_of_player(&self, player: PlayerId) -> ClientId {
        self.player_state(player).client
    }

    pub fn player_of_client(&self, client: ClientId) -> Option<PlayerId> {
        self.client_state(client).phase.player()
    }

    pub fn add_player(&mut self, client: ClientId, name: String) -> PlayerId {
        let pos = self.spawn_position();
        let state = PlayerState {
            name,
            client,
            pos,
            yaw: 0.0,
            pitch: 0.0,
            inventory: default_player_inventory(&self.registries.items),
            held: None,
            selected_slot: 0,
            seen_dropped_items: HashSet::new(),
            crafting_inventory: crafting_inventory(),
            breaking: None,
        };
        let player_id = PlayerId(self.next_player_id);
        self.next_player_id += 1;
        self.players.insert(player_id, state);
        player_id
    }

    pub fn player_state(&self, player: PlayerId) -> &PlayerState {
        &self.players[&player]
    }

    #[cfg(test)]
    pub(crate) fn player_state_mut(
        &mut self,
        player: PlayerId,
    ) -> &mut PlayerState {
        self.players.get_mut(&player).unwrap()
    }

    pub fn register_boxed_client(
        &mut self,
        connection: Box<dyn Connection<ServerMsg, ClientMsg>>,
    ) -> ClientId {
        let state = ClientState {
            phase: ClientPhase::Connecting,
            sent_chunks: HashSet::new(),
            wanted_chunks: None,
        };
        let client_id = ClientId(self.next_client_id);
        self.next_client_id += 1;
        self.clients.insert(client_id, state);
        self.connections.insert(client_id, connection);
        client_id
    }

    pub fn register_client<C: Connection<ServerMsg, ClientMsg> + 'static>(
        &mut self,
        connection: C,
    ) -> ClientId {
        self.register_boxed_client(Box::new(connection))
    }

    pub fn disconnect_client(&mut self, client: ClientId) {
        self.connections.remove(&client);
        if let Some(player) = self.player_of_client(client) {
            self.close_menus_of(player);
            self.send(
                Target::AllExcept(client),
                PlayerDisconnectedMsg { player },
            );
        }
        if let Some(cs) = self.clients.get_mut(&client) {
            println!("Disconnecting client {client:?}");
            cs.phase = ClientPhase::Disconnected;
            cs.wanted_chunks = None;
            self.wanted_chunks_changed = true;
        }
    }

    pub fn player_info_of(&self, player: PlayerId) -> PlayerInfo {
        let state = self.player_state(player);
        PlayerInfo {
            id: player,
            name: state.name.clone(),
            position: PlayerPosition {
                position: state.pos,
                yaw: state.yaw,
                pitch: state.pitch,
            },
        }
    }

    pub fn player_infos_for(&self, receiver: PlayerId) -> Vec<PlayerInfo> {
        self.player_infos_if(|player| player != receiver)
    }

    pub fn player_infos_if(
        &self,
        predicate: impl Fn(PlayerId) -> bool,
    ) -> Vec<PlayerInfo> {
        self.players()
            .filter(|&player| predicate(player))
            .map(|player| self.player_info_of(player))
            .collect()
    }

    fn player_chunk(&self, player: PlayerId) -> ChunkPos {
        let pos = self.player_state(player).pos;
        let ceiled = pos.ceil().as_ivec3();
        BlockPos::new(ceiled.x, ceiled.y, ceiled.z).chunk()
    }

    pub fn players_in_chunk(&self, chunk: ChunkPos) -> Vec<PlayerInfo> {
        self.player_infos_if(|player| self.player_chunk(player) == chunk)
    }
}

impl ClientPhase {
    pub const fn player(self) -> Option<PlayerId> {
        match self {
            Self::Disconnected | Self::Connecting => None,
            Self::Playing(player_id) => Some(player_id),
        }
    }
}
