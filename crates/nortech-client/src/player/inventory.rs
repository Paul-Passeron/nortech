use bevy::{input::mouse::AccumulatedMouseScroll, prelude::*};
use nortech_core::items::{Inventory, ItemMetadata, ItemStack, ItemType};

use crate::{
    logging::Logger, player::Player, registry::ItemRegistryRes,
    render::items::ItemTextures, sets::ClientSet,
};

pub struct PlayerInventoryPlugin;

/// Marks the hotbar slot UI node that displays inventory slot `.0`.
#[derive(Debug, Component)]
struct HotbarSlot(usize);

/// Marks the item icon inside hotbar slot `.0`.
#[derive(Debug, Component)]
struct HotbarIcon(usize);

/// Marks the stack count text inside hotbar slot `.0`.
#[derive(Debug, Component)]
struct HotbarCount(usize);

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
                root.spawn(Self::slot(i)).with_children(|slot| {
                    slot.spawn(Self::icon(i));
                    // Spawned after the icon so it draws on top of it.
                    slot.spawn(Self::count(i));
                });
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

    /// Item image drawn on top of the slot's background. Hidden while the
    /// slot is empty, since an `ImageNode` with no image renders as a white
    /// square.
    fn icon(index: usize) -> impl Bundle {
        (
            HotbarIcon(index),
            // Fills the slot minus the margin. `width: 100%` plus a margin
            // would overflow the slot.
            Node { flex_grow: 1.0, margin: UiRect::all(px(6)), ..default() },
            ImageNode::default(),
            Visibility::Hidden,
        )
    }

    /// Small count in the slot's bottom-right corner. Absolutely positioned
    /// so it overlaps the icon instead of taking layout space from it.
    fn count(index: usize) -> impl Bundle {
        (
            HotbarCount(index),
            Node {
                position_type: PositionType::Absolute,
                right: px(3),
                bottom: px(1),
                ..default()
            },
            Text::default(),
            TextFont { font_size: FontSize::Px(12.0), ..default() },
            TextColor(Color::WHITE),
            // Keeps the number readable over light textures.
            TextShadow::default().color = Srgba::new(0.0, 0.0, 0.0, 0.0).into(),
            Visibility::Hidden,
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

    fn debug_add_item_in_hand(
        mut player: Query<
            (Mut<InventoryComponent>, Ref<PlayerInventoryState>),
            With<Player>,
        >,
        registry: Res<ItemRegistryRes>,
        logger: Res<Logger>,
        keys: Res<ButtonInput<KeyCode>>,
    ) {
        if !keys.just_pressed(KeyCode::KeyO) {
            return;
        }
        let Ok((mut inv, state)) = player.single_mut() else { return };
        let Some(item) = registry.get_id("dirt") else { return };

        match inv.insert(
            &registry,
            state.selected_slot,
            ItemStack {
                item: ItemType { id: item, metadata: ItemMetadata::default() },
                count: 1.try_into().unwrap(),
            },
        ) {
            Ok(response) => {
                if let Some(leftovers) = response.leftover {
                    logger.warn(format!(
                        "Couldn't add all items to slot: leftovers = {leftovers:?}"
                    ));
                }
            }
            Err(err) => logger
                .error(format!("Couldn't add item to slot! Reason {err:?}")),
        }
    }

    fn render_ui(
        player: Query<
            (Ref<InventoryComponent>, Ref<PlayerInventoryState>),
            With<Player>,
        >,
        mut slots: Query<(&HotbarSlot, &mut BackgroundColor, &mut Outline)>,
        mut icons: Query<
            (&HotbarIcon, &mut ImageNode, &mut Visibility),
            Without<HotbarCount>,
        >,
        mut counts: Query<
            (&HotbarCount, &mut Text, &mut Visibility),
            Without<HotbarIcon>,
        >,
        item_textures: Res<ItemTextures>,
    ) {
        let Ok((inv, state)) = player.single() else { return };

        if !(inv.is_changed()
            || state.is_changed()
            || item_textures.is_changed())
        {
            return;
        }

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

        for (icon, mut image, mut visibility) in &mut icons {
            match inv.get(icon.0) {
                Some(stack) => {
                    let handle = item_textures.get(stack.id());
                    if image.image != handle {
                        image.image = handle;
                    }
                    *visibility = Visibility::Inherited;
                }
                None => *visibility = Visibility::Hidden,
            }
        }

        for (count, mut text, mut visibility) in &mut counts {
            // A single item doesn't need a number.
            match inv.get(count.0).map(|stack| stack.count().get()) {
                Some(n) if n > 1 => {
                    let n = n.to_string();
                    if text.0 != n {
                        text.0 = n;
                    }
                    *visibility = Visibility::Inherited;
                }
                _ => *visibility = Visibility::Hidden,
            }
        }
    }
}

impl Plugin for PlayerInventoryPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(Self::spawn_hotbar)
            .add_systems(Update, Self::select_slot.in_set(ClientSet::Input))
            .add_systems(
                Update,
                Self::debug_add_item_in_hand.in_set(ClientSet::Input),
            )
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
    #[allow(unused)]
    pub const fn selected_slot(&self) -> usize {
        self.selected_slot
    }
}

impl InventoryComponent {
    pub fn default_for_player() -> Self {
        // For the moment, the player's inventory is just the hotbar
        Self(Inventory::new(8))
    }
}
