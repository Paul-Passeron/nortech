use nortech_core::{
    BlockPos, crafting,
    entities::{BlockCtx, WorldCmd},
    inventory::Inventory,
    items::dropped::DroppedItem,
    menu::{MenuElement, MenuId, MenuView, ProgressKind},
    player::PlayerId,
    protocol::{MenuClosedMsg, MenuUpdateMsg},
    registry::Registries,
};

use crate::{Server, Target, world::ServerWorld};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MenuSource {
    Block(BlockPos),
    Player,
}

/// A menu the server has open for a player, on the block entity at `pos`.
pub struct OpenMenu {
    pub player: PlayerId,
    pub src: MenuSource,
    /// The view last sent to the player, to only send it again when it
    /// changes.
    pub view: MenuView,
}

impl Server {
    pub(crate) fn open_menu(
        &mut self,
        player: PlayerId,
        src: MenuSource,
        view: MenuView,
    ) -> MenuId {
        self.close_menus_of(player);

        let menu = self.next_menu_id;
        self.next_menu_id = menu.next();

        self.menus.insert(menu, OpenMenu { player, src, view });
        self.player_menus.entry(player).or_default().insert(menu);
        if let MenuSource::Block(pos) = src {
            self.menus_by_pos.entry(pos).or_default().insert(menu);
        }
        menu
    }

    /// Opens a menu on the block entity at `pos` for `player`, replacing the
    /// one they had open (the client does the same on `OpenMenu`). The caller
    /// sends the `OpenMenu`.
    pub(crate) fn open_entity_menu(
        &mut self,
        player: PlayerId,
        pos: BlockPos,
        view: MenuView,
    ) -> MenuId {
        self.open_menu(player, MenuSource::Block(pos), view)
    }

    pub(crate) fn open_player_menu(
        &mut self,
        player: PlayerId,
        view: MenuView,
    ) -> MenuId {
        self.open_menu(player, MenuSource::Player, view)
    }

    /// Forgets `menu`, and tells its player with `MenuClosed` if `notify`
    /// (not when the client is the one that closed it, or is gone).
    pub(crate) fn close_menu(&mut self, menu: MenuId, notify: bool) {
        let Some(open) = self.menus.remove(&menu) else {
            return;
        };
        if let Some(menus) = self.player_menus.get_mut(&open.player) {
            menus.remove(&menu);
            if menus.is_empty() {
                self.player_menus.remove(&open.player);
            }
        }
        if let MenuSource::Block(pos) = open.src
            && let Some(menus) = self.menus_by_pos.get_mut(&pos)
        {
            menus.remove(&menu);
            if menus.is_empty() {
                self.menus_by_pos.remove(&pos);
            }
        } else {
            // Drop crafting inventory contents
            self.drop_crafting_inventory_contents(open.player);
        }
        if notify && let Some(player) = self.players.get(&open.player) {
            self.send(Target::Client(player.client), MenuClosedMsg { menu });
        }
    }

    fn drop_crafting_inventory_contents(&mut self, player: PlayerId) {
        let state = self.player_state(player);

        for slot in 0..state.crafting_inventory.slot_count() - 1 {
            let Some(dropped) =
                self.get_dropped_item_for_player_at_slot(player, slot)
            else {
                continue;
            };
            let id = self.world.add_dropped_item(dropped);
            self.announce_dropped_item(id);
        }

        self.players.get_mut(&player).unwrap().crafting_inventory.clear();
    }

    /// Closes the menus open on the block at `pos`, telling their players:
    /// the block was broken or replaced.
    pub(crate) fn close_menus_at(&mut self, pos: BlockPos) {
        let menus = self.menus_by_pos.get(&pos).cloned().unwrap_or_default();
        for menu in menus {
            self.close_menu(menu, true);
        }
    }

    /// Forgets the menus `player` has open, without telling them (they left,
    /// or are opening another one).
    pub(crate) fn close_menus_of(&mut self, player: PlayerId) {
        let menus = self.player_menus.get(&player).cloned().unwrap_or_default();
        for menu in menus {
            self.close_menu(menu, false);
        }
    }

    fn update_entity_menu(
        pos: BlockPos,
        player: PlayerId,
        world: &mut ServerWorld,
        registries: &Registries,
        cmds: &mut Vec<WorldCmd>,
    ) -> Option<MenuView> {
        world.mut_entity_at_and_world(pos).and_then(|(world, entity)| {
            entity.on_use(
                &mut BlockCtx::new(pos, world, registries, cmds),
                player,
            )
        })
    }

    pub fn update_player_menu(
        _player: PlayerId,
        registries: &Registries,
        crafting_inventory: &Inventory,
    ) -> MenuView {
        let preview =
            crafting::preview(crafting_inventory, 2, 2, &registries.recipes);
        MenuView {
            title: "Player".to_owned(),
            elements: vec![MenuElement::Row(vec![
                MenuElement::Col(vec![
                    MenuElement::Slots {
                        colums: 2,
                        first: 0,
                        stacks: vec![
                            crafting_inventory.get(0).cloned(),
                            crafting_inventory.get(1).cloned(),
                        ],
                    },
                    MenuElement::Slots {
                        colums: 2,
                        first: 2,
                        stacks: vec![
                            crafting_inventory.get(2).cloned(),
                            crafting_inventory.get(3).cloned(),
                        ],
                    },
                ]),
                MenuElement::Progress {
                    value: if preview.is_some() { 1 } else { 0 },
                    max: 1,
                    kind: ProgressKind::Arrow,
                },
                MenuElement::Slots {
                    colums: 1,
                    first: 4,
                    stacks: vec![preview],
                },
            ])],
        }
    }

    /// Sends each open menu's new view to its player if it changed, and
    /// closes the menus whose block entity is gone.
    pub(crate) fn update_menus(&mut self) {
        let mut gone = Vec::new();
        for (&menu, open) in &mut self.menus {
            let Some(view) = (match open.src {
                MenuSource::Block(pos) => Self::update_entity_menu(
                    pos,
                    open.player,
                    &mut self.world,
                    &self.registries,
                    &mut self.cmds,
                ),
                MenuSource::Player => Some(Self::update_player_menu(
                    open.player,
                    &self.registries,
                    &self.players[&open.player].crafting_inventory,
                )),
            }) else {
                gone.push(menu);
                continue;
            };
            if view == open.view {
                continue;
            }
            open.view = view.clone();
            if let Some(player) = self.players.get(&open.player) {
                self.outbox.push((
                    Target::Client(player.client),
                    MenuUpdateMsg { menu, view }.into(),
                ));
            }
        }
        for menu in gone {
            self.close_menu(menu, true);
        }
    }

    fn get_dropped_item_for_player_at_slot(
        &self,
        player: PlayerId,
        slot: usize,
    ) -> Option<DroppedItem> {
        let state = self.player_state(player);
        let stack = state.crafting_inventory.get(slot)?.clone();
        let dropped = DroppedItem::new_with_default_velocity(
            stack,
            state.pos,
            state.yaw,
            state.pitch,
        )
        .with_thrown_delay();
        Some(dropped)
    }
}
