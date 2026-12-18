use glam::Vec3;
use nortech_core::{
    BlockId, BlockPos, crafting,
    entities::{BlockCtx, WorldCmd},
    inventory::{ExtractResponse, Inventory},
    items::{ItemStack, dropped::DroppedItem},
    menu::{ClickButton, SlotRef},
    mods::HookCtx,
    player::{HOTBAR_COUNT, PlayerId, player_aabb_from_eye_position},
    protocol::{
        AbortBreakingMsg, BreakBlockMsg, ClientMsg, CloseMenuMsg, DropItemMsg,
        HeldSyncMsg, HelloMsg, InventoryClickMsg, InventorySyncMsg,
        MenuClickMsg, OpenMenuMsg, PlaceBlockMsg, PlayerConnectedMsg,
        PlayerMoveMsg, PlayerMovedMsg, SelectSlotMsg, StartBreakingMsg,
        ToggleInventoryMsg, UseBlockMsg, WelcomeMsg,
        transport::ConnectionError,
    },
    registry::Registries,
};

use crate::{
    Server, Target,
    breaking::Breaking,
    clients::{ClientId, ClientPhase},
    menus::MenuSource,
    world::ServerWorld,
};

impl Server {
    fn handle_hello(&mut self, client: ClientId, hello: HelloMsg) {
        let player_id = self.add_player(client, hello.name.clone());
        let cs = self.clients.get_mut(&client).unwrap();
        cs.phase = ClientPhase::Playing(player_id);
        let player_state = self.player_state(player_id);
        let spawn = player_state.pos;

        self.send(
            Target::Client(client),
            WelcomeMsg {
                player_id,
                spawn,
                registries: Box::new(self.registries.clone()),
                inventory: player_state.inventory.clone(),
                players: self.player_infos_for(player_id),
            },
        );
        let position = nortech_core::player::PlayerPosition {
            position: spawn,
            yaw: 0.0,
            pitch: 0.0,
        };
        self.send(
            Target::AllExcept(client),
            PlayerConnectedMsg {
                player: player_id,
                name: hello.name.clone(),
                position,
            },
        );
        let mut ctx =
            HookCtx::new(&self.world.world(), &self.registries, &mut self.cmds);
        for the_mod in &mut self.mods {
            the_mod.on_player_connected(
                player_id,
                hello.name.clone(),
                position,
                &mut ctx,
            );
        }
    }

    fn handle_player_move(
        &mut self,
        client: ClientId,
        player_move: PlayerMoveMsg,
    ) {
        let Some(id) = self.player_of_client(client) else {
            return;
        };

        // TODO: validate player_move
        let state = self.players.get_mut(&id).unwrap();
        state.pos = player_move.pos;
        state.pitch = player_move.pitch;
        state.yaw = player_move.yaw;

        let player_chunk = BlockPos::from(state.pos).chunk();

        self.send(
            Target::HasChunk(player_chunk),
            PlayerMovedMsg {
                player: id,
                id: player_move.id,
                translation: player_move.pos,
                yaw: player_move.yaw,
                pitch: player_move.pitch,
            },
        );
    }

    pub fn check_break_place(
        &self,
        pos: BlockPos,
        client: ClientId,
        wants_to_break: bool,
    ) -> bool {
        if std::env::var("DISALLOW_PLACE_BREAK").is_ok() {
            return false;
        }
        let chunk_pos = pos.chunk();

        if !self.world.is_loaded(chunk_pos) {
            // Can't break a block in an unloaded chunk !
            return false;
        }

        let Some(player) = self.player_of_client(client) else {
            // Clients that have no players cannot place blocks
            return false;
        };

        let player_pos = self.player_state(player).pos;
        let block_center = pos.as_vec3() + Vec3::splat(0.5);
        if player_pos.distance(block_center) > self.max_player_reach {
            // The player couldn't reach the block
            return false;
        }

        if !self.allow_collision_placing && !wants_to_break {
            let new_block_aabb = pos.aabb_for_placing();

            for player in self.players() {
                let pos = self.player_state(player).pos;
                let bb = player_aabb_from_eye_position(pos);
                if bb.intersects(&new_block_aabb) {
                    return false;
                }
            }
        }

        true
    }

    fn handle_break_block_impl(
        &self,
        client: ClientId,
        break_block: BreakBlockMsg,
    ) -> bool {
        if !self.check_break_place(break_block.pos, client, true) {
            return false;
        }
        // TODO: How to handle who can break which block with what: tools +
        // permissions, etc...

        true
    }

