use bevy::prelude::*;
use nortech_core::player::{PLAYER_EYE_HEIGHT, PLAYER_HEIGHT, PLAYER_WIDTH};

use crate::other_players::OtherPlayer;

/// Draws other players as a red box the size of their collision box.
pub struct PlayerRenderPlugin;

/// Mesh and material shared by every other player's body.
#[derive(Resource)]
struct PlayerBodyAssets {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
}

impl PlayerRenderPlugin {
    const BODY_CENTER_BELOW_EYE: f32 = PLAYER_EYE_HEIGHT - PLAYER_HEIGHT / 2.0;

    fn create_assets(
        mut commands: Commands,
        mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<StandardMaterial>>,
    ) {
        commands.insert_resource(PlayerBodyAssets {
            mesh: meshes.add(Cuboid::new(
                PLAYER_WIDTH,
                PLAYER_HEIGHT,
                PLAYER_WIDTH,
            )),
            material: materials.add(Color::srgb(0.8, 0.1, 0.1)),
        });
    }

    fn add_body(
        add: On<Add<OtherPlayer>>,
        mut commands: Commands,
        assets: Res<PlayerBodyAssets>,
    ) {
        commands.entity(add.entity).insert(Visibility::default()).with_child((
            Mesh3d(assets.mesh.clone()),
            MeshMaterial3d(assets.material.clone()),
            Transform::from_xyz(0.0, -Self::BODY_CENTER_BELOW_EYE, 0.0),
        ));
    }
}

impl Plugin for PlayerRenderPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, Self::create_assets)
            .add_observer(Self::add_body);
    }
}
