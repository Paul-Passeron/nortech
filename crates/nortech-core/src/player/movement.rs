use glam::{BVec3, Vec2, Vec3, Vec3Swizzles, vec3};

use crate::{
    TICK_PER_SECOND, World, aabb::Aabb, player::move_and_collide,
    registry::blocks::BlockRegistry,
};

pub const MAX_DT: f32 = 0.05;
pub const JUMP_SPEED_PER_TICK: f32 = 0.42;
pub const JUMP_SPEED: f32 = JUMP_SPEED_PER_TICK * TICK_PER_SECOND as f32;
pub const GROUND_ACCEL: f32 = 60.0;
pub const AIR_ACCEL: f32 = 12.0;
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
    pub velocity_xz: Vec2,
    pub velocity_y: f32,
    pub grounded: bool,
}

impl BodyState {
    pub fn velocity(&self) -> Vec3 {
        vec3(self.velocity_xz[0], self.velocity_y, self.velocity_xz[1])
    }
}

pub struct WorldInputs<'a> {
    world: &'a World,
    registry: &'a BlockRegistry,

    #[allow(unused)]
    dt: f32,

    apply_gravity: bool,
}

impl<'a> WorldInputs<'a> {
    pub const fn new(
        world: &'a World,
        registry: &'a BlockRegistry,
        dt: f32,
        apply_gravity: bool,
    ) -> Self {
        let dt = if dt.is_finite() { dt.min(MAX_DT) } else { 0.0 };
        Self { world, registry, dt, apply_gravity }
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

pub const fn masked(v: Vec3, mask: BVec3) -> Vec3 {
    vec3(
        if mask.x { v.x } else { 0.0 },
        if mask.y { v.y } else { 0.0 },
        if mask.z { v.z } else { 0.0 },
    )
}

impl BodyState {
    pub const fn new() -> Self {
        Self { velocity_xz: Vec2::ZERO, velocity_y: 0.0, grounded: false }
    }

    pub fn step(
        &mut self,
        player: Aabb,
        w_in: WorldInputs<'_>,
        p_in: PlayerInput,
    ) -> Vec3 {
        let accel = if self.grounded || !w_in.apply_gravity {
            GROUND_ACCEL
        } else {
            AIR_ACCEL
        };
        self.velocity_xz =
            self.velocity_xz.move_towards(p_in.wish_move.xz(), accel * w_in.dt);

        let mvt =
            (self.velocity() + p_in.wish_move.with_xz(Vec2::ZERO)) * w_in.dt;

        let (next_aabb, hit) =
            move_and_collide(w_in.world, w_in.registry, player, mvt);

        let velocity = masked(self.velocity(), !hit);
        self.velocity_xz = velocity.xz();
        self.velocity_y = velocity.y;

        let validated_movement = next_aabb.min - player.min;

        self.grounded = hit.y && (self.grounded || mvt.y < 0.0);

        if w_in.apply_gravity {
            self.velocity_y = GRAVITY_VEC.y.mul_add(w_in.dt, self.velocity_y);
        }

        if self.grounded && p_in.jump {
            self.velocity_y = JUMP_SPEED;
        }

        validated_movement
    }
}

impl Default for BodyState {
    fn default() -> Self {
        Self::new()
    }
}
