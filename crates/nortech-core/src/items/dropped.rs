use std::num::NonZeroU32;

use glam::{EulerRot, Quat, Vec3};

use crate::{
    BlockPos, ChunkPos, TICK_PER_SECOND, World,
    aabb::Aabb,
    inventory::Inventory,
    items::{ItemStack, ItemType},
    player::{masked, move_and_collide},
    registry::{
        blocks::BlockRegistry,
        items::{ItemId, ItemRegistry},
    },
};

pub struct DroppedItem {
    stack: ItemStack,

    pos: Vec3,
    velocity: Vec3,
    lifespan: u32,

    pickup_delay: u32,
}

const DT: f32 = 1.0 / TICK_PER_SECOND as f32;
const DAMPEN: f32 = 0.8;

impl DroppedItem {
    const SIZE: f32 = 0.5;

    const AABB_SPLAT_OFFSET: Vec3 = Vec3::splat(Self::SIZE * 0.5);
    const NEG_AABB_SPLAT_OFFSET: Vec3 = Vec3::splat(-Self::SIZE * 0.5);
    const CENTERED_AABB: Aabb =
        Aabb::new(Self::NEG_AABB_SPLAT_OFFSET, Self::AABB_SPLAT_OFFSET);

    const MAX_PICKUP_RADIUS_LIFETIME: u32 = 200;
    const MAX_PICKUP_RADIUS: f32 = 2.0;
    const MIN_PICKUP_RADIUS: f32 = 2.0;

    const MAX_MERGE_RADIUS_LIFETIME: u32 = 200;
    const MIN_MERGE_RADIUS: f32 = 0.375;
    const MAX_MERGE_RADIUS: f32 = 0.375;

    const DEFAULT_THROW_SPEED: f32 = 8.0;
    const GRAVITY: f32 = -0.90;

    const THROWN_DELAY: u32 = 40;
    const DROPPED_DELAY: u32 = 10;

    const EYE_POS_DELTA: Vec3 = Vec3::new(0.0, 0.2, 0.0);

    fn collision_aabb(&self) -> Aabb {
        Self::CENTERED_AABB + self.pos
    }

    pub fn pickup_radius(&self) -> f32 {
        let t = self.lifespan().min(Self::MAX_PICKUP_RADIUS_LIFETIME) as f32
            / Self::MAX_PICKUP_RADIUS_LIFETIME as f32;
        Self::MIN_PICKUP_RADIUS.mul_add(1.0 - t, Self::MAX_PICKUP_RADIUS * t)
    }

    pub const fn stack(&self) -> &ItemStack {
        &self.stack
    }

    pub const fn item_type(&self) -> &ItemType {
        self.stack().item_type()
    }

    pub const fn count(&self) -> NonZeroU32 {
        self.stack().count()
    }

    pub const fn item(&self) -> ItemId {
        self.stack().id()
    }

    pub const fn lifespan(&self) -> u32 {
        self.lifespan
    }

    pub const fn pickup_delay(&self) -> u32 {
        self.pickup_delay
    }

    pub const fn can_be_picked_up(&self) -> bool {
        self.lifespan() > self.pickup_delay()
    }

    pub fn set_count(&mut self, count: NonZeroU32) {
        self.stack.count = count;
    }

    /// Returns true if the item moved
    pub fn step(&mut self, world: &World, registry: &BlockRegistry) -> bool {
        self.lifespan = self.lifespan.saturating_add(1);

        // This is a fixed update, ran once per tick, hence the `DT`
        // constant
        let old_pos = self.pos;

        let mut delta = Vec3::ZERO;
        delta += self.velocity * DT;
        self.velocity *= DAMPEN;
        self.velocity += Vec3::Y * Self::GRAVITY;

        let aabb = self.collision_aabb();
        let (new_aabb, hit) = move_and_collide(world, registry, aabb, delta);

        self.pos = new_aabb.min - Self::CENTERED_AABB.min;
        self.velocity = masked(self.velocity, !hit);

        !self.pos.abs_diff_eq(old_pos, 1e-6)
    }

    pub fn merge_radius(&self) -> f32 {
        let t = self.lifespan().min(Self::MAX_MERGE_RADIUS_LIFETIME) as f32
            / Self::MAX_MERGE_RADIUS;
        Self::MIN_MERGE_RADIUS.mul_add(1.0 - t, Self::MAX_MERGE_RADIUS * t)
    }

    pub fn can_merge(&self, other: &Self, registry: &ItemRegistry) -> bool {
        if self.item_type() != other.item_type() {
            return false;
        }

        if self.pos.distance(other.pos)
            > (self.merge_radius() + other.merge_radius())
        {
            return false;
        }

        if self.count().get() + other.count().get()
            > Inventory::get_stack_size(registry, self.item_type()).get()
        {
            return false;
        }

        true
    }

    #[must_use]
    pub fn merged(&self, mergee: &Self) -> Self {
        let stack = ItemStack {
            count: (self.count().get() + mergee.count().get())
                .try_into()
                .unwrap(),
            ..self.stack().clone()
        };
        Self::new(
            stack,
            self.pos.midpoint(mergee.pos),
            self.velocity.midpoint(mergee.velocity),
        )
        .with_pickup_delay(self.pickup_delay().max(mergee.pickup_delay()))
    }

    pub const fn new(stack: ItemStack, pos: Vec3, velocity: Vec3) -> Self {
        Self {
            stack,
            pos,
            velocity,
            lifespan: 0,
            pickup_delay: Self::DROPPED_DELAY,
        }
    }

    #[must_use]
    pub const fn with_thrown_delay(self) -> Self {
        self.with_pickup_delay(Self::THROWN_DELAY)
    }

    #[must_use]
    pub const fn with_pickup_delay(self, delay: u32) -> Self {
        Self { pickup_delay: delay, ..self }
    }

    pub fn new_with_default_velocity(
        stack: ItemStack,
        eye_pos: Vec3,
        yaw: f32,
        pitch: f32,
    ) -> Self {
        let roll = 0.0;
        let quat = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);
        let dir = quat * Vec3::NEG_Z;
        let pos_offset = quat * Self::EYE_POS_DELTA;
        let velocity = dir * Self::DEFAULT_THROW_SPEED;
        Self::new(stack, eye_pos - pos_offset, velocity)
    }

    pub const fn pos(&self) -> Vec3 {
        self.pos
    }

    pub const fn velocity(&self) -> Vec3 {
        self.velocity
    }

    pub fn block_pos(&self) -> BlockPos {
        self.pos().into()
    }

    pub fn chunk_pos(&self) -> ChunkPos {
        self.block_pos().chunk()
    }
}
