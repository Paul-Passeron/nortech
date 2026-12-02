use bevy::prelude::*;
use nortech_core::player::{HOTBAR_COUNT, INVENTORY_CAPACITY};

use crate::{
    menus::Menu,
    player::Player,
    ui::{slots::slot_grid, widgets::menu_root},
};

pub struct InventoryMenuPlugin;

impl InventoryMenuPlugin {
    fn spawn(mut commands: Commands, player: Single<Entity, With<Player>>) {
        let player = *player;
        let width = HOTBAR_COUNT as usize;
        commands.spawn((
            Name::new("Inventory menu"),
            DespawnOnExit(Menu::Inventory),
            menu_root(),
            children![
                slot_grid(player, width..INVENTORY_CAPACITY as usize, width),
                slot_grid(player, 0..width, width),
            ],
        ));
    }
}

impl Plugin for InventoryMenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Menu::Inventory), Self::spawn);
    }
}
