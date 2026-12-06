use bevy::prelude::*;
use nortech_core::player::{PLAYER_EYE_HEIGHT, PLAYER_HEIGHT, PLAYER_WIDTH};

use crate::{
    other_players::OtherPlayer, player::movement::FlyCamera, sets::ClientSet,
};

/// Draws other players as a red box the size of their collision box.
pub struct PlayerRenderPlugin;

/// Mesh and material shared by every other player's body.
#[derive(Resource)]
struct PlayerBodyAssets {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
}

/// UI text showing the name of the `OtherPlayer` entity `0`, kept above its
/// head on screen.
#[derive(Component)]
struct NameTag(Entity);

impl PlayerRenderPlugin {
    const BODY_CENTER_BELOW_EYE: f32 = PLAYER_EYE_HEIGHT - PLAYER_HEIGHT / 2.0;
    const NAME_TAG_ABOVE_EYE: f32 = PLAYER_HEIGHT - PLAYER_EYE_HEIGHT + 0.3;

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
        players: Query<&OtherPlayer>,
    ) {
        commands.entity(add.entity).insert(Visibility::default()).with_child((
            Mesh3d(assets.mesh.clone()),
            MeshMaterial3d(assets.material.clone()),
            Transform::from_xyz(0.0, -Self::BODY_CENTER_BELOW_EYE, 0.0),
        ));

        let Ok(player) = players.get(add.entity) else {
            return;
        };
        commands.spawn((
            NameTag(add.entity),
            Text::new(player.name()),
            TextColor(Color::WHITE),
            TextShadow::default(),
            Node { position_type: PositionType::Absolute, ..default() },
            // Shown once placed, so it doesn't flash in a corner.
            Visibility::Hidden,
        ));
    }

    /// Moves each name tag above its player's head, hides it when the player
    /// is behind the camera and despawns it once the player is gone.
    ///
    /// Reads `Transform`s rather than `GlobalTransform`s (players and the
    /// camera have no parent) so the tag doesn't lag a frame behind.
    fn place_name_tags(
        mut commands: Commands,
        camera: Single<(&Camera, &Transform), With<FlyCamera>>,
        players: Query<&Transform, With<OtherPlayer>>,
        mut tags: Query<(
            Entity,
            &NameTag,
            &mut Node,
            &mut Visibility,
            &ComputedNode,
        )>,
    ) {
        let (camera, camera_transform) = *camera;
        let camera_transform = GlobalTransform::from(*camera_transform);
        for (tag_entity, tag, mut node, mut visibility, computed) in &mut tags {
            let Ok(player) = players.get(tag.0) else {
                commands.entity(tag_entity).despawn();
                continue;
            };
            let head = player.translation + Vec3::Y * Self::NAME_TAG_ABOVE_EYE;
            let Ok(screen) = camera.world_to_viewport(&camera_transform, head)
            else {
                visibility.set_if_neq(Visibility::Hidden);
                continue;
            };
            let size = computed.size() * computed.inverse_scale_factor();
            node.left = Val::Px(screen.x - size.x / 2.0);
            node.top = Val::Px(screen.y - size.y);
            visibility.set_if_neq(Visibility::Inherited);
        }
    }
}

impl Plugin for PlayerRenderPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, Self::create_assets)
            .add_systems(Update, Self::place_name_tags.in_set(ClientSet::Ui))
            .add_observer(Self::add_body);
    }
}
