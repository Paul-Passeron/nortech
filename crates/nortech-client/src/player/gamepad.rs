use bevy::{
    input::{ButtonState, mouse::MouseButtonInput},
    prelude::*,
    window::{PrimaryWindow, WindowEvent},
};

use crate::{
    menus::{InMenu, Menu},
    player::{
        Player,
        movement::{
            BodyStateComponent, BufferedInput, MovementMode, PLAYER_FLY_SPEED,
            PLAYER_SPEED, rotate_look,
        },
    },
    sets::ClientSet,
};

/// Gamepad controls. They add up with the keyboard and mouse, and every
/// connected gamepad controls the player. The plugin only holds the systems
/// specific to gamepads: other systems call the functions of this module next
/// to their keyboard and mouse checks.
pub struct GamepadPlugin;

const JUMP_BUTTON: GamepadButton = GamepadButton::South;
const FLY_UP_BUTTON: GamepadButton = GamepadButton::South;
const FLY_DOWN_BUTTON: GamepadButton = GamepadButton::East;
const TOGGLE_MODE_BUTTON: GamepadButton = GamepadButton::DPadUp;
const BREAK_BUTTON: GamepadButton = GamepadButton::RightTrigger2;
const PLACE_BUTTON: GamepadButton = GamepadButton::LeftTrigger2;
const FORCE_PLACE_BUTTON: GamepadButton = GamepadButton::East;
// Bevy calls the bumpers `Trigger` and the actual triggers `Trigger2`.
const PREVIOUS_SLOT_BUTTON: GamepadButton = GamepadButton::LeftTrigger;
const NEXT_SLOT_BUTTON: GamepadButton = GamepadButton::RightTrigger;
const TOGGLE_INVENTORY_BUTTON: GamepadButton = GamepadButton::North;
const CLOSE_MENU_BUTTON: GamepadButton = GamepadButton::East;

/// Gamepad buttons acting as mouse buttons in menus.
const CLICK_BUTTONS: [(GamepadButton, MouseButton); 2] = [
    (GamepadButton::South, MouseButton::Left),
    (GamepadButton::West, MouseButton::Right),
];

/// Stick tilt under which the stick is considered at rest, so that worn sticks
/// don't make the player drift.
const STICK_DEADZONE: f32 = 0.15;

/// Yaw and pitch speeds with the stick fully tilted, in radians per second.
const LOOK_SPEED: Vec2 = Vec2::new(3.5, 2.5);

/// Cursor speed in menus with the stick fully tilted, in logical pixels per
/// second.
const CURSOR_SPEED: f32 = 900.0;

/// Applies a radial deadzone, rescaled so that the output starts from 0 at the
/// edge of the deadzone and never gets longer than 1.
fn apply_deadzone(stick: Vec2) -> Vec2 {
    let tilt = (stick.length() - STICK_DEADZONE) / (1.0 - STICK_DEADZONE);
    stick.normalize_or_zero() * tilt.clamp(0.0, 1.0)
}

fn stick_to_walk(stick: Vec2, facing_rotation: Quat) -> Vec3 {
    let (yaw, _, _) = facing_rotation.to_euler(EulerRot::YXZ);
    let stick = apply_deadzone(stick);
    Quat::from_rotation_y(yaw)
        * Vec3::new(stick.x, 0.0, -stick.y)
        * PLAYER_SPEED
}

/// Horizontal movement from the left stick, proportional to its tilt.
pub fn walk(gamepads: &Query<&Gamepad>, facing_rotation: Quat) -> Vec3 {
    gamepads
        .iter()
        .map(|gamepad| stick_to_walk(gamepad.left_stick(), facing_rotation))
        .sum()
}

/// Vertical movement when flying.
pub fn fly(gamepads: &Query<&Gamepad>) -> Vec3 {
    let mut dir = Vec3::ZERO;
    if gamepads.iter().any(|gamepad| gamepad.pressed(FLY_UP_BUTTON)) {
        dir += Vec3::Y;
    }
    if gamepads.iter().any(|gamepad| gamepad.pressed(FLY_DOWN_BUTTON)) {
        dir -= Vec3::Y;
    }
    dir * PLAYER_FLY_SPEED
}

