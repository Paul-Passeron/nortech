use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};

use crate::protocol::{
    ClientMsg, ServerMsg,
    transport::{Connection, ConnectionError},
};

pub struct ChannelConnection<Out: Send + Sync, In: Send + Sync> {
    sender: Sender<Out>,
    receiver: Receiver<In>,
}

fn channel_pair_impl<A: Send + Sync, B: Send + Sync>()
-> (ChannelConnection<A, B>, ChannelConnection<B, A>) {
    let client = channel::<A>();
    let server = channel::<B>();
    (
        ChannelConnection { sender: client.0, receiver: server.1 },
        ChannelConnection { sender: server.0, receiver: client.1 },
    )
}

pub fn channel_pair() -> (
    ChannelConnection<ClientMsg, ServerMsg>,
    ChannelConnection<ServerMsg, ClientMsg>,
) {
    channel_pair_impl()
}

impl<Out: Send + Sync, In: Send + Sync> Connection<Out, In>
    for ChannelConnection<Out, In>
{
    fn send(&mut self, msg: Out) -> Result<(), ConnectionError> {
        self.sender.send(msg).map_err(|_| ConnectionError::Disconnected)
    }

    fn try_recv(&mut self) -> Result<Option<In>, ConnectionError> {
        match self.receiver.try_recv() {
            Ok(msg) => Ok(Some(msg)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => {
                Err(ConnectionError::Disconnected)
            }
        }
    }
}
