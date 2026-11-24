use std::collections::{BTreeMap, HashMap, HashSet};

use glam::Vec3;
use nortech_core::{Chunk, ChunkPos, World, player::PlayerId, protocol::ServerMsg};

use crate::world_gen::{WorldGen, noise_gen::NoiseGen};

pub mod world_gen;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ClientId(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientPhase {
    Connecting,
    Playing(PlayerId),
}

#[derive(Debug, Clone)]
pub struct ClientState {
    phase: ClientPhase,
    sent_chunks: HashSet<ChunkPos>,
}

pub struct PlayerState {
    pub name: String,
    pub client: ClientId,
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
}

pub enum Target {
    Client(ClientId),
    All,
    HasChunk(ChunkPos),
}

pub struct Server {
    world: World,
    generator: Box<dyn WorldGen>,
    clients: BTreeMap<ClientId, ClientState>,
    players: BTreeMap<PlayerId, PlayerState>,
    outbox: Vec<(Target, ServerMsg)>,
}

impl Server {
    pub fn new<T: WorldGen + 'static>(generator: T) -> Self {
        Self {
            world: World::empty(),
            generator: Box::new(generator),
            clients: BTreeMap::new(),
            players: BTreeMap::new(),
            outbox: Vec::new(),
        }
    }

    pub fn player_state(&self, player: PlayerId) -> &PlayerState {
        &self.players[&player]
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
}

impl ClientPhase {
    pub fn player(self) -> Option<PlayerId> {
        match self {
            ClientPhase::Connecting => None,
            ClientPhase::Playing(player_id) => Some(player_id),
        }
    }
}

impl Default for Server {
    fn default() -> Self {
        Self::new(NoiseGen::new(0xdeadbeef))
    }
}
