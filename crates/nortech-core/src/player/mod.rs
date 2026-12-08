#[cfg(test)]
mod test;

mod collision;
mod movement;

pub use collision::*;
use glam::Vec3;
pub use movement::*;
use serde::{Deserialize, Serialize};

use crate::{
    inventory::Inventory,
    items::{ItemMetadata, ItemStack, ItemType},
    registry::items::ItemRegistry,
};

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
)]
pub struct PlayerId(pub u32);

pub const PLAYER_HEIGHT: f32 = 1.8;

pub const PLAYER_EYE_HEIGHT: f32 = 1.7;

pub const PLAYER_WIDTH: f32 = 0.6;

pub const HOTBAR_COUNT: u32 = 8;

/// Rows shown when the inventory is open, hotbar included. Each row has
/// `HOTBAR_COUNT` slots.
pub const INVENTORY_ROWS: u32 = 4;

pub const INVENTORY_CAPACITY: u32 = INVENTORY_ROWS * HOTBAR_COUNT;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PlayerPosition {
    pub position: Vec3,
    pub yaw: f32,
    pub pitch: f32,
}

pub fn default_player_inventory(registry: &ItemRegistry) -> Inventory {
    let mut this = Inventory::new(INVENTORY_CAPACITY as usize);
    let coal = registry.get_id("coal").unwrap();
    let _ = this
        .insert(
            registry,
            0,
            ItemStack {
                item: ItemType {
                    id: coal,
                    metadata: ItemMetadata { stack_size_override: None },
                },
                count: 64.try_into().unwrap(),
            },
        )
        .ok()
        .unwrap();
    let small_coal = registry.get_id("small_coal").unwrap();
    let _ = this
        .insert(
            registry,
            1,
            ItemStack {
                item: ItemType {
                    id: small_coal,
                    metadata: ItemMetadata { stack_size_override: None },
                },
                count: 64.try_into().unwrap(),
            },
        )
        .ok()
        .unwrap();

    let crafting_table = registry.get_id("crafting_table").unwrap();
    let _ = this
        .insert(
            registry,
            2,
            ItemStack {
                item: ItemType {
                    id: crafting_table,
                    metadata: ItemMetadata { stack_size_override: None },
                },
                count: 64.try_into().unwrap(),
            },
        )
        .ok()
        .unwrap();
    this
}
