//! Generic display of a server menu (`MenuView`): furnaces, chests, ... all
//! go through here, with no per-menu client code.
//!
//! Input: the `ServerMenu` resource. Inserting it opens the menu, changing it
//! updates what is shown, and the menu closes like any other (`Menu::None`).

use bevy::{ecs::hierarchy::ChildSpawnerCommands, prelude::*};
use nortech_core::{
    menu::{ClickButton, MenuElement, MenuId, MenuView, SlotRef},
    player::{HOTBAR_COUNT, INVENTORY_CAPACITY},
    protocol::{CloseMenuMsg, InventoryClickMsg, MenuClickMsg},
};

use crate::{
    logging::Logger,
    menus::Menu,
    net::ClientConnectionRes,
    player::Player,
    sets::ClientSet,
    ui::{
        slots::{SlotStacks, SlotView, SlotsPlugin, slot_grid},
        theme::{
            MENU_TITLE_FONT_SIZE, PANEL_BG_COLOR, PANEL_PADDING,
            PROGRESS_BG_COLOR, PROGRESS_FILL_COLOR, PROGRESS_HEIGHT,
            PROGRESS_WIDTH, SLOT_GAP,
        },
        widgets::{self, menu_root},
    },
};

/// The server menu to show, as last sent by the server (`OpenMenu`,
/// `MenuUpdate`).
#[derive(Debug, Resource)]
pub struct ServerMenu {
    pub id: MenuId,
    pub view: MenuView,
}

/// On the slot grid of a `MenuElement::Slots`: its `SlotRef::group`. A click
/// on one of its `SlotView`s is `SlotRef { group, slot: view.index }`.
#[derive(Debug, Component, Clone, Copy)]
pub struct MenuSlotGroup(pub(crate) u16);

/// Root of the displayed menu. Remembers what it was built from, so that an
/// update with the same layout only patches values instead of respawning.
#[derive(Debug, Component)]
struct MenuViewRoot {
    id: MenuId,
    view: MenuView,
    /// Grid entity of each `Slots` element, in `SlotRef::group` order.
    groups: Vec<Entity>,
    /// Fill entity of each `Progress` element, in reading order.
    fills: Vec<Entity>,
    /// Text entity of each `Label` element, in reading order.
    labels: Vec<Entity>,
}

pub struct MenuViewPlugin;

impl MenuViewPlugin {
    fn open_on_insert(mut next: ResMut<NextState<Menu>>) {
        next.set(Menu::Server);
    }

    /// Still having the `ServerMenu` here means the player closed it (the
    /// server closing it removes it first), so tell the server.
    fn forget_on_exit(
        mut commands: Commands,
        menu: Option<Res<ServerMenu>>,
        mut connection: ResMut<ClientConnectionRes>,
        logger: Res<Logger>,
    ) {
        let Some(menu) = menu else {
            return;
        };
        if let Err(err) =
            connection.send(CloseMenuMsg { menu: menu.id }, &logger)
        {
            eprintln!("failed to send CloseMenu: {err:?}");
        }
        commands.remove_resource::<ServerMenu>();
    }

    /// Sends a click on a slot to the server, which decides what it does:
    /// a `MenuClick` in a server menu (its slots or the player's inventory
    /// below them), an `InventoryClick` in the inventory menu.
    #[allow(clippy::too_many_arguments)]
    fn send_slot_click(
        mut click: On<PointerClick>,
        views: Query<&SlotView>,
        groups: Query<&MenuSlotGroup>,
        players: Query<(), With<Player>>,
        state: Res<State<Menu>>,
        menu: Option<Res<ServerMenu>>,
        mut connection: ResMut<ClientConnectionRes>,
        logger: Res<Logger>,
    ) {
        let Ok(view) = views.get(click.entity) else {
            return;
        };
        click.propagate(false);
        let button = match click.button {
            PointerButton::Primary => ClickButton::Primary,
            PointerButton::Secondary => ClickButton::Secondary,
            PointerButton::Middle => return,
        };
        let Ok(index) = u16::try_from(view.index) else {
            return;
        };

        if *state.get() == Menu::Inventory {
            if players.contains(view.source) {
                let msg = InventoryClickMsg { slot: index, button };
                if let Err(err) = connection.send(msg, &logger) {
                    logger.error(format!(
                        "failed to send InventoryClick: {err:?}"
                    ));
                }
            }
            return;
        }

        // Fine, this is a server menu
        let Some(menu) = menu else { return };
        let slot = if let Ok(group) = groups.get(view.source) {
            SlotRef::Menu(group.0 + index)
        } else if players.contains(view.source) {
            SlotRef::Player(index)
        } else {
            return;
        };
        let msg = MenuClickMsg { menu: menu.id, slot, button };
        if let Err(err) = connection.send(msg, &logger) {
            logger.error(format!("failed to send MenuClick: {err:?}"));
        }
    }

