use std::f32::consts::FRAC_PI_2;

use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*};

use nortech_core::{BlockId, Chunk, ChunkPos, LocalPos};

use world::WorldRes;

pub mod world;

#[derive(Debug, Component)]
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

#[derive(Debug, Component)]
struct WorldModelCamera;

fn main() {
    App::new()
        .insert_resource(world::get_default_world_res())
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, (spawn_player, spawn_world))
        .add_systems(Update, update_look)
        .run();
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

const PLAYER_HEIGHT: f32 = 0.8;

const PLAYER_SPAWN_POSITION: Vec3 = Vec3::new(7.0, 10.0 + PLAYER_HEIGHT, 7.0);

fn spawn_player(mut commands: Commands) {
    commands.spawn((
        Player,
        CameraSensitivity::default(),
        Transform::from_translation(PLAYER_SPAWN_POSITION).looking_at(
            Vec3 {
                x: PLAYER_SPAWN_POSITION.x + 1.0,
                y: PLAYER_SPAWN_POSITION.y,
                z: PLAYER_SPAWN_POSITION.z,
            },
            Vec3::Y,
        ),
        Visibility::default(),
        children![(
            WorldModelCamera,
            Camera3d::default(),
            Projection::from(PerspectiveProjection {
                fov: 90.0_f32.to_radians(),
                ..default()
            }),
        ),],
    ));
}

fn spawn_world(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    world: Res<WorldRes>,
) {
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
