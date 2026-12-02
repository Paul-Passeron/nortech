use bevy::prelude::*;

pub const SLOT_SIZE: f32 = 48.0;
pub const SLOT_GAP: f32 = 6.0;
/// Space between a slot's border and its item icon.
pub const SLOT_ICON_MARGIN: f32 = 6.0;
pub const SLOT_COUNT_FONT_SIZE: f32 = 12.0;

pub const SLOT_BG_COLOR: Color = Color::srgba(0.05, 0.05, 0.05, 0.9);
pub const SELECTED_OUTLINE: Color = Color::srgba(1.0, 1.0, 1.0, 0.9);
