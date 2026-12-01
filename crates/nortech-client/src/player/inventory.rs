use bevy::prelude::*;
use nortech_core::items::Inventory;

#[derive(Debug, DerefMut, Deref, Component)]
pub struct InventoryComponent(Inventory);

impl InventoryComponent {
    pub fn default_for_player() -> Self {
        // For the moment, the player's inventory is just the hotbar
        InventoryComponent(Inventory::new(8))
    }
}
