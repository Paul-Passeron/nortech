use std::f32::consts::FRAC_PI_2;

use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*};
use nortech_core::{
    player::{
        BodyState, PlayerInput, WorldInputs, player_aabb_from_eye_position,
    },
    protocol::PlayerMoveMsg,
};

use crate::{
    logging::Logger,
    menus::Menu,
    net::ClientConnectionRes,
    player::{Player, gamepad},
    registry::BlockRegistryRes,
    render::crosshair::CrosshairMarker,
    world::{WorldRes, prediction::movement::PendingMovements},
};

pub const PLAYER_SPEED: f32 = 6.0;
pub const PLAYER_FLY_UP_SPEED: f32 = 10.0;
pub const PLAYER_FLY_SPEED: f32 = 100.0;
pub const PITCH_LIMIT: f32 = FRAC_PI_2 - 0.01;

#[derive(Component)]
#[require(Camera3d, CrosshairMarker, Projection = fly_projection())]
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

/// Eye position of the player as simulated in `FixedUpdate`. The `Transform`
/// translation is only an interpolation of this for rendering.
#[derive(Debug, Default, Deref, DerefMut, Clone, Copy, Component)]
pub struct PhysicalTranslation(pub Vec3);

/// `PhysicalTranslation` at the previous tick, used for interpolation.
#[derive(Debug, Default, Deref, DerefMut, Clone, Copy, Component)]
pub struct PreviousPhysicalTranslation(pub Vec3);

/// Edge-triggered inputs collected every frame and consumed by the next
/// tick. `ButtonInput::just_pressed` is cleared every frame, so a tick would
/// otherwise miss presses happening on frames without a tick, or see the same
/// press twice on frames with several ticks.
#[derive(Debug, Default, Resource)]
pub struct BufferedInput {
    pub jump: bool,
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

/// Turns the player, keeping the pitch within `PITCH_LIMIT`.
pub fn rotate_look(
    transform: &mut Transform,
    delta_yaw: f32,
    delta_pitch: f32,
) {
    let (yaw, pitch, roll) = transform.rotation.to_euler(EulerRot::YXZ);
    let yaw = yaw + delta_yaw;

    let pitch = (pitch + delta_pitch).clamp(-PITCH_LIMIT, PITCH_LIMIT);

    transform.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);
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
        rotate_look(&mut transform, delta_yaw, delta_pitch);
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
    actual_dir
}

pub fn fly(keys: &ButtonInput<KeyCode>) -> Vec3 {
    let mut dir = Vec3::ZERO;
    if keys.pressed(KeyCode::Space) {
        dir += Vec3::Y;
    }
    if keys.pressed(KeyCode::ShiftLeft) {
        dir -= Vec3::Y;
    }
    dir
}

/// Runs every frame, before the fixed main loop.
pub fn buffer_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut buffered: ResMut<BufferedInput>,
) {
    buffered.jump |= keys.just_pressed(KeyCode::Space);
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

/// Runs in `FixedUpdate`, once per tick.
#[allow(clippy::too_many_arguments)]
pub fn update_position(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut buffered: ResMut<BufferedInput>,
    mut player: Single<
        (
            &Transform,
            &mut PhysicalTranslation,
            &mut PreviousPhysicalTranslation,
            &MovementMode,
            &mut BodyStateComponent,
        ),
        With<Player>,
    >,
    world: Res<WorldRes>,
    registry: Res<BlockRegistryRes>,
    in_menu: Res<State<Menu>>,
) {
    let (transform, physical, previous, mode, body) = &mut *player;
    let in_menu = in_menu.is_some();
    let jump = std::mem::take(&mut buffered.jump) && !in_menu;

    let dt = time.delta_secs();
    let gravity = match mode {
        MovementMode::Fly => false,
        MovementMode::Walk => true,
    };
    let mvt = if in_menu {
        Vec3::ZERO
    } else {
        // Clamped so that using both devices at once isn't faster.
        let horizontal = (wasd(&keys, transform.rotation)
            + gamepad::walk(&gamepads, transform.rotation))
        .clamp_length_max(1.0)
            * match mode {
                MovementMode::Fly => PLAYER_FLY_SPEED,
                MovementMode::Walk => PLAYER_SPEED,
            };
        let vertical = match mode {
            MovementMode::Fly => {
                (fly(&keys) + gamepad::fly(&gamepads)).clamp_length_max(1.0)
                    * PLAYER_FLY_UP_SPEED
            }
            MovementMode::Walk => Vec3::ZERO,
        };
        horizontal + vertical
    };
    let player_aabb = player_aabb_from_eye_position(physical.0);
    let actual_mvt = body.step(
        player_aabb,
        WorldInputs::new(&world.world, registry.as_ref(), dt, gravity),
        PlayerInput::new(mvt, jump),
    );
    previous.0 = physical.0;
    physical.0 += actual_mvt;
}

/// Runs every frame, after the fixed main loop: places the camera between the
/// last two ticks so movement looks smooth at any frame rate.
pub fn interpolate_translation(
    fixed_time: Res<Time<Fixed>>,
    mut player: Single<
        (&mut Transform, &PhysicalTranslation, &PreviousPhysicalTranslation),
        With<Player>,
    >,
) {
    let (transform, current, previous) = &mut *player;
    let alpha = fixed_time.overstep_fraction();
    transform.translation = previous.0.lerp(current.0, alpha);
}

/// Tells the server where the player is, but only when the position or the
/// look direction changed since the last message.
pub fn send_player_move(
    player: Single<(&Transform, &PhysicalTranslation), With<Player>>,
    mut conn: ResMut<ClientConnectionRes>,
    logger: Res<Logger>,
    mut last_sent: Local<Option<PlayerMoveMsg>>,
    mut movements: ResMut<PendingMovements>,
) {
    let (transform, physical) = *player;
    let (yaw, pitch, _) = transform.rotation.to_euler(EulerRot::YXZ);
    let pos = physical.0;

    // Compare without the id: it is fresh for every message, so it would make
    // every message look different.
    #[allow(clippy::float_cmp)]
    if let Some(last) = last_sent.as_ref()
        && last.pos == pos
        && last.yaw == yaw
        && last.pitch == pitch
    {
        return;
    }

    let delta = last_sent.as_ref().map_or(Vec3::ZERO, |last| pos - last.pos);

    let id = movements.predict(delta, yaw, pitch);
    let msg = PlayerMoveMsg { id, pos, yaw, pitch };
    *last_sent = Some(msg);
    let _ = conn.send(msg, &logger);
}
