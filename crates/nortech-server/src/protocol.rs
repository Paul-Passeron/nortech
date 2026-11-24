use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};

use nortech_core::protocol::{
    ClientMsg, ServerMsg,
    transport::{Connection, Disconnected},
};

pub struct ChannelConnection<Out, In> {
    sender: Sender<Out>,
    receiver: Receiver<In>,
}

pub fn channel_pair() -> (
    ChannelConnection<ClientMsg, ServerMsg>,
    ChannelConnection<ServerMsg, ClientMsg>,
) {
    let client = channel::<ClientMsg>();
    let server = channel::<ServerMsg>();
    (
        ChannelConnection {
            sender: client.0,
            receiver: server.1,
        },
        ChannelConnection {
            sender: server.0,
            receiver: client.1,
        },
    )
}

impl<Out: Send, In: Send> Connection<Out, In> for ChannelConnection<Out, In> {
    fn send(&mut self, msg: Out) -> Result<(), Disconnected> {
        self.sender.send(msg).map_err(|_| Disconnected)
    }

    fn try_recv(&mut self) -> Result<Option<In>, Disconnected> {
        match self.receiver.try_recv() {
            Ok(msg) => Ok(Some(msg)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(Disconnected),
        }
    }
}
