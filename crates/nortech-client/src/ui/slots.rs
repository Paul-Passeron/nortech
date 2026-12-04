use std::ops::Range;

use bevy::{ecs::spawn::SpawnIter, prelude::*};
use nortech_core::items::ItemStack;

use crate::{
    player::inventory::InventoryComponent,
    render::items::ItemTextures,
    sets::ClientSet,
    ui::{
        theme::{
            SLOT_BG_COLOR, SLOT_COUNT_FONT_SIZE, SLOT_ICON_MARGIN, SLOT_SIZE,
        },
        widgets,
    },
};

/// A UI slot showing slot `index` of the `InventoryComponent` on `source`.
#[derive(Debug, Component)]
#[relationship(relationship_target = SlotViews)]
pub struct SlotView {
    #[relationship]
    pub source: Entity,
    pub index: usize,
}

/// On an inventory entity: every UI slot currently showing it. Maintained by
/// Bevy from the `SlotView`s.
#[derive(Debug, Component)]
#[relationship_target(relationship = SlotView)]
pub struct SlotViews(Vec<Entity>);

/// Stacks shown by `SlotView`s that point at this entity, for slots that
/// don't belong to a local inventory (e.g. a server menu's slots).
/// `SlotView`s can point at either this or an `InventoryComponent`.
#[derive(Debug, Component, Default, PartialEq, Eq)]
pub struct SlotStacks(pub Vec<Option<ItemStack>>);

/// Item icon, child of a `SlotView`.
#[derive(Debug, Component)]
pub struct SlotIcon;

/// Stack count text, child of a `SlotView`.
#[derive(Debug, Component)]
pub struct SlotCount;

/// A slot showing slot `index` of `source`'s inventory.
pub fn slot(source: Entity, index: usize) -> impl Bundle {
    (
        SlotView { source, index },
        Node { width: px(SLOT_SIZE), height: px(SLOT_SIZE), ..default() },
        BackgroundColor(SLOT_BG_COLOR),
        Outline::new(px(3), Val::ZERO, Color::NONE),
        children![icon(), count()],
    )
}

/// Slots `slots` of `source`'s inventory, `columns` per row, in reading
/// order.
pub fn slot_grid(
    source: Entity,
    slots: Range<usize>,
    columns: usize,
) -> impl Bundle {
    let rows = slots.clone().step_by(columns).map(move |start| {
        let end = (start + columns).min(slots.end);
        (
            widgets::row(),
            Children::spawn(SpawnIter(
                (start..end).map(move |i| slot(source, i)),
            )),
        )
    });
    (widgets::column(), Children::spawn(SpawnIter(rows)))
}

/// Item image drawn on top of the slot's background. Hidden while the slot
/// is empty, since an `ImageNode` with no image renders as a white square.
fn icon() -> impl Bundle {
    (
        SlotIcon,
        Node {
            flex_grow: 1.0,
            margin: UiRect::all(px(SLOT_ICON_MARGIN)),
            ..default()
        },
        ImageNode::default(),
        Visibility::Hidden,
    )
}

fn count() -> impl Bundle {
    (
        SlotCount,
        Node {
            position_type: PositionType::Absolute,
            right: px(3),
            bottom: px(1),
            ..default()
        },
        Text::default(),
        TextFont { font_size: FontSize::Px(SLOT_COUNT_FONT_SIZE), ..default() },
        TextColor(Color::WHITE),
        TextShadow::default().color = Srgba::new(0.0, 0.0, 0.0, 0.0).into(),
        Visibility::Hidden,
    )
}

pub struct SlotsPlugin;

type IconQuery<'w, 's> = Query<
    'w,
    's,
    (&'static mut ImageNode, &'static mut Visibility),
    (With<SlotIcon>, Without<SlotCount>),
>;

type CountQuery<'w, 's> = Query<
    'w,
    's,
    (&'static mut Text, &'static mut Visibility),
    (With<SlotCount>, Without<SlotIcon>),
>;

impl SlotsPlugin {
    /// Redraws the slot views whose inventory changed, and the new ones.
    #[allow(clippy::type_complexity)]
    pub fn refresh_slot_views(
        sources_views: Query<(
            Option<Ref<InventoryComponent>>,
            Option<Ref<SlotStacks>>,
            &SlotViews,
        )>,
        new_views: Query<Entity, Added<SlotView>>,
        views: Query<(&SlotView, &Children)>,
        sources: Query<(Option<&InventoryComponent>, Option<&SlotStacks>)>,
        mut icons: IconQuery,
        mut counts: CountQuery,
        textures: Res<ItemTextures>,
    ) {
        let mut stale: Vec<Entity> = new_views.iter().collect();
        for (inventory, stacks, slot_views) in &sources_views {
            let changed = inventory.is_some_and(|i| i.is_changed())
                || stacks.is_some_and(|s| s.is_changed());
            if changed || textures.is_changed() {
                stale.extend(slot_views.iter());
            }
        }

        for view in stale {
            let Ok((view, children)) = views.get(view) else { continue };
            let stack = match sources.get(view.source) {
                Ok((Some(inventory), _)) => inventory.get(view.index),
                Ok((None, Some(stacks))) => {
                    stacks.0.get(view.index).and_then(Option::as_ref)
                }
                _ => continue,
            };
            for child in children.iter() {
                if let Ok((image, visibility)) = icons.get_mut(child) {
                    Self::update_icon(stack, image, visibility, &textures);
                } else if let Ok((text, visibility)) = counts.get_mut(child) {
                    Self::update_count(stack, text, visibility);
                }
            }
        }
    }

    fn update_icon(
        stack: Option<&ItemStack>,
        mut image: Mut<ImageNode>,
        mut visibility: Mut<Visibility>,
        textures: &ItemTextures,
    ) {
        match stack {
            Some(stack) => {
                let handle = textures.get(stack.id());
                if image.image != handle {
                    image.image = handle;
                }
                *visibility = Visibility::Inherited;
            }
            None => *visibility = Visibility::Hidden,
        }
    }

    fn update_count(
        stack: Option<&ItemStack>,
        mut text: Mut<Text>,
        mut visibility: Mut<Visibility>,
    ) {
        // A single item doesn't need a number.
        match stack.map(|stack| stack.count().get()) {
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

impl Plugin for SlotsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, Self::refresh_slot_views.in_set(ClientSet::Ui));
    }
}