    /// Checks the placement and, if accepted, uses up one item of the slot.
    /// Returns the placed block.
    fn handle_place_block_impl(
        &mut self,
        client: ClientId,
        place_block: PlaceBlockMsg,
    ) -> Option<BlockId> {
        let PlaceBlockMsg { pos, slot, .. } = place_block;
        if !self.check_break_place(pos, client, false) {
            return None;
        }

        if self.world.get_block_or_air(pos) != BlockId::AIR {
            // Can't replace a block by another one
            return None;
        }

        let player = self.player_of_client(client)?;
        let block = self.block_of_slot(player, slot)?;
        if block == BlockId::AIR {
            // Can't place AIR anyway, use break block instead
            return None;
        }

        // Can't fail: `block_of_slot` found an item in this slot.
        let inventory = &mut self.players.get_mut(&player).unwrap().inventory;
        inventory.extract(slot, 1).ok()?.removed?;

        Some(block)
    }

    fn handle_place_block(
        &mut self,
        client: ClientId,
        place_block: PlaceBlockMsg,
    ) {
        let placed = self.handle_place_block_impl(client, place_block);
        self.finish_edit(
            client,
            place_block.id,
            place_block.pos,
            placed,
            false,
        );
    }

    fn handle_use_block(&mut self, client: ClientId, use_block: UseBlockMsg) {
        let Some(player) = self.player_of_client(client) else {
            return;
        };

        let state = self.player_state(player);

        let block_center = use_block.pos.as_vec3() + Vec3::ONE / 2.0;
        let dist = state.pos.distance(block_center);
        if dist > self.max_player_reach {
            return;
        }

        let Some((world, entity)) =
            self.world.mut_entity_at_and_world(use_block.pos)
        else {
            return;
        };

        let Some(view) = entity.on_use(
            &mut BlockCtx::new(
                use_block.pos,
                world,
                &self.registries,
                &mut self.cmds,
            ),
            player,
        ) else {
            return;
        };

        let menu = self.open_entity_menu(player, use_block.pos, view.clone());
        self.send(Target::Client(client), OpenMenuMsg { menu, view });
    }

    fn handle_menu_click(&mut self, client: ClientId, click: MenuClickMsg) {
        let Some(menu) = self.menus.get(&click.menu) else {
            return;
        };
        if self.client_of_player(menu.player) != client {
            return;
        }
        let (player, src) = (menu.player, menu.src);

        match click.slot {
            SlotRef::Menu(slot) => {
                let Some(state) = self.players.get_mut(&player) else {
                    return;
                };
                let previous_held = state.held.clone();

                match src {
                    MenuSource::Block(pos) => Self::handle_entity_menu_click(
                        click,
                        slot,
                        &mut state.held,
                        pos,
                        &mut self.world,
                        &self.registries,
                        &mut self.cmds,
                    ),
                    MenuSource::Player => Self::handle_player_menu_click(
                        click,
                        slot,
                        &mut state.held,
                        &self.registries,
                        &mut state.crafting_inventory,
                    ),
                }

                let new_held = state.held.clone();
                if previous_held != new_held {
                    self.send(
                        Target::Client(client),
                        HeldSyncMsg { held: new_held },
                    );
                }
            }
            SlotRef::Player(slot) => {
                self.click_player_slot(client, player, slot, click.button);
            }
        }
    }

    fn handle_entity_menu_click(
        click: MenuClickMsg,
        slot: u16,
        held: &mut Option<ItemStack>,
        pos: BlockPos,
        world: &mut ServerWorld,
        registries: &Registries,
        cmds: &mut Vec<WorldCmd>,
    ) {
        let Some((world, entity)) = world.mut_entity_at_and_world(pos) else {
            return;
        };
        entity.on_menu_click(
            &mut BlockCtx::new(pos, world, registries, cmds),
            slot,
            click.button,
            held,
        );
    }

    fn handle_player_menu_click(
        click: MenuClickMsg,
        slot: u16,
        held: &mut Option<ItemStack>,
        registries: &Registries,
        crafting_inventory: &mut Inventory,
    ) {
        crafting::on_menu_click(
            crafting_inventory,
            2,
            2,
            registries,
            slot,
            click.button,
            held,
        );
    }