    /// Spawns the menu, or brings the one on screen up to date with
    /// `ServerMenu`.
    #[allow(clippy::too_many_arguments)]
    fn sync(
        mut commands: Commands,
        menu: Option<Res<ServerMenu>>,
        mut root: Query<(Entity, &mut MenuViewRoot)>,
        mut stacks: Query<&mut SlotStacks>,
        mut nodes: Query<&mut Node>,
        mut texts: Query<&mut Text>,
        player: Single<Entity, With<Player>>,
        mut next: ResMut<NextState<Menu>>,
    ) {
        let Some(menu) = menu else {
            // Closed by the server.
            next.set(Menu::None);
            return;
        };
        let current = root.single_mut().ok();
        if !menu.is_changed() && current.is_some() {
            return;
        }

        match current {
            Some((_, mut built))
                if built.id == menu.id
                    && same_layout(
                        &built.view.elements,
                        &menu.view.elements,
                    ) =>
            {
                patch(&menu.view, &built, &mut stacks, &mut nodes, &mut texts);
                built.view = menu.view.clone();
            }
            current => {
                if let Some((entity, _)) = current {
                    commands.entity(entity).despawn();
                }
                spawn(&mut commands, &menu, *player);
            }
        }
    }
}

impl Plugin for MenuViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                Self::open_on_insert.run_if(resource_added::<ServerMenu>),
                Self::sync
                    .run_if(in_state(Menu::Server))
                    .before(SlotsPlugin::refresh_slot_views),
            )
                .chain()
                .in_set(ClientSet::Ui),
        )
        .add_systems(OnExit(Menu::Server), Self::forget_on_exit)
        .add_observer(Self::send_slot_click);
    }
}

/// Whether `b` can be shown by patching the values of a tree built for `a`:
/// same elements, same slot counts. Only stacks, progress values and maxima,
/// and label texts may differ.
fn same_layout(a: &[MenuElement], b: &[MenuElement]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|pair| match pair {
            (
                MenuElement::Slots { colums: c1, first: f1, stacks: s1 },
                MenuElement::Slots { colums: c2, first: f2, stacks: s2 },
            ) => c1 == c2 && f1 == f2 && s1.len() == s2.len(),
            (
                MenuElement::Progress { kind: k1, .. },
                MenuElement::Progress { kind: k2, .. },
            ) => k1 == k2,
            (MenuElement::Label(_), MenuElement::Label(_)) => true,
            (MenuElement::Row(r1), MenuElement::Row(r2))
            | (MenuElement::Col(r1), MenuElement::Col(r2)) => {
                same_layout(r1, r2)
            }
            _ => false,
        })
}

