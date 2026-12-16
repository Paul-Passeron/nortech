use bevy::{
    ecs::spawn::SpawnIter, input::mouse::AccumulatedMouseScroll, prelude::*,
};
use nortech_core::{
    inventory::{ExtractResponse, Inventory},
    player::{HOTBAR_COUNT, INVENTORY_CAPACITY},
    protocol::{DropItemMsg, SelectSlotMsg, ToggleInventoryMsg},
};

use crate::{
    logging::Logger,
    menus::Menu,
    net::ClientConnectionRes,
    player::{Player, gamepad},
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
    const DROP_KEY: KeyCode = KeyCode::KeyQ;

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
        gamepads: Query<&Gamepad>,
        mut state: Single<&mut PlayerInventoryState, With<Player>>,
        mut connection: ResMut<ClientConnectionRes>,
        logger: Res<Logger>,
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

        // Scrolling up or the left bumper moves left, scrolling down or the
        // right bumper moves right; wraps around.
        let dy = scroll.delta.y;
        if dy > 0.0 || gamepad::previous_slot(&gamepads) {
            selected = (selected + count - 1) % count;
        }
        if dy < 0.0 || gamepad::next_slot(&gamepads) {
            selected = (selected + 1) % count;
        }

        // Only write when it changes so `Changed` filters stay meaningful.
        if selected != state.selected_slot {
            state.selected_slot = selected;
            // The server needs the hand to validate breaking.
            let msg = SelectSlotMsg { slot: selected };
            if let Err(err) = connection.send(msg, &logger) {
                logger.error(format!("Error sending select slot msg: {err:?}"));
            }
        }
    }

    fn drop_selected_item(
        keys: Res<ButtonInput<KeyCode>>,
        mut connection: ResMut<ClientConnectionRes>,
        logger: Res<Logger>,
        player: Single<
            (&mut InventoryComponent, &PlayerInventoryState),
            With<Player>,
        >,
    ) {
        if !keys.just_pressed(Self::DROP_KEY) {
            return;
        }
        let (mut inventory, state) = player.into_inner();
        let slot = state.selected_slot;
        let Ok(slot_u16) = u16::try_from(slot) else {
            logger.error(format!("slot {slot} does not fit in a drop message"));
            return;
        };

        let whole_stack =
            keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
        let max_amount = if whole_stack { u32::MAX } else { 1 };

        let amount = match inventory.extract(slot, max_amount) {
            Ok(ExtractResponse { removed: Some(removed) }) => removed.count,
            // Empty slot: nothing to drop.
            Ok(ExtractResponse { removed: None }) => return,
            Err(err) => {
                logger
                    .error(format!("could not drop from slot {slot}: {err:?}"));
                return;
            }
        };

        if let Err(err) =
            connection.send(DropItemMsg { slot: slot_u16, amount }, &logger)
        {
            logger.error(format!("Error sending drop item msg: {err:?}"));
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
                Self::drop_selected_item.in_set(ClientSet::GameplayInput),
            )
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
    pub const fn selected_slot(&self) -> usize {
        self.selected_slot
    }
}

impl InventoryComponent {
    pub fn default_for_player() -> Self {
        Self(Inventory::new(INVENTORY_CAPACITY as usize))
    }
}

pub fn toggle_inventory(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut conn: ResMut<ClientConnectionRes>,
    logger: Res<Logger>,
) {
    if !keys.just_pressed(KeyCode::KeyE)
        && !gamepad::toggle_inventory(&gamepads)
    {
        return;
    }
    if let Err(err) = conn.send(ToggleInventoryMsg {}, &logger) {
        logger
            .error(format!("error sending toggle inventory message: {err:?}"));
    }
}
