use std::collections::HashSet;

use nortech_core::{
    ChunkPos,
    player::PlayerId,
    protocol::{ClientMsg, ServerMsg, transport::Connection},
};

use crate::Server;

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
}

impl Server {
    pub fn clients(&self) -> Vec<ClientId> {
        self.players().into_iter().map(|p| self.client_of_player(p)).collect()
    }

    pub fn clients_with_chunk(&self, chunk_pos: ChunkPos) -> Vec<ClientId> {
        self.players()
            .into_iter()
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

    pub fn register_boxed_client(
        &mut self,
        connection: Box<dyn Connection<ServerMsg, ClientMsg>>,
    ) -> ClientId {
        let state = ClientState {
            phase: ClientPhase::Connecting,
            sent_chunks: HashSet::new(),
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
        if let Some(cs) = self.clients.get_mut(&client) {
            cs.phase = ClientPhase::Disconnected;
        }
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
