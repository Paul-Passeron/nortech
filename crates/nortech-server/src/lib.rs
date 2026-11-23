use std::collections::HashMap;

use glam::Vec3;

pub mod messages;
pub mod world_gen;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlayerId(u32);

pub struct PlayerState {
    name: String,

    pos: Vec3,
    yaw: f32,
    pitch: f32,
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
}
