use glam::Vec3;
use nortech_core::{BlockId, BlockPos};

use crate::{PlayerId, PlayerState, Server};

pub trait ClientMessageKind {
    type Response;

    fn handle(self, server: &mut Server) -> Self::Response;
}

pub struct HelloMsg {
    pub name: String,
}

pub struct PlayerMoveMsg {
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
}

pub struct BreakBlockMsg {
    pub pos: BlockId,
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
}

impl ClientMessageKind for HelloMsg {
    type Response = WelcomeMsg;

    fn handle(self, server: &mut Server) -> WelcomeMsg {
        let spawn = Vec3::ZERO;
        let state = PlayerState {
            name: self.name,
            pos: spawn,
            yaw: 0f32,
            pitch: 0f32,
        };
        let player_id = server.add_player(state);
        WelcomeMsg { player_id, spawn }
    }
}

pub struct WelcomeMsg {
    pub player_id: PlayerId,
    pub spawn: Vec3,
}

pub enum ServerMsg {
    Welcome(WelcomeMsg),
}

impl From<WelcomeMsg> for ServerMsg {
    fn from(value: WelcomeMsg) -> Self {
        ServerMsg::Welcome(value)
    }
}

impl Server {
    pub fn apply<Msg: ClientMessageKind>(&mut self, msg: Msg) -> Msg::Response {
        msg.handle(self)
    }
}