fn walk<'a>(
    elements: &'a [MenuElement],
    on_slots: &mut impl FnMut(&'a MenuElement),
    on_progress: &mut impl FnMut(&'a MenuElement),
    on_label: &mut impl FnMut(&'a MenuElement),
) {
    for element in elements {
        match element {
            MenuElement::Slots { .. } => on_slots(element),
            MenuElement::Progress { .. } => on_progress(element),
            MenuElement::Label(_) => on_label(element),
            MenuElement::Row(children) | MenuElement::Col(children) => {
                walk(children, on_slots, on_progress, on_label);
            }
        }
    }
}

/// Writes the stacks, progress values and label texts of `view` into the tree
/// of `built`, which has the same layout.
fn patch(
    view: &MenuView,
    built: &MenuViewRoot,
    stacks: &mut Query<&mut SlotStacks>,
    nodes: &mut Query<&mut Node>,
    texts: &mut Query<&mut Text>,
) {
    let mut groups = built.groups.iter();
    let mut fills = built.fills.iter();
    let mut labels = built.labels.iter();
    walk(
        &view.elements,
        &mut |element| {
            let (MenuElement::Slots { stacks: new, .. }, Some(&grid)) =
                (element, groups.next())
            else {
                return;
            };
            if let Ok(mut old) = stacks.get_mut(grid) {
                // Only touch it when it differs, so slots aren't redrawn
                // every tick.
                if old.0 != *new {
                    old.0.clone_from(new);
                }
            }
        },
        &mut |element| {
            let (MenuElement::Progress { value, max, .. }, Some(&fill)) =
                (element, fills.next())
            else {
                return;
            };
            if let Ok(mut node) = nodes.get_mut(fill) {
                let width = progress_width(*value, *max);
                if node.width != width {
                    node.width = width;
                }
            }
        },
        &mut |element| {
            let (MenuElement::Label(new), Some(&label)) =
                (element, labels.next())
            else {
                return;
            };
            if let Ok(mut text) = texts.get_mut(label)
                && text.0 != *new
            {
                text.0.clone_from(new);
            }
        },
    );
}

fn spawn(commands: &mut Commands, menu: &ServerMenu, player: Entity) {
    let mut groups = Vec::new();
    let mut fills = Vec::new();
    let mut labels = Vec::new();
    let width = HOTBAR_COUNT as usize;

    let mut root = commands.spawn((
        Name::new("Server menu"),
        DespawnOnExit(Menu::Server),
        menu_root(),
    ));
    root.with_children(|root| {
        root.spawn(panel()).with_children(|panel| {
            panel.spawn((
                Text::new(menu.view.title.clone()),
                TextFont {
                    font_size: FontSize::Px(MENU_TITLE_FONT_SIZE),
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
            spawn_elements(
                panel,
                &menu.view.elements,
                &mut groups,
                &mut fills,
                &mut labels,
            );
        });
        // The player's own inventory, below the menu, as in the inventory
        // menu.
        root.spawn(slot_grid(
            player,
            width..INVENTORY_CAPACITY as usize,
            width,
        ));
        root.spawn(slot_grid(player, 0..width, width));
    });
    root.insert(MenuViewRoot {
        id: menu.id,
        view: menu.view.clone(),
        groups,
        fills,
        labels,
    });
}

fn spawn_elements(
    parent: &mut ChildSpawnerCommands<'_>,
    elements: &[MenuElement],
    groups: &mut Vec<Entity>,
    fills: &mut Vec<Entity>,
    labels: &mut Vec<Entity>,
) {
    for element in elements {
        match element {
            MenuElement::Slots { colums, first, stacks } => {
                // The grid is its own slots' source: its `SlotStacks` is
                // what they show.
                let mut grid = parent
                    .spawn((SlotStacks(stacks.clone()), MenuSlotGroup(*first)));
                let id = grid.id();
                let columns = usize::from(*colums).max(1);
                grid.insert(slot_grid(id, 0..stacks.len(), columns));
                groups.push(id);
            }
            MenuElement::Progress { value, max, kind: _ } => {
                // TODO: one look per `ProgressKind`; a bar for now.
                parent
                    .spawn((
                        Node {
                            width: px(PROGRESS_WIDTH),
                            height: px(PROGRESS_HEIGHT),
                            align_self: AlignSelf::Center,
                            ..default()
                        },
                        BackgroundColor(PROGRESS_BG_COLOR),
                    ))
                    .with_children(|bar| {
                        let fill = bar.spawn((
                            Node {
                                width: progress_width(*value, *max),
                                height: percent(100),
                                ..default()
                            },
                            BackgroundColor(PROGRESS_FILL_COLOR),
                        ));
                        fills.push(fill.id());
                    });
            }
            MenuElement::Label(text) => {
                let label = parent
                    .spawn((Text::new(text.clone()), TextColor(Color::WHITE)));
                labels.push(label.id());
            }
            MenuElement::Row(row) => {
                parent.spawn(widgets::row()).with_children(|row_parent| {
                    spawn_elements(row_parent, row, groups, fills, labels);
                });
            }
            MenuElement::Col(col) => {
                parent.spawn(widgets::column()).with_children(|col_parent| {
                    spawn_elements(col_parent, col, groups, fills, labels);
                });
            }
        }
    }
}

fn panel() -> impl Bundle {
    (
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(SLOT_GAP),
            padding: UiRect::all(px(PANEL_PADDING)),
            ..default()
        },
        BackgroundColor(PANEL_BG_COLOR),
    )
}

fn progress_width(value: u16, max: u16) -> Val {
    if max == 0 {
        return percent(0);
    }
    percent(f32::from(value.min(max)) / f32::from(max) * 100.0)
}