/// Whether the break button is held.
pub fn breaking(gamepads: &Query<&Gamepad>) -> bool {
    gamepads.iter().any(|gamepad| gamepad.pressed(BREAK_BUTTON))
}

/// Whether the place / use button was pressed this frame.
pub fn just_placed(gamepads: &Query<&Gamepad>) -> bool {
    gamepads.iter().any(|gamepad| gamepad.just_pressed(PLACE_BUTTON))
}

/// Whether to place against block entities instead of opening them.
pub fn force_place(gamepads: &Query<&Gamepad>) -> bool {
    gamepads.iter().any(|gamepad| gamepad.pressed(FORCE_PLACE_BUTTON))
}

/// Whether to select the hotbar slot on the left.
pub fn previous_slot(gamepads: &Query<&Gamepad>) -> bool {
    gamepads.iter().any(|gamepad| gamepad.just_pressed(PREVIOUS_SLOT_BUTTON))
}

/// Whether to select the hotbar slot on the right.
pub fn next_slot(gamepads: &Query<&Gamepad>) -> bool {
    gamepads.iter().any(|gamepad| gamepad.just_pressed(NEXT_SLOT_BUTTON))
}

/// Whether to open or close the inventory.
pub fn toggle_inventory(gamepads: &Query<&Gamepad>) -> bool {
    gamepads.iter().any(|gamepad| gamepad.just_pressed(TOGGLE_INVENTORY_BUTTON))
}

/// Whether to close the current menu.
pub fn close_menu(gamepads: &Query<&Gamepad>) -> bool {
    gamepads.iter().any(|gamepad| gamepad.just_pressed(CLOSE_MENU_BUTTON))
}

fn update_look(
    time: Res<Time>,
    gamepads: Query<&Gamepad>,
    mut player: Single<&mut Transform, With<Player>>,
) {
    let stick: Vec2 = gamepads
        .iter()
        .map(|gamepad| apply_deadzone(gamepad.right_stick()))
        .sum();

    if stick != Vec2::ZERO {
        let delta = stick * LOOK_SPEED * time.delta_secs();
        rotate_look(&mut player, -delta.x, delta.y);
    }
}

/// Where the cursor goes when moved by `stick`, staying inside a window of
/// size `window_size`.
fn moved_cursor(
    cursor: Vec2,
    stick: Vec2,
    delta_secs: f32,
    window_size: Vec2,
) -> Vec2 {
    // Up is positive on sticks but negative on screen.
    let delta = Vec2::new(stick.x, -stick.y) * CURSOR_SPEED * delta_secs;
    let max = (window_size - Vec2::ONE).max(Vec2::ZERO);
    (cursor + delta).clamp(Vec2::ZERO, max)
}

/// Moves the mouse cursor with the left stick in menus.
// TODO: Move from slot to slot instead.
fn move_cursor(
    time: Res<Time>,
    gamepads: Query<&Gamepad>,
    window: Single<(Entity, &mut Window), With<PrimaryWindow>>,
    mut window_events: MessageWriter<WindowEvent>,
) {
    let (entity, mut window) = window.into_inner();
    let stick: Vec2 = gamepads
        .iter()
        .map(|gamepad| apply_deadzone(gamepad.left_stick()))
        .sum();
    // This moves the system's cursor, so leave it alone when the player is in
    // another window.
    if stick == Vec2::ZERO || !window.focused {
        return;
    }

    let size = window.size();
    let cursor = window.cursor_position().unwrap_or(size / 2.0);
    let position = moved_cursor(cursor, stick, time.delta_secs(), size);
    window.set_cursor_position(Some(position));

    // Not every OS reports cursor moves made by the program (macOS doesn't),
    // and UI picking relies on these events to know what is hovered.
    window_events.write(WindowEvent::CursorMoved(CursorMoved {
        window: entity,
        position,
        delta: Some(position - cursor),
    }));
}