    fn handle_inventory_click(
        &mut self,
        client: ClientId,
        click: InventoryClickMsg,
    ) {
        let Some(player) = self.player_of_client(client) else {
            return;
        };
        self.click_player_slot(client, player, click.slot, click.button);
    }

    fn click_player_slot(
        &mut self,
        client: ClientId,
        player: PlayerId,
        slot: u16,
        button: ClickButton,
    ) {
        let Some(state) = self.players.get_mut(&player) else { return };
        let previous_held = state.held.clone();
        let Ok(res) = state.inventory.click_slot(
            slot.into(),
            button,
            state.held.clone(),
            &self.registries.items,
        ) else {
            return;
        };
        state.held = res.held;
        let inventory = state.inventory.clone();
        let new_held = state.held.clone();
        if previous_held != new_held {
            self.send(Target::Client(client), HeldSyncMsg { held: new_held });
        }
        self.send(Target::Client(client), InventorySyncMsg { inventory });
    }

    fn handle_close_menu(&mut self, client: ClientId, close: CloseMenuMsg) {
        let Some(player) = self.player_of_client(client) else {
            return;
        };
        // Only the menu's own player may close it.
        if self.menus.get(&close.menu).is_none_or(|open| open.player != player)
        {
            return;
        }
        self.close_menu(close.menu, false);
    }

    fn handle_connecting(&mut self, client: ClientId, msg: ClientMsg) {
        if let ClientMsg::Hello(hello_msg) = msg {
            self.handle_hello(client, hello_msg);
        }
    }

    fn handle_playing(&mut self, client: ClientId, msg: ClientMsg) {
        match msg {
            ClientMsg::Hello(_) => (),
            ClientMsg::PlayerMove(player_move_msg) => {
                self.handle_player_move(client, player_move_msg);
            }
            ClientMsg::PlaceBlock(place_block_msg) => {
                self.handle_place_block(client, place_block_msg);
            }
            ClientMsg::UseBlock(use_block_msg) => {
                self.handle_use_block(client, use_block_msg);
            }
            ClientMsg::MenuClick(menu_click_msg) => {
                self.handle_menu_click(client, menu_click_msg);
            }
            ClientMsg::InventoryClick(inventory_click_msg) => {
                self.handle_inventory_click(client, inventory_click_msg);
            }
            ClientMsg::CloseMenu(close_menu_msg) => {
                self.handle_close_menu(client, close_menu_msg);
            }
            ClientMsg::Bye(_) => self.handle_bye(client),
            ClientMsg::DropItem(drop_item) => {
                self.handle_drop_item(client, drop_item);
            }
            ClientMsg::ToggleInventory(toggle_inventory) => {
                self.handle_toggle_inventory(client, toggle_inventory);
            }
            ClientMsg::BreakBlock(break_block_msg) => {
                self.handle_break_block(client, break_block_msg);
            }
            ClientMsg::StartBreaking(start_breaking) => {
                self.handle_start_breaking(client, start_breaking);
            }
            ClientMsg::AbortBreaking(abort_breaking) => {
                self.handle_abort_breaking(client, abort_breaking);
            }
            ClientMsg::SelectSlot(select_slot) => {
                self.handle_select_slot(client, select_slot);
            }
        }
    }

    pub fn handle_drop_item(
        &mut self,
        client: ClientId,
        drop_item: DropItemMsg,
    ) {
        let Some(player) = self.player_of_client(client) else {
            return;
        };
        let state = self.player_state(player);
        let pos = state.pos;
        let yaw = state.yaw;
        let pitch = state.pitch;

        let Ok(ExtractResponse { removed: Some(removed) }) = self
            .players
            .get_mut(&player)
            .unwrap()
            .inventory
            .extract(drop_item.slot as usize, drop_item.amount.get())
        else {
            return;
        };

        let dropped_item =
            DroppedItem::new_with_default_velocity(removed, pos, yaw, pitch)
                .with_thrown_delay();
        let id = self.world.add_dropped_item(dropped_item);

        self.send(
            Target::Client(client),
            InventorySyncMsg {
                inventory: self.player_state(player).inventory.clone(),
            },
        );
        self.announce_dropped_item(id);
    }

