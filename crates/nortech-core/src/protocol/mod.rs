use std::fmt;

use glam::Vec3;
use serde::{Deserialize, Serialize};

use crate::{
    BlockId, BlockPos, Chunk, ChunkPos, player::PlayerId,
    registry::BlockRegistry,
};

pub mod channel;
pub mod network;
pub mod transport;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HelloMsg {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Copy, Serialize, Deserialize)]
pub struct PlayerMoveMsg {
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BreakBlockMsg {
    pub pos: BlockPos,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaceBlockMsg {
    pub pos: BlockPos,
    pub block: BlockId,
}

impl From<HelloMsg> for ClientMsg {
    fn from(value: HelloMsg) -> Self {
        Self::Hello(value)
    }
}

impl From<PlayerMoveMsg> for ClientMsg {
    fn from(value: PlayerMoveMsg) -> Self {
        Self::PlayerMove(value)
    }
}

impl From<BreakBlockMsg> for ClientMsg {
    fn from(value: BreakBlockMsg) -> Self {
        Self::BreakBlock(value)
    }
}

impl From<PlaceBlockMsg> for ClientMsg {
    fn from(value: PlaceBlockMsg) -> Self {
        Self::PlaceBlock(value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByeMsg;

impl From<ByeMsg> for ClientMsg {
    fn from(ByeMsg: ByeMsg) -> Self {
        Self::Bye
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum ClientMsg {
    Hello(HelloMsg),
    PlayerMove(PlayerMoveMsg),
    BreakBlock(BreakBlockMsg),
    PlaceBlock(PlaceBlockMsg),
    Bye,
}

impl fmt::Debug for ClientMsg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Hello(arg0) => fmt::Debug::fmt(arg0, f),
            Self::PlayerMove(arg0) => fmt::Debug::fmt(arg0, f),
            Self::BreakBlock(arg0) => fmt::Debug::fmt(arg0, f),
            Self::PlaceBlock(arg0) => fmt::Debug::fmt(arg0, f),
            Self::Bye => write!(f, "Bye"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WelcomeMsg {
    pub player_id: PlayerId,
    pub spawn: Vec3,
    pub registry: BlockRegistry,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ChunkDataMsg {
    pub pos: ChunkPos,
    pub chunk: Chunk,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChunkUnloadMsg {
    pub pos: ChunkPos,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockChangedMsg {
    pub pos: BlockPos,
    pub block: BlockId,
}

#[derive(Clone, Serialize, Deserialize)]
pub enum ServerMsg {
    Welcome(WelcomeMsg),
    ChunkData(ChunkDataMsg),
    ChunkUnload(ChunkUnloadMsg),
    BlockChanged(BlockChangedMsg),
}

impl From<WelcomeMsg> for ServerMsg {
    fn from(value: WelcomeMsg) -> Self {
        Self::Welcome(value)
    }
}

impl From<ChunkDataMsg> for ServerMsg {
    fn from(value: ChunkDataMsg) -> Self {
        Self::ChunkData(value)
    }
}

impl From<ChunkUnloadMsg> for ServerMsg {
    fn from(value: ChunkUnloadMsg) -> Self {
        Self::ChunkUnload(value)
    }
}

impl From<BlockChangedMsg> for ServerMsg {
    fn from(value: BlockChangedMsg) -> Self {
        Self::BlockChanged(value)
    }
}

impl fmt::Debug for ServerMsg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Welcome(arg0) => fmt::Debug::fmt(arg0, f),
            Self::ChunkData(arg0) => fmt::Debug::fmt(arg0, f),
            Self::ChunkUnload(arg0) => fmt::Debug::fmt(arg0, f),
            Self::BlockChanged(arg0) => fmt::Debug::fmt(arg0, f),
        }
    }
}
