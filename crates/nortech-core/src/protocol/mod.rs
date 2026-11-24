use crate::{BlockId, BlockPos, Chunk, ChunkPos, player::PlayerId};
use glam::Vec3;

pub mod transport;

pub struct HelloMsg {
    pub name: String,
}

pub struct PlayerMoveMsg {
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
}

pub struct BreakBlockMsg {
    pub pos: BlockPos,
}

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

pub enum ClientMsg {
    Hello(HelloMsg),
    PlayerMove(PlayerMoveMsg),
    BreakBlock(BreakBlockMsg),
    PlaceBlock(PlaceBlockMsg),
    Bye,
}

pub struct WelcomeMsg {
    pub player_id: PlayerId,
    pub spawn: Vec3,
}

pub struct ChunkDataMsg {
    pub pos: ChunkPos,
    pub chunk: Chunk,
}

pub struct ChunkUnloadMsg {
    pub pos: ChunkPos,
}

pub struct BlockChangedMsg {
    pub pos: BlockPos,
    pub block: BlockId,
}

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
