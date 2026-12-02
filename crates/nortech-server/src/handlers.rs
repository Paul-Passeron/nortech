use glam::Vec3;
use nortech_core::{
    BlockId, BlockPos,
    aabb::Aabb,
    player::player_aabb_from_eye_position,
    protocol::{
        BreakBlockMsg, ClientMsg, HelloMsg, PlaceBlockMsg, PlayerMoveMsg,
        WelcomeMsg, transport::ConnectionError,
    },
};

use crate::{
    Server, Target,
    clients::{ClientId, ClientPhase},
};

impl Server {
    fn handle_hello(&mut self, client: ClientId, hello: HelloMsg) {
        let player_id = self.add_player(client, hello.name);
        let cs = self.clients.get_mut(&client).unwrap();
        cs.phase = ClientPhase::Playing(player_id);
        let player_state = self.player_state(player_id);
        let spawn = player_state.pos;
        self.send(
            Target::Client(client),
            WelcomeMsg {
                player_id,
                spawn,
                registries: self.registries.clone(),
                inventory: player_state.inventory.clone(),
            },
        );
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
            let new_block_aabb =
                Aabb::new(pos.as_vec3(), pos.as_vec3() + Vec3::ONE);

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

    fn handle_break_block(
        &mut self,
        client: ClientId,
        break_block: BreakBlockMsg,
    ) {
        let broken = self.handle_break_block_impl(client, break_block);
        self.finish_edit(
            client,
            break_block.id,
            break_block.pos,
            broken.then_some(BlockId::AIR),
        );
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
        self.finish_edit(client, place_block.id, place_block.pos, placed);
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
            ClientMsg::BreakBlock(break_block_msg) => {
                self.handle_break_block(client, break_block_msg);
            }
            ClientMsg::PlaceBlock(place_block_msg) => {
                self.handle_place_block(client, place_block_msg);
            }
            ClientMsg::Bye(_) => self.handle_bye(client),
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
                        ConnectionError::Io(error) => {
                            eprintln!("Io error: {error:?}");
                            // TODO: Should we break on all errors ?
                        }
                        ConnectionError::Serialize(error_kind)
                        | ConnectionError::Deserialize(error_kind) => {
                            eprintln!("Serde error: {error_kind:?}");
                            // TODO: Should we break on all errors ?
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
}
