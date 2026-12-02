use std::f32::consts::FRAC_PI_2;

use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*};
use nortech_core::{
    player::{
        BodyState, PlayerInput, WorldInputs, player_aabb_from_eye_position,
    },
    protocol::PlayerMoveMsg,
};

use crate::{
    logging::Logger, menus::Menu, net::ClientConnectionRes, player::Player,
    registry::BlockRegistryRes, world::WorldRes,
};

pub const PLAYER_SPEED: f32 = 6.0;
pub const PLAYER_FLY_SPEED: f32 = 6.0;
pub const PITCH_LIMIT: f32 = FRAC_PI_2 - 0.01;

#[derive(Component)]
#[require(Camera3d, Projection = fly_projection())]
pub struct FlyCamera;

#[derive(Debug, Component, Deref, DerefMut)]
pub struct CameraSensitivity(Vec2);

#[derive(Component, Default, PartialEq, Eq, Clone, Copy)]
#[allow(unused)]
pub enum MovementMode {
    Fly,
    #[default]
    Walk,
}

#[derive(Debug, Default, Deref, DerefMut, Clone, Component)]
pub struct BodyStateComponent(pub BodyState);

impl CameraSensitivity {
    #[allow(unused, reason = "Used by the default implementation")]
    const DEFAULT_X_SENSITIVITY: f32 = 0.003;

    #[allow(unused, reason = "Used by the default implementation")]
    const DEFAULT_Y_SENSITIVITY: f32 = 0.003;
}

impl Default for CameraSensitivity {
    fn default() -> Self {
        Self(Vec2::new(
            Self::DEFAULT_X_SENSITIVITY,
            Self::DEFAULT_Y_SENSITIVITY,
        ))
    }
}

impl MovementMode {
    pub const fn toggle(self) -> Self {
        match self {
            Self::Fly => Self::Walk,
            Self::Walk => Self::Fly,
        }
    }
}

pub fn fly_projection() -> Projection {
    Projection::from(PerspectiveProjection {
        fov: 70.0_f32.to_radians(),
        ..default()
    })
}

pub fn update_look(
    accumulated_mouse_motion: Res<AccumulatedMouseMotion>,
    player: Single<(&mut Transform, &CameraSensitivity), With<Player>>,
) {
    let (mut transform, camera_sensitivity) = player.into_inner();

    let delta = accumulated_mouse_motion.delta;

    if delta != Vec2::ZERO {
        let delta_yaw = -delta.x * camera_sensitivity.x;
        let delta_pitch = -delta.y * camera_sensitivity.y;

        let (yaw, pitch, roll) = transform.rotation.to_euler(EulerRot::YXZ);
        let yaw = yaw + delta_yaw;

        let pitch = (pitch + delta_pitch).clamp(-PITCH_LIMIT, PITCH_LIMIT);

        transform.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);
    }
}

pub fn wasd(keys: &Res<ButtonInput<KeyCode>>, facing_rotation: Quat) -> Vec3 {
    let mut dir = Vec3::ZERO;
    if keys.pressed(KeyCode::KeyW) {
        dir -= Vec3::Z;
    }
    if keys.pressed(KeyCode::KeyA) {
        dir -= Vec3::X;
    }
    if keys.pressed(KeyCode::KeyS) {
        dir += Vec3::Z;
    }
    if keys.pressed(KeyCode::KeyD) {
        dir += Vec3::X;
    }
    if dir == Vec3::ZERO {
        return Vec3::ZERO;
    }
    let t = Transform::from_rotation(facing_rotation);
    let actual_dir = t.transform_point(dir).with_y(0.0).normalize();
    actual_dir * PLAYER_SPEED
}

pub fn fly(keys: &ButtonInput<KeyCode>) -> Vec3 {
    let mut dir = Vec3::ZERO;
    if keys.pressed(KeyCode::Space) {
        dir += Vec3::Y;
    }
    if keys.pressed(KeyCode::ShiftLeft) {
        dir -= Vec3::Y;
    }
    dir * PLAYER_FLY_SPEED
}

pub fn jump(keys: &ButtonInput<KeyCode>) -> bool {
    keys.just_pressed(KeyCode::Space)
}

pub fn change_movement_mode(
    mut player: Single<
        (&mut MovementMode, &mut BodyStateComponent),
        With<Player>,
    >,
    keys: Res<ButtonInput<KeyCode>>,
) {
    if keys.just_pressed(KeyCode::KeyF) {
        *player.1 = BodyStateComponent::default();
        *player.0.as_mut() = player.0.toggle();
    }
}

pub fn update_position(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut player: Single<
        (&mut Transform, &MovementMode, &mut BodyStateComponent),
        With<Player>,
    >,
    world: Res<WorldRes>,
    registry: Res<BlockRegistryRes>,
    in_menu: Res<State<Menu>>,
) {
    let dt = time.delta_secs();
    let (mode_mvt, gravity) = match player.1 {
        MovementMode::Fly => {
            (if in_menu.is_some() { Vec3::ZERO } else { fly(&keys) }, false)
        }
        MovementMode::Walk => (Vec3::ZERO, true),
    };
    let mvt = if in_menu.is_some() {
        Vec3::ZERO
    } else {
        wasd(&keys, player.0.rotation)
    } + mode_mvt;
    let player_aabb = player_aabb_from_eye_position(player.0.translation);
    let jump = jump(&keys);
    let actual_mvt = player.2.step(
        player_aabb,
        WorldInputs::new(&world.world, registry.as_ref(), dt, gravity),
        PlayerInput::new(mvt, jump),
    );
    player.0.translation += actual_mvt;
}

/// Tells the server where the player is, but only when the position or the
/// look direction changed since the last message.
pub fn send_player_move(
    player: Single<&Transform, With<Player>>,
    mut conn: ResMut<ClientConnectionRes>,
    logger: Res<Logger>,
    mut last_sent: Local<Option<PlayerMoveMsg>>,
) {
    let (yaw, pitch, _) = player.rotation.to_euler(EulerRot::YXZ);
    let msg = PlayerMoveMsg { pos: player.translation, yaw, pitch };
    if *last_sent != Some(msg) {
        *last_sent = Some(msg);
        let _ = conn.send(msg, logger);
    }
}
