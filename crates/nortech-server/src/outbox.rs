use nortech_core::{
    BlockId, BlockPos,
    items::{ItemMetadata, ItemStack, ItemType},
    protocol::{
        BlockChangedMsg, EditId, EditResultMsg, InventoryUpdateAction,
        InventoryUpdateMsg, ServerMsg, transport::ConnectionError,
    },
};

use crate::{Server, Target, clients::ClientId};

impl Server {
    pub fn send(&mut self, target: Target, msg: impl Into<ServerMsg>) {
        self.outbox.push((target, msg.into()));
    }

    #[allow(unused)]
    fn try_to_add_block_to_player(
        &mut self,
        client: ClientId,
        old_block: BlockId,
        new_block: BlockId,
    ) -> Option<()> {
        if old_block == BlockId::AIR || new_block != BlockId::AIR {
            return None;
        }
        let player = self.player_of_client(client)?;
        let item_id = self.registries.blocks.get_from_id(old_block)?.item?;
        let item_type = ItemType {
            id: item_id,
            metadata: ItemMetadata { stack_size_override: None },
        };
        let item_stack =
            ItemStack { item: item_type, count: 1.try_into().unwrap() };
        let first_slot = self
            .get_first_free_slot_in_client_inventory_accepting(
                &item_stack,
                player,
            )?;
        self.players
            .get_mut(&player)
            .unwrap()
            .inventory
            .insert(&self.registries.items, first_slot, item_stack.clone())
            .ok()?;
        self.send(
            Target::Client(client),
            InventoryUpdateMsg {
                action: InventoryUpdateAction::Insert {
                    slot: first_slot,
                    item_stack,
                },
            },
        );

        Some(())
    }

    /// Finishes the edit `id` of `client` at `pos`: applies `new_block` if the
    /// edit was accepted and tells the other clients that have the chunk,
    /// then answers `client` with what is really at `pos`.
    pub fn finish_edit(
        &mut self,
        client: ClientId,
        id: EditId,
        pos: BlockPos,
        new_block: Option<BlockId>,
        drop: bool,
    ) {
        if let Some(block) = new_block {
            self.set_block(pos, block, drop);
            self.send(
                Target::HasChunkExcept(pos.chunk(), client),
                BlockChangedMsg { pos, block },
            );
        }
        let block = self.world.get_block_or_air(pos);
        self.send(Target::Client(client), EditResultMsg { id, pos, block });
    }

    pub fn change_block(
        &mut self,
        pos: BlockPos,
        block: BlockId,
        drop_previous: bool,
    ) {
        let chunk_pos = pos.chunk();
        let _ = self.set_block(pos, block, drop_previous);
        self.send(Target::HasChunk(chunk_pos), BlockChangedMsg { pos, block });
    }

    pub fn send_msg(&mut self, target: Target, msg: ServerMsg) {
        match target {
            Target::Client(client) => self.send_to_client(msg, client),
            Target::All => {
                let clients = self.playing_clients().collect::<Vec<_>>();
                for client in clients {
                    self.send_to_client(msg.clone(), client);
                }
            }
            Target::HasChunk(chunk_pos) => {
                let clients = self.clients_with_chunk(chunk_pos);
                for client in clients {
                    self.send_to_client(msg.clone(), client);
                }
            }
            Target::HasChunkExcept(chunk_pos, except) => {
                let clients = self.clients_with_chunk(chunk_pos);
                for client in clients.into_iter().filter(|&c| c != except) {
                    self.send_to_client(msg.clone(), client);
                }
            }
            Target::AllExcept(excluded) => {
                let clients = self.clients().collect::<Vec<_>>();
                for client in clients {
                    if client == excluded {
                        continue;
                    }
                    self.send_to_client(msg.clone(), client);
                }
            }
        }
    }

    pub fn send_to_client(&mut self, msg: ServerMsg, client_id: ClientId) {
        // Gone since the message was queued (e.g. a send to it failed
        // earlier in the same `drain_outbox`).
        let Some(connection) = self.connections.get_mut(&client_id) else {
            return;
        };
        let result = connection.send(msg);
        match result {
            Ok(()) => (),
            Err(err) => match err {
                ConnectionError::Disconnected => {
                    self.disconnect_client(client_id);
                }
                ConnectionError::MessageTooLarge { .. } => {
                    eprintln!("Message to {client_id:?} not sent: {err}");
                }
                ConnectionError::Io(error) => {
                    eprintln!("Io error while sending message: {error:?}");
                }
                ConnectionError::Serialize(error_kind)
                | ConnectionError::Deserialize(error_kind) => {
                    eprintln!(
                        "Serde error while sending message: {error_kind:?}"
                    );
                }
            },
        }
    }

    pub fn drain_outbox(&mut self) {
        let outbox = std::mem::take(&mut self.outbox);
        for (target, msg) in outbox {
            self.send_msg(target, msg);
        }
    }
}
