use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

use bevy::{platform::collections::HashMap, prelude::*};
use nortech_core::{player::PlayerId, protocol::PlayerInfo};

use crate::{
    net::NetPlugin,
    player::{Player, PlayerIdComponent},
    sets::ClientSet,
};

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

impl From<PlayerInfo> for PlayerAppeared {
    fn from(info: PlayerInfo) -> Self {
        Self { id: info.id, name: info.name, pos: info.position.position }
    }
}

pub struct OtherPlayersPlugin;

impl Plugin for OtherPlayersPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<OtherPlayers>()
            .add_message::<PlayerAppeared>()
            .add_message::<RemotePlayerMoved>()
            .add_message::<PlayerLeft>()
            .add_systems(
                Update,
                (
                    spawn_other_players,
                    move_other_players,
                    despawn_other_players,
                )
                    .chain()
                    .in_set(ClientSet::Receive)
                    .after(NetPlugin::drain_server_messages),
            );
    }
}

/// Spawns an entity for each player we didn't know about yet. A player we
/// already know (listed again with a chunk, ...) just gets a new position.
fn spawn_other_players(
    mut commands: Commands,
    mut appeared: MessageReader<PlayerAppeared>,
    mut known: ResMut<OtherPlayers>,
    mut players: Query<(&mut Snapshots, &mut Transform), With<OtherPlayer>>,
    local: Single<&PlayerIdComponent, With<Player>>,
) {
    for msg in appeared.read() {
        if local.0 == Some(msg.id) {
            continue;
        }
        if let Some(&entity) = known.0.get(&msg.id) {
            if let Ok((mut snapshots, mut transform)) = players.get_mut(entity)
            {
                snapshots.add_new(msg.pos);
                transform.translation = msg.pos;
            }
            continue;
        }
        let mut snapshots = Snapshots::default();
        snapshots.add_new(msg.pos);
        let entity = commands
            .spawn((
                OtherPlayer { id: msg.id, name: msg.name.clone() },
                snapshots,
                Transform::from_translation(msg.pos),
            ))
            .id();
        known.0.insert(msg.id, entity);
    }
}

fn move_other_players(
    mut moved: MessageReader<RemotePlayerMoved>,
    known: Res<OtherPlayers>,
    mut players: Query<(&mut Snapshots, &mut Transform), With<OtherPlayer>>,
) {
    for msg in moved.read() {
        // Moves of a player we haven't been told about are dropped.
        let Some(&entity) = known.0.get(&msg.id) else {
            continue;
        };
        let Ok((mut snapshots, mut transform)) = players.get_mut(entity) else {
            continue;
        };
        snapshots.add_new(msg.pos);
        // No interpolation yet: jump to the latest position.
        transform.translation = msg.pos;
    }
}

fn despawn_other_players(
    mut commands: Commands,
    mut left: MessageReader<PlayerLeft>,
    mut known: ResMut<OtherPlayers>,
) {
    for msg in left.read() {
        if let Some(entity) = known.0.remove(&msg.id) {
            commands.entity(entity).despawn();
        }
    }
}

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
