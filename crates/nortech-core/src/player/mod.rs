#[cfg(test)]
mod test;

mod collision;
mod movement;

pub use collision::*;
use glam::Vec3;
pub use movement::*;
use serde::{Deserialize, Serialize};

use crate::{inventory::Inventory, registry::items::ItemRegistry};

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

#[cfg(not(feature = "dev"))]
pub fn default_player_inventory(_registry: &ItemRegistry) -> Inventory {
    Inventory::new(INVENTORY_CAPACITY as usize)
}

#[cfg(feature = "dev")]
pub fn default_player_inventory(registry: &ItemRegistry) -> Inventory {
    use crate::items::{ItemMetadata, ItemStack, ItemType};

    let mut inv = Inventory::new(INVENTORY_CAPACITY as usize);
    let _ = inv.insert(
        registry,
        0,
        ItemStack {
            item: ItemType {
                id: registry.get_id("nortech:iron_pickaxe").unwrap(),
                metadata: ItemMetadata::default(),
            },
            count: 1.try_into().unwrap(),
        },
    );
    let _ = inv.insert(
        registry,
        1,
        ItemStack {
            item: ItemType {
                id: registry.get_id("nortech:wood_pickaxe").unwrap(),
                metadata: ItemMetadata::default(),
            },
            count: 1.try_into().unwrap(),
        },
    );
    inv
}
