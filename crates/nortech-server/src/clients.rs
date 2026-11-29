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
