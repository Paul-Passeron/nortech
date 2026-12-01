use nortech_core::{
    BlockId, BlockPos,
    protocol::{
        BlockChangedMsg, EditId, EditResultMsg, ServerMsg,
        transport::ConnectionError,
    },
};

use crate::{Server, Target, clients::ClientId};

impl Server {
    pub fn send(&mut self, target: Target, msg: impl Into<ServerMsg>) {
        self.outbox.push((target, msg.into()));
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
    ) {
        if let Some(block) = new_block {
            self.world.set_block(pos, block);
            self.send(
                Target::HasChunkExcept(pos.chunk(), client),
                BlockChangedMsg { pos, block },
            );
        }
        let block = self.world.get_block_or_air(pos);
        self.send(Target::Client(client), EditResultMsg { id, pos, block });
    }

    pub fn change_block(&mut self, pos: BlockPos, block: BlockId) {
        let chunk_pos = pos.chunk();
        let _ = self.world.set_block(pos, block);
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
        }
    }

    pub fn send_to_client(&mut self, msg: ServerMsg, client_id: ClientId) {
        let result = self.connections.get_mut(&client_id).unwrap().send(msg);
        match result {
            Ok(()) => (),
            Err(err) => match err {
                ConnectionError::Disconnected => {
                    self.disconnect_client(client_id);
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