/// Clicks in menus. Only UI picking reads `WindowEvent`s, so this never counts
/// as a mouse click for gameplay.
fn click(
    gamepads: Query<&Gamepad>,
    window: Single<(Entity, &Window), With<PrimaryWindow>>,
    menu: Res<State<Menu>>,
    mut window_events: MessageWriter<WindowEvent>,
) {
    let (window_entity, window) = *window;
    let can_press = menu.is_some() && window.focused;

    for (gamepad_button, button) in CLICK_BUTTONS {
        if can_press && gamepads.iter().any(|g| g.just_pressed(gamepad_button))
        {
            window_events.write(WindowEvent::MouseButtonInput(
                MouseButtonInput {
                    button,
                    state: ButtonState::Pressed,
                    window: window_entity,
                },
            ));
        }
        // Sent even without a menu: it may have closed while the button was
        // held, and picking would believe that it still is.
        if gamepads.iter().any(|g| g.just_released(gamepad_button)) {
            window_events.write(WindowEvent::MouseButtonInput(
                MouseButtonInput {
                    button,
                    state: ButtonState::Released,
                    window: window_entity,
                },
            ));
        }
    }
}

/// Runs every frame, before the fixed main loop.
fn buffer_input(
    gamepads: Query<&Gamepad>,
    mut buffered: ResMut<BufferedInput>,
) {
    buffered.jump |=
        gamepads.iter().any(|gamepad| gamepad.just_pressed(JUMP_BUTTON));
}

fn change_movement_mode(
    gamepads: Query<&Gamepad>,
    player: Single<(&mut MovementMode, &mut BodyStateComponent), With<Player>>,
) {
    if gamepads.iter().any(|gamepad| gamepad.just_pressed(TOGGLE_MODE_BUTTON)) {
        let (mut mode, mut body) = player.into_inner();
        *body = BodyStateComponent::default();
        *mode = mode.toggle();
    }
}

impl Plugin for GamepadPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (update_look, change_movement_mode)
                .in_set(ClientSet::GameplayInput),
        )
        .add_systems(
            Update,
            (move_cursor.run_if(in_state(InMenu)), click)
                .chain()
                .in_set(ClientSet::Input),
        )
        .add_systems(
            RunFixedMainLoop,
            buffer_input.in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop),
        );
    }
}

#[cfg(test)]
mod test {
    use std::f32::consts::FRAC_PI_2;

    use super::*;

    #[test]
    fn deadzone_ignores_drift_and_caps_tilt() {
        assert_eq!(apply_deadzone(Vec2::ZERO), Vec2::ZERO);
        assert_eq!(apply_deadzone(Vec2::new(0.1, -0.1)), Vec2::ZERO);
        assert!((apply_deadzone(Vec2::ONE).length() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn stick_up_walks_forward_whatever_the_pitch() {
        let facing = Quat::from_euler(EulerRot::YXZ, FRAC_PI_2, -1.0, 0.0);
        let mvt = stick_to_walk(Vec2::Y, facing);
        assert!(mvt.abs_diff_eq(Vec3::NEG_X * PLAYER_SPEED, 1e-4));
    }

    #[test]
    fn stick_up_moves_cursor_up() {
        let size = Vec2::new(800.0, 600.0);
        let moved = moved_cursor(size / 2.0, Vec2::Y, 0.1, size);
        let expected = Vec2::new(400.0, 0.1f32.mul_add(-CURSOR_SPEED, 300.0));
        assert!(moved.abs_diff_eq(expected, 1e-3));
    }

    #[test]
    fn cursor_stays_in_window() {
        let size = Vec2::new(800.0, 600.0);
        let down_right = Vec2::new(1.0, -1.0);
        let moved = moved_cursor(size / 2.0, down_right, 10.0, size);
        assert_eq!(moved, Vec2::new(799.0, 599.0));
        let moved = moved_cursor(size / 2.0, -down_right, 10.0, size);
        assert_eq!(moved, Vec2::ZERO);
    }

    #[test]
    fn stick_right_strafes_right() {
        let mvt = stick_to_walk(Vec2::X, Quat::IDENTITY);
        assert!(mvt.abs_diff_eq(Vec3::X * PLAYER_SPEED, 1e-4));
    }
}
