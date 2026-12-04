use bevy::prelude::*;

use crate::ui::{held::HeldPlugin, slots::SlotsPlugin};

pub mod held;
pub mod slots;
pub mod theme;
pub mod widgets;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((SlotsPlugin, HeldPlugin));
    }
}
