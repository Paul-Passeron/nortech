use std::fmt;

use glam::Vec3;
use macros::messages;

use crate::{
    BlockId, BlockPos, Chunk, ChunkPos, player::PlayerId,
    registry::BlockRegistry,
};

pub mod channel;
mod macros;
pub mod network;
pub mod transport;

messages! {
    #[derive(PartialEq)]
    pub enum ClientMsg {

        #[derive(PartialEq, Eq)]
        Hello(HelloMsg) {
            pub name: String,
        },

        #[derive(Copy, PartialEq)]
        PlayerMove(PlayerMoveMsg) {
            pub pos: Vec3,
            pub yaw: f32,
            pub pitch: f32,
        },

        #[derive(Copy, PartialEq, Eq)]
        BreakBlock(BreakBlockMsg) {
            pub pos: BlockPos,
        },

        #[derive(Copy, PartialEq, Eq)]
        PlaceBlock(PlaceBlockMsg) {
            pub pos: BlockPos,
            pub block: BlockId,
        },

        #[derive(Copy, PartialEq, Eq)]
        Bye(ByeMsg) {},
    }
}

messages! {
    pub enum ServerMsg {
        #[derive(PartialEq)]
        Welcome(WelcomeMsg) {
            pub player_id: PlayerId,
            pub spawn: Vec3,
            pub registry: BlockRegistry,
        },

        ChunkData(ChunkDataMsg) custom_debug {
            pub pos: ChunkPos,
            pub chunk: Chunk,
        },

        #[derive(Copy, PartialEq, Eq)]
        ChunkUnload(ChunkUnloadMsg) {
            pub pos: ChunkPos,
        },

        #[derive(Copy, PartialEq, Eq)]
        BlockChanged(BlockChangedMsg) {
            pub pos: BlockPos,
            pub block: BlockId,
        },
    }
}

impl fmt::Debug for ChunkDataMsg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let _ = &self.chunk;
        f.debug_struct("ChunkDataMsg")
            .field("pos", &self.pos)
            .field_with("chunk", |fmt| write!(fmt, "[...]"))
            .finish()
    }
}
