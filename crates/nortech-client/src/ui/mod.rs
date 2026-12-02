use bevy::prelude::*;

use crate::ui::slots::SlotsPlugin;

pub mod slots;
pub mod theme;
pub mod widgets;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(SlotsPlugin);
    }
}
