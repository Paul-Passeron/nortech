use std::collections::{HashMap, HashSet};

use glam::Vec3;
use nortech_core::{ChunkPos, player::PlayerId};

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
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
}

pub struct Server {
    next_player: u32,
    players: HashMap<PlayerId, PlayerState>,
}

impl Server {
    pub fn new() -> Self {
        Self {
            next_player: 0,
            players: HashMap::new(),
        }
    }

    pub fn add_player(&mut self, state: PlayerState) -> PlayerId {
        let player = PlayerId(self.next_player);
        self.next_player += 1;
        self.players.insert(player, state);
        player
    }

    pub fn player_state(&self, player: PlayerId) -> &PlayerState {
        &self.players[&player]
    }
}

impl Default for Server {
    fn default() -> Self {
        Self::new()
    }
}
