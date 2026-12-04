use bevy::prelude::*;

pub const SLOT_SIZE: f32 = 48.0;
pub const SLOT_GAP: f32 = 6.0;
/// Space between a slot's border and its item icon.
pub const SLOT_ICON_MARGIN: f32 = 6.0;
pub const SLOT_COUNT_FONT_SIZE: f32 = 12.0;

pub const SLOT_BG_COLOR: Color = Color::srgba(0.05, 0.05, 0.05, 0.9);
pub const SLOT_HOVERED_BG_COLOR: Color = Color::srgba(0.2, 0.2, 0.2, 0.9);
pub const SLOT_PRESSED_BG_COLOR: Color = Color::srgba(0.35, 0.35, 0.35, 0.9);
pub const SELECTED_OUTLINE: Color = Color::srgba(1.0, 1.0, 1.0, 0.9);

pub const PANEL_BG_COLOR: Color = Color::srgba(0.15, 0.15, 0.15, 0.9);
pub const PANEL_PADDING: f32 = 12.0;
pub const MENU_TITLE_FONT_SIZE: f32 = 18.0;
pub const PROGRESS_WIDTH: f32 = 48.0;
pub const PROGRESS_HEIGHT: f32 = 12.0;
pub const PROGRESS_BG_COLOR: Color = Color::srgba(0.05, 0.05, 0.05, 0.9);
pub const PROGRESS_FILL_COLOR: Color = Color::srgba(0.9, 0.9, 0.9, 0.9);
