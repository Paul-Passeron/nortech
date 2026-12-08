use bevy::prelude::*;

use crate::ui::theme::SLOT_GAP;

pub fn menu_root() -> impl Bundle {
    Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        flex_direction: FlexDirection::Column,
        row_gap: px(SLOT_GAP),
        ..default()
    }
}

pub fn row() -> impl Bundle {
    Node {
        flex_direction: FlexDirection::Row,
        // Shorter children (an output slot next to a 3x3 grid) sit in the
        // middle instead of being stretched and drawn at the top.
        align_items: AlignItems::Center,
        column_gap: px(SLOT_GAP),
        ..default()
    }
}

pub fn column() -> impl Bundle {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(SLOT_GAP),
        ..default()
    }
}
