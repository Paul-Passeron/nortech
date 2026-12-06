use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

use bevy::{
    ecs::{
        component::Component, entity::Entity, message::Message,
        resource::Resource,
    },
    platform::collections::HashMap,
    transform::components::Transform,
};
use glam::Vec3;
use nortech_core::player::PlayerId;

use crate::player::PlayerIdComponent;

/// Represents another player connected to the server
#[derive(Debug, Component)]
#[require(PlayerIdComponent, Snapshots, Transform)]
pub struct OtherPlayer {
    id: PlayerId,
    name: String,
}

#[derive(Debug, Default, Resource)]
pub struct OtherPlayers(HashMap<PlayerId, Entity>);

#[derive(Debug, Clone)]
pub struct Snapshot {
    pub position: Vec3,
    pub elapsed: Duration,
}

#[derive(Debug, Clone, Component)]
pub struct Snapshots {
    last_positions: VecDeque<Snapshot>,
    last_sync: Instant,
}

#[derive(Debug, Clone, Message)]
pub struct PlayerAppeared {
    pub id: PlayerId,
    pub name: String,
    pub pos: Vec3,
}

#[derive(Debug, Clone, Message)]
pub struct RemotePlayerMoved {
    pub id: PlayerId,
    pub pos: Vec3,
}

#[derive(Debug, Clone, Message)]
pub struct PlayerLeft {
    pub id: PlayerId,
}

// PlayerAppeared, RemotePlayerMoved, PlayerLeft

impl Snapshots {
    const MAX_KEEP: Duration = Duration::from_secs(30);
    const MAX_COUNT: usize = 200;

    pub fn sync(&mut self) {
        let current = Instant::now();
        self.last_positions.retain_mut(|val| {
            val.elapsed += current
                .checked_duration_since(self.last_sync)
                .unwrap_or(Duration::ZERO);
            val.elapsed < Self::MAX_KEEP
        });
        self.last_sync = current;
    }

    pub fn add_new(&mut self, pos: Vec3) {
        if self.last_positions.is_empty() {
            self.last_sync = Instant::now();
        }
        self.last_positions.retain_back(Self::MAX_COUNT - 1);
        self.last_positions.push_back(Snapshot::now(pos));
    }
}

impl Default for Snapshots {
    fn default() -> Self {
        Self { last_positions: VecDeque::new(), last_sync: Instant::now() }
    }
}

impl Snapshot {
    pub fn now(position: Vec3) -> Self {
        Self { position, elapsed: Duration::ZERO }
    }

    pub fn with_elapsed(self, elapsed: Duration) -> Self {
        Self { elapsed, ..self }
    }
}
