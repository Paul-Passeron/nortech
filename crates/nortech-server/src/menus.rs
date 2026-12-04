use nortech_core::{
    BlockPos,
    entities::BlockCtx,
    menu::{MenuId, MenuView},
    player::PlayerId,
    protocol::{MenuClosedMsg, MenuUpdateMsg},
};

use crate::{Server, Target};

/// A menu the server has open for a player, on the block entity at `pos`.
pub struct OpenMenu {
    pub player: PlayerId,
    pub pos: BlockPos,
    /// The view last sent to the player, to only send it again when it
    /// changes.
    pub view: MenuView,
}

impl Server {
    /// Opens a menu on the block entity at `pos` for `player`, replacing the
    /// one they had open (the client does the same on `OpenMenu`). The caller
    /// sends the `OpenMenu`.
    pub(crate) fn open_menu(
        &mut self,
        player: PlayerId,
        pos: BlockPos,
        view: MenuView,
    ) -> MenuId {
        self.close_menus_of(player);

        let menu = self.next_menu_id;
        self.next_menu_id = menu.next();

        self.menus.insert(menu, OpenMenu { player, pos, view });
        self.player_menus.entry(player).or_default().insert(menu);
        self.menus_by_pos.entry(pos).or_default().insert(menu);
        menu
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
        if let Some(menus) = self.menus_by_pos.get_mut(&open.pos) {
            menus.remove(&menu);
            if menus.is_empty() {
                self.menus_by_pos.remove(&open.pos);
            }
        }
        if notify && let Some(player) = self.players.get(&open.player) {
            self.send(Target::Client(player.client), MenuClosedMsg { menu });
        }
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

    /// Sends each open menu's new view to its player if it changed, and
    /// closes the menus whose block entity is gone.
    pub(crate) fn update_menus(&mut self) {
        let mut gone = Vec::new();
        for (&menu, open) in &mut self.menus {
            let Some(view) = self
                .world
                .mut_entity_at_and_world(open.pos)
                .and_then(|(world, entity)| {
                    entity.on_use(
                        &mut BlockCtx::new(
                            open.pos,
                            world,
                            &self.registries,
                            &mut self.cmds,
                        ),
                        open.player,
                    )
                })
            else {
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
}
