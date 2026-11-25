use glam::{Vec3, vec3};

use crate::aabb::Aabb;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlayerId(pub u32);

pub const PLAYER_HEIGHT: f32 = 1.8;

pub const PLAYER_EYE_HEIGHT: f32 = 1.7;

pub const PLAYER_WIDTH: f32 = 0.8;

pub const PLAYER_AABB: Aabb = Aabb::new(
    vec3(-PLAYER_WIDTH / 2.0, PLAYER_HEIGHT, -PLAYER_WIDTH / 2.0),
    vec3(PLAYER_WIDTH / 2.0, PLAYER_HEIGHT, PLAYER_WIDTH / 2.0),
);

pub fn player_feet_from_eye_position(eye: Vec3) -> Vec3 {
    vec3(eye.x, eye.y - PLAYER_EYE_HEIGHT, eye.z)
}

pub fn player_aabb_from_eye_position(eye: Vec3) -> Aabb {
    PLAYER_AABB + player_feet_from_eye_position(eye)
}
