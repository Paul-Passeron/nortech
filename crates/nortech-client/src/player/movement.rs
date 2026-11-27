use std::f32::consts::FRAC_PI_2;

use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*};
use nortech_core::{
    player::{move_and_collide, player_aabb_from_eye_position},
    protocol::{PlayerMoveMsg, transport::Connection},
};

use crate::{net::ClientConnectionRes, player::Player, world::WorldRes};

pub const PLAYER_SPEED: f32 = 6.0;
pub const JUMP_SPEED: f32 = 10.0;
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
    #[default]
    Fly,
    Walk,
}

#[derive(Component, Clone, Copy)]
pub struct Velocity(pub Vec3);

impl Default for Velocity {
    fn default() -> Self {
        Self(Vec3::ZERO)
    }
}

pub const GRAVITY_VEC: Vec3 = vec3(0.0, -14.0, 0.0);

#[derive(Component, Clone, Copy)]
pub struct Grounded(pub bool);

impl Default for Grounded {
    fn default() -> Self {
        Self(false)
    }
}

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
    pub fn toggle(&self) -> Self {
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

pub fn wasd(
    dt: f32,
    keys: &Res<ButtonInput<KeyCode>>,
    facing_rotation: Quat,
) -> Vec3 {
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
    actual_dir * dt * PLAYER_SPEED
}

pub fn fly(dt: f32, keys: &ButtonInput<KeyCode>) -> Vec3 {
    let mut dir = Vec3::ZERO;
    if keys.pressed(KeyCode::Space) {
        dir += Vec3::Y;
    }
    if keys.pressed(KeyCode::ShiftLeft) {
        dir -= Vec3::Y;
    }
    dir * dt * PLAYER_FLY_SPEED
}

pub fn jump(keys: &ButtonInput<KeyCode>) -> Vec3 {
    if keys.just_pressed(KeyCode::Space) {
        Vec3::Y * JUMP_SPEED
    } else {
        Vec3::ZERO
    }
}

pub fn change_movement_mode(
    mut player: Single<(&mut MovementMode, &mut Velocity), With<Player>>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    if keys.just_pressed(KeyCode::KeyF) {
        player.1.0 = Vec3::ZERO;
        *player.0.as_mut() = player.0.toggle();
    }
}

pub fn update_position(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut player: Single<
        (&mut Transform, &MovementMode, &mut Velocity, &mut Grounded),
        With<Player>,
    >,
    mut conn: ResMut<ClientConnectionRes>,
    world: Res<WorldRes>,
) {
    let dt = time.delta_secs();
    let mvt = wasd(dt, &keys, player.0.rotation)
        + match player.1 {
            MovementMode::Fly => fly(dt, &keys),
            MovementMode::Walk => {
                let jumped = if player.3.0 { jump(&keys) } else { Vec3::ZERO };
                player.2.0 += GRAVITY_VEC * dt + jumped;
                player.2.0 * dt
            }
        };
    let (yaw, pitch, _) = player.0.rotation.to_euler(EulerRot::YXZ);
    let player_aabb = player_aabb_from_eye_position(player.0.translation);
    let (next_aabb, hit) = move_and_collide(&world.world, player_aabb, mvt);
    player.2.0.x = if hit.x { 0.0 } else { player.2.0.x };
    player.2.0.y = if hit.y { 0.0 } else { player.2.0.y };
    player.2.0.z = if hit.z { 0.0 } else { player.2.0.z };

    let actual_mvt = next_aabb.center() - player_aabb.center();

    if hit.y {
        player.3.0 = mvt.y < 0.0;
    } else {
        player.3.0 = false;
    }

    player.0.translation += actual_mvt;
    conn.0
        .get()
        .send(PlayerMoveMsg { pos: player.0.translation, yaw, pitch }.into())
        .unwrap();
}
