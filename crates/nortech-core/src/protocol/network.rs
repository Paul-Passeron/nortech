use std::marker::PhantomData;

use crate::protocol::transport::Connection;

pub struct NetworkConnection<Out, In> {
    _phantom: PhantomData<(Out, In)>,
}

impl<Out: Send + Sync, In: Send + Sync> Connection<Out, In>
    for NetworkConnection<Out, In>
{
    fn send(
        &mut self,
        _msg: Out,
    ) -> Result<(), super::transport::Disconnected> {
        todo!()
    }

    fn try_recv(
        &mut self,
    ) -> Result<Option<In>, super::transport::Disconnected> {
        todo!()
    }
}
