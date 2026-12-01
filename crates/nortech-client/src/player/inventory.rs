use bevy::{input::mouse::AccumulatedMouseScroll, prelude::*};
use nortech_core::items::Inventory;

use crate::{player::Player, sets::ClientSet};

pub struct PlayerInventoryPlugin;

/// Marks the hotbar slot UI node that displays inventory slot `.0`.
#[derive(Debug, Component)]
struct HotbarSlot(usize);

impl PlayerInventoryPlugin {
    const SLOT_SIZE: f32 = 48.0;
    const SLOT_GAP: f32 = 6.0;
    const EMPTY_COLOR: Color = Color::srgba(0.05, 0.05, 0.05, 0.9);
    const FILLED_COLOR: Color = Color::srgba(0.25, 0.25, 0.25, 0.9);
    const SELECTED_OUTLINE: Color = Color::srgba(1.0, 1.0, 1.0, 0.9);

    const SLOT_KEYS: [KeyCode; 9] = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
    ];

    /// Spawns the hotbar once the player (and so its inventory) exists.
    /// No dedicated UI camera: the UI renders on the player's `Camera3d`.
    fn spawn_hotbar(
        add: On<Add<PlayerInventoryState>>,
        inventories: Query<&InventoryComponent>,
        mut commands: Commands,
    ) {
        let Ok(inv) = inventories.get(add.entity) else { return };
        commands.spawn(Self::root()).with_children(|root| {
            for i in 0..inv.slot_count() {
                root.spawn(Self::slot(i));
            }
        });
    }

    fn root() -> impl Bundle {
        (
            Name::new("Hotbar"),
            Node {
                position_type: PositionType::Absolute,
                bottom: px(16),
                width: percent(100),
                justify_content: JustifyContent::Center,
                flex_direction: FlexDirection::Row,
                column_gap: px(Self::SLOT_GAP),
                ..default()
            },
        )
    }

    fn slot(index: usize) -> impl Bundle {
        (
            HotbarSlot(index),
            Node {
                width: px(Self::SLOT_SIZE),
                height: px(Self::SLOT_SIZE),
                ..default()
            },
            BackgroundColor(Self::EMPTY_COLOR),
            // Outline doesn't take layout space, so highlighting a slot
            // doesn't shift the others.
            Outline::new(px(3), Val::ZERO, Color::NONE),
        )
    }

    fn select_slot(
        keys: Res<ButtonInput<KeyCode>>,
        scroll: Res<AccumulatedMouseScroll>,
        mut player: Query<
            (&InventoryComponent, &mut PlayerInventoryState),
            With<Player>,
        >,
    ) {
        let Ok((inv, mut state)) = player.single_mut() else { return };
        let count = inv.slot_count();
        if count == 0 {
            return;
        }

        let mut selected = state.selected_slot;
        if let Some(i) = Self::SLOT_KEYS
            .iter()
            .take(count)
            .position(|k| keys.just_pressed(*k))
        {
            selected = i;
        }

        // Scrolling up moves left, scrolling down moves right; wraps around.
        let dy = scroll.delta.y;
        if dy > 0.0 {
            selected = (selected + count - 1) % count;
        } else if dy < 0.0 {
            selected = (selected + 1) % count;
        }

        // Only write when it changes so `Changed` filters stay meaningful.
        if selected != state.selected_slot {
            state.selected_slot = selected;
        }
    }

    fn render_ui(
        player: Query<
            (&InventoryComponent, &PlayerInventoryState),
            (
                With<Player>,
                Or<(
                    Changed<InventoryComponent>,
                    Changed<PlayerInventoryState>,
                )>,
            ),
        >,
        mut slots: Query<(&HotbarSlot, &mut BackgroundColor, &mut Outline)>,
    ) {
        let Ok((inv, state)) = player.single() else { return };
        for (slot, mut bg, mut outline) in &mut slots {
            bg.0 = if inv.get(slot.0).is_some() {
                Self::FILLED_COLOR
            } else {
                Self::EMPTY_COLOR
            };
            outline.color = if slot.0 == state.selected_slot {
                Self::SELECTED_OUTLINE
            } else {
                Color::NONE
            };
        }
    }
}

impl Plugin for PlayerInventoryPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(Self::spawn_hotbar)
            .add_systems(Update, Self::select_slot.in_set(ClientSet::Input))
            .add_systems(Update, Self::render_ui.in_set(ClientSet::Ui));
    }
}

#[derive(Debug, DerefMut, Deref, Component)]
pub struct InventoryComponent(Inventory);

#[derive(Debug, Default, Component)]
pub struct PlayerInventoryState {
    selected_slot: usize,
}

impl PlayerInventoryState {
    pub fn selected_slot(&self) -> usize {
        self.selected_slot
    }
}

impl InventoryComponent {
    pub fn default_for_player() -> Self {
        // For the moment, the player's inventory is just the hotbar
        InventoryComponent(Inventory::new(8))
    }
}
