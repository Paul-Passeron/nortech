use std::f32::consts::FRAC_PI_2;

use bevy::{
    input::mouse::AccumulatedMouseMotion,
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};

use nortech_core::{BlockId, Chunk, ChunkPos, LocalPos};

use world::WorldRes;

pub mod meshing;
pub mod world;

fn main() {
    App::new()
        .insert_resource(world::get_default_world_res())
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, cursor_grab)
        .add_systems(Startup, (spawn_player, spawn_world))
        .add_systems(Update, (update_look, update_position))
        .run();
}

fn cursor_grab(mut cursor_options: Single<&mut CursorOptions>) {
    cursor_options.visible = false;
    cursor_options.grab_mode = CursorGrabMode::Locked;
}

fn material_of_block(
    block: BlockId,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) -> Option<Handle<StandardMaterial>> {
    if block == BlockId::AIR {
        None
    } else if block == BlockId::DIRT {
        Some(materials.add(Color::srgb_u8(140, 106, 76)))
    } else if block == BlockId::STONE {
        Some(materials.add(Color::srgb_u8(120, 120, 120)))
    } else {
        None
    }
}

fn setup_chunk_scene(
    chunk_pos: ChunkPos,
    chunk: &Chunk,
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) {
    for local in LocalPos::all() {
        let block_pos = chunk_pos + local;
        let block = chunk.get(local);
        if let Some(m) = material_of_block(block, materials) {
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::from_length(1.0))),
                MeshMaterial3d(m),
                Transform::from_xyz(
                    block_pos.x() as f32,
                    block_pos.y() as f32,
                    block_pos.z() as f32,
                ),
            ));
        }
    }
}

const PLAYER_HEIGHT: f32 = 1.7;

const PLAYER_SPAWN_EYE_POSITION: Vec3 = Vec3::new(7.0, 7.0 + PLAYER_HEIGHT, 7.0);
const PLAYER_SPAWN_EYE_DIRECTION: Vec3 = Vec3::new(1.0, 0.0, 0.0);
const PLAYER_SPEED: f32 = 6.0;
const PLAYER_FLY_SPEED: f32 = 6.0;

#[derive(Component)]
#[require(Camera3d, Projection = fly_projection())]
struct FlyCamera;

#[derive(Debug, Component)]
#[require(CameraSensitivity, Transform)]
struct Player;

#[derive(Debug, Component, Deref, DerefMut)]
struct CameraSensitivity(Vec2);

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

fn fly_projection() -> Projection {
    Projection::from(PerspectiveProjection {
        fov: 70.0_f32.to_radians(),
        ..default()
    })
}

fn spawn_player(mut commands: Commands) {
    commands.spawn((
        Player,
        Visibility::default(),
        Transform::from_translation(PLAYER_SPAWN_EYE_POSITION).looking_at(
            PLAYER_SPAWN_EYE_POSITION + PLAYER_SPAWN_EYE_DIRECTION,
            Vec3::Y,
        ),
        children![FlyCamera],
    ));
}

fn spawn_world(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    world: Res<WorldRes>,
) {
    commands.spawn((
        PointLight {
            color: Color::WHITE,
            intensity: 100_000.0,
            range: 20.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(10.0, 17.0, 7.0),
    ));

    for (chunk_pos, chunk) in world.0.chunks() {
        setup_chunk_scene(chunk_pos, chunk, &mut commands, &mut meshes, &mut materials);
    }
}

fn update_look(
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

        const PITCH_LIMIT: f32 = FRAC_PI_2 - 0.01;
        let pitch = (pitch + delta_pitch).clamp(-PITCH_LIMIT, PITCH_LIMIT);

        transform.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);
    }
}

fn wasd(dt: f32, keys: &Res<ButtonInput<KeyCode>>, facing_rotation: Quat) -> Vec3 {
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

fn fly(dt: f32, keys: &ButtonInput<KeyCode>) -> Vec3 {
    let mut dir = Vec3::ZERO;
    if keys.pressed(KeyCode::Space) {
        dir += Vec3::Y;
    }
    if keys.pressed(KeyCode::ShiftLeft) {
        dir -= Vec3::Y;
    }
    dir * dt * PLAYER_FLY_SPEED
}

fn update_position(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut player: Single<&mut Transform, With<Player>>,
) {
    let dt = time.delta_secs();
    let mvt = wasd(dt, &keys, player.rotation) + fly(dt, &keys);
    player.translation += mvt;
}
