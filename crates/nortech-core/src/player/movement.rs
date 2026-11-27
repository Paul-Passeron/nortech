use glam::{BVec3, Vec3, vec3};

use crate::{World, aabb::Aabb, player::move_and_collide};

pub const MAX_DT: f32 = 0.05;
pub const JUMP_SPEED: f32 = 10.0;

#[derive(Debug, Clone, PartialEq)]
pub struct BodyState {
    pub velocity: Vec3,
    pub grounded: bool,
}

pub struct WorldInputs<'a> {
    world: &'a World,

    #[allow(unused)]
    dt: f32,
}

impl<'a> WorldInputs<'a> {
    pub fn new(world: &'a World, dt: f32) -> Self {
        let dt = if dt.is_finite() { dt.min(MAX_DT) } else { 0.0 };
        Self { world, dt }
    }
}

pub struct PlayerInput {
    pub wish_move: Vec3,
    pub jump: bool,
}

impl PlayerInput {
    pub fn new(wish_move: Vec3, jump: bool) -> Self {
        Self { wish_move, jump }
    }
}

fn masked(v: Vec3, mask: BVec3) -> Vec3 {
    vec3(
        if mask.x { v.x } else { 0.0 },
        if mask.y { v.y } else { 0.0 },
        if mask.z { v.z } else { 0.0 },
    )
}

impl BodyState {
    pub fn new() -> Self {
        Self { velocity: Vec3::ZERO, grounded: false }
    }

    pub fn step(
        &mut self,
        player: Aabb,
        w_in: WorldInputs<'_>,
        p_in: PlayerInput,
    ) -> Vec3 {
        let (next_aabb, hit) =
            move_and_collide(&w_in.world, player, p_in.wish_move);

        self.velocity = masked(self.velocity, !hit);

        let validated_movement = next_aabb.min - player.min;

        self.grounded = hit.y && p_in.wish_move.y < 0.0;

        if self.grounded && p_in.jump {
            self.velocity += Vec3::Y * JUMP_SPEED;
        }

        validated_movement
    }
}

impl Default for BodyState {
    fn default() -> Self {
        Self::new()
    }
}
