use bevy::prelude::*;
use nortech_core::player::PLAYER_EYE_HEIGHT;

use crate::{
    Welcomed,
    player::movement::{update_look, update_position},
    sets::ClientSet,
};
use movement::{CameraSensitivity, FlyCamera};

pub mod movement;

pub struct PlayerPlugin;

#[derive(Debug, Component)]
#[require(CameraSensitivity, Transform)]
pub struct Player;

impl PlayerPlugin {
    const PLAYER_SPAWN_EYE_POSITION: Vec3 =
        Vec3::new(7.0, 7.0 + PLAYER_EYE_HEIGHT, 7.0);
    const PLAYER_SPAWN_EYE_DIRECTION: Vec3 = Vec3::new(1.0, 0.0, 0.0);

    fn spawn_player(mut commands: Commands) {
        commands.spawn((
            Player,
            Visibility::default(),
            Transform::from_translation(Self::PLAYER_SPAWN_EYE_POSITION)
                .looking_at(
                    Self::PLAYER_SPAWN_EYE_POSITION
                        + Self::PLAYER_SPAWN_EYE_DIRECTION,
                    Vec3::Y,
                ),
            children![FlyCamera],
        ));
    }

    fn get_welcomed(
        welcome: On<Welcomed>,
        mut player: Single<&mut Transform, With<Player>>,
    ) {
        player.translation = welcome.spawn;
    }
}

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, Self::spawn_player)
            .add_systems(
                Update,
                (update_look, update_position).in_set(ClientSet::Input),
            )
            .add_observer(Self::get_welcomed);
    }
}
