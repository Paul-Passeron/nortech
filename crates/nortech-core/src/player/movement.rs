use glam::{BVec3, Vec3, vec3};

use crate::{TICK_PER_SECOND, World, aabb::Aabb, player::move_and_collide};

pub const MAX_DT: f32 = 0.05;
pub const JUMP_SPEED_PER_TICK: f32 = 0.42;
pub const JUMP_SPEED: f32 = JUMP_SPEED_PER_TICK * TICK_PER_SECOND as f32;
pub const GRAVITY_IN_BLOCKS_PER_TICK_SQUARED: f32 = -0.08;
pub const GRAVITY_VEC: Vec3 = vec3(
    0.0,
    GRAVITY_IN_BLOCKS_PER_TICK_SQUARED
        * TICK_PER_SECOND as f32
        * TICK_PER_SECOND as f32,
    0.0,
);

#[derive(Debug, Clone, PartialEq)]
pub struct BodyState {
    pub velocity: Vec3,
    pub grounded: bool,
}

pub struct WorldInputs<'a> {
    world: &'a World,

    #[allow(unused)]
    dt: f32,

    apply_gravity: bool,
}

impl<'a> WorldInputs<'a> {
    pub const fn new(world: &'a World, dt: f32, apply_gravity: bool) -> Self {
        let dt = if dt.is_finite() { dt.min(MAX_DT) } else { 0.0 };
        Self { world, dt, apply_gravity }
    }
}

pub struct PlayerInput {
    // In block speed, not time-adjusted
    pub wish_move: Vec3,
    pub jump: bool,
}

impl PlayerInput {
    pub const fn new(wish_move: Vec3, jump: bool) -> Self {
        Self { wish_move, jump }
    }
}

const fn masked(v: Vec3, mask: BVec3) -> Vec3 {
    vec3(
        if mask.x { v.x } else { 0.0 },
        if mask.y { v.y } else { 0.0 },
        if mask.z { v.z } else { 0.0 },
    )
}

impl BodyState {
    pub const fn new() -> Self {
        Self { velocity: Vec3::ZERO, grounded: false }
    }

    pub fn step(
        &mut self,
        player: Aabb,
        w_in: WorldInputs<'_>,
        p_in: PlayerInput,
    ) -> Vec3 {
        let mvt = (p_in.wish_move + self.velocity) * w_in.dt;

        let (next_aabb, hit) = move_and_collide(w_in.world, player, mvt);

        self.velocity = masked(self.velocity, !hit);

        let validated_movement = next_aabb.min - player.min;

        self.grounded = hit.y && (self.grounded || mvt.y < 0.0);

        if w_in.apply_gravity {
            self.velocity += GRAVITY_VEC * w_in.dt;
        }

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
