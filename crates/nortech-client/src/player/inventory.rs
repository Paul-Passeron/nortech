use bevy::{
    ecs::spawn::SpawnIter, input::mouse::AccumulatedMouseScroll, prelude::*,
};
use nortech_core::{
    inventory::Inventory,
    player::{HOTBAR_COUNT, INVENTORY_CAPACITY},
};

use crate::{
    menus::Menu,
    player::Player,
    sets::ClientSet,
    ui::{
        slots::{SlotView, SlotsPlugin, slot},
        theme::{SELECTED_OUTLINE, SLOT_GAP},
    },
};

pub struct PlayerInventoryPlugin;

/// Root of the hotbar HUD. Only exists while no menu is open.
#[derive(Debug, Component)]
struct Hotbar;

/// Marks the hotbar's slots, which outline the selected slot.
#[derive(Debug, Component)]
struct HotbarSlot;

impl PlayerInventoryPlugin {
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

    /// Spawns the hotbar when no menu is open and there is none yet (see
    /// `build`). Despawned when a menu opens.
    fn spawn_hotbar(
        mut commands: Commands,
        player: Single<Entity, With<Player>>,
    ) {
        let player = *player;
        let slots = (0..HOTBAR_COUNT as usize)
            .map(move |i| (slot(player, i), HotbarSlot));
        commands.spawn((
            Name::new("Hotbar"),
            Hotbar,
            DespawnOnExit(Menu::None),
            Node {
                position_type: PositionType::Absolute,
                bottom: px(16),
                width: percent(100),
                justify_content: JustifyContent::Center,
                flex_direction: FlexDirection::Row,
                column_gap: px(SLOT_GAP),
                ..default()
            },
            Children::spawn(SpawnIter(slots)),
        ));
    }

    fn select_slot(
        keys: Res<ButtonInput<KeyCode>>,
        scroll: Res<AccumulatedMouseScroll>,
        mut state: Single<&mut PlayerInventoryState, With<Player>>,
    ) {
        let count = HOTBAR_COUNT as usize;
        if count == 0 {
            return;
        }

        let mut selected = if let Some(i) = Self::SLOT_KEYS
            .iter()
            .take(count)
            .position(|k| keys.just_pressed(*k))
        {
            i
        } else {
            state.selected_slot
        };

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

    fn outline_selected_slot(
        state: Single<Ref<PlayerInventoryState>, With<Player>>,
        mut slots: Query<(Ref<SlotView>, &mut Outline), With<HotbarSlot>>,
    ) {
        for (view, mut outline) in &mut slots {
            if !(state.is_changed() || view.is_added()) {
                continue;
            }
            outline.color = if view.index == state.selected_slot {
                SELECTED_OUTLINE
            } else {
                Color::NONE
            };
        }
    }
}

impl Plugin for PlayerInventoryPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, Self::select_slot.in_set(ClientSet::Input))
            .add_systems(
                Update,
                (
                    Self::spawn_hotbar
                        .run_if(in_state(Menu::None))
                        .run_if(not(any_with_component::<Hotbar>)),
                    Self::outline_selected_slot,
                )
                    .chain()
                    .before(SlotsPlugin::refresh_slot_views)
                    .in_set(ClientSet::Ui),
            );
    }
}

#[derive(Debug, DerefMut, Deref, Component)]
pub struct InventoryComponent(Inventory);

#[derive(Debug, Default, Component)]
pub struct PlayerInventoryState {
    selected_slot: usize,
}

impl PlayerInventoryState {
    #[allow(unused)]
    pub const fn selected_slot(&self) -> usize {
        self.selected_slot
    }
}

impl InventoryComponent {
    pub fn default_for_player() -> Self {
        Self(Inventory::new(INVENTORY_CAPACITY as usize))
    }
}