    fn handle_toggle_inventory(
        &mut self,
        client: ClientId,
        _toggle_inventory: ToggleInventoryMsg,
    ) {
        let Some(player) = self.player_of_client(client) else {
            return;
        };

        let has_inventory =
            self.player_menus.get(&player).is_some_and(|menus| {
                menus
                    .iter()
                    .any(|menu| self.menus[menu].src == MenuSource::Player)
            });

        let menus = self.player_menus.get(&player).cloned().unwrap_or_default();

        if !has_inventory && !menus.is_empty() {
            return;
        }

        if has_inventory {
            for menu in menus {
                self.close_menu(menu, true);
            }
        } else {
            let view = Self::update_player_menu(
                player,
                &self.registries,
                &self.players[&player].crafting_inventory,
            );
            let menu = self.open_player_menu(player, view.clone());
            self.send(Target::Client(client), OpenMenuMsg { menu, view });
        }
    }

    fn handle_bye(&mut self, client: ClientId) {
        self.disconnect_client(client);
    }

    pub fn handle(&mut self, client: ClientId, msg: ClientMsg) {
        match self.client_state(client).phase {
            ClientPhase::Connecting => self.handle_connecting(client, msg),
            ClientPhase::Playing(_) => self.handle_playing(client, msg),
            ClientPhase::Disconnected => (),
        }
    }

    pub fn handle_messages(&mut self) {
        let mut incoming = vec![];
        let mut disconnect = vec![];
        for (client, connection) in &mut self.connections {
            'inner: loop {
                let recv = connection.try_recv();
                match recv {
                    Ok(Some(msg)) => {
                        incoming.push((*client, msg));
                    }
                    Ok(None) => break 'inner,
                    Err(err) => match err {
                        ConnectionError::Disconnected => {
                            disconnect.push(*client);
                            break 'inner;
                        }
                        // The stream can't be read past that message.
                        ConnectionError::MessageTooLarge { .. } => {
                            eprintln!("Disconnecting {client:?}: {err}");
                            disconnect.push(*client);
                            break 'inner;
                        }
                        ConnectionError::Io(error) => {
                            eprintln!("Io error: {error:?}");
                        }
                        ConnectionError::Serialize(error_kind)
                        | ConnectionError::Deserialize(error_kind) => {
                            eprintln!("Serde error: {error_kind:?}");
                        }
                    },
                }
            }
        }
        for (client, msg) in incoming {
            self.handle(client, msg);
        }
        for client in disconnect {
            self.disconnect_client(client);
        }
    }

    fn handle_break_block(
        &mut self,
        client: ClientId,
        break_block: BreakBlockMsg,
    ) {
        let player = self.player_of_client(client);
        if let Some(player) = player {
            // The hand may have changed since the last tick.
            self.reset_breaking_on_tool_change(player);
        }
        let breaking =
            player.and_then(|p| self.player_state(p).breaking.clone());
        let broken = breaking
            .as_ref()
            .is_some_and(|b| self.can_break(b, break_block.pos))
            && self.handle_break_block_impl(client, break_block);

        let drop = broken
            && breaking
                .as_ref()
                .is_some_and(|b| self.should_drop(b, break_block.pos));
        if broken
            && let Some(state) = player.and_then(|p| self.players.get_mut(&p))
        {
            state.breaking = None;
        }

        self.finish_edit(
            client,
            break_block.id,
            break_block.pos,
            broken.then_some(BlockId::AIR),
            drop,
        );
    }

    fn handle_start_breaking(
        &mut self,
        client: ClientId,
        start_breaking: StartBreakingMsg,
    ) {
        let Some(player) = self.player_of_client(client) else { return };
        if self.hardness_at(start_breaking.pos).is_none() {
            return;
        }
        let item = self.held_item(player).cloned();
        let Some(state) = self.players.get_mut(&player) else { return };
        state.breaking = Some(Breaking::new(
            start_breaking.pos,
            item,
            &self.registries.items,
        ));
    }

    fn handle_abort_breaking(
        &mut self,
        client: ClientId,
        _abort_breaking: AbortBreakingMsg,
    ) {
        let Some(player) = self.player_of_client(client) else { return };
        let Some(state) = self.players.get_mut(&player) else { return };
        state.breaking = None;
    }

    fn handle_select_slot(&mut self, client: ClientId, select: SelectSlotMsg) {
        let Some(player) = self.player_of_client(client) else { return };
        if select.slot >= HOTBAR_COUNT as usize {
            return;
        }
        let Some(state) = self.players.get_mut(&player) else { return };
        state.selected_slot = select.slot;
        self.reset_breaking_on_tool_change(player);
    }
}
