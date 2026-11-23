use crate::messages::{ClientMsg, ServerMsg};

pub trait Connection {
    fn send(&mut self, msg: ServerMsg);
    fn try_recv(&mut self) -> Option<ClientMsg>;
}
