use std::{
    io::{ErrorKind, Read, Write},
    marker::PhantomData,
    net::TcpStream,
};

use serde::{Deserialize, Serialize};

use super::transport;
use crate::protocol::transport::Connection;

pub const MAX_MESSAGE_SIZE: usize = 1024 * 1024 * 32;

pub struct NetworkConnection<Out, In> {
    stream: TcpStream,
    incoming_buffer: Vec<u8>,
    outgoing_buffer: Vec<u8>,
    _phantom: PhantomData<(Out, In)>,
}

impl<'de, Out: Send + Sync, In: Send + Sync> NetworkConnection<Out, In> {
    pub fn new(stream: TcpStream) -> Self {
        stream.set_nonblocking(true).unwrap();
        stream.set_nodelay(true).unwrap();
        Self {
            stream,
            incoming_buffer: Vec::new(),
            outgoing_buffer: Vec::new(),
            _phantom: PhantomData,
        }
    }

    fn drain_outgoing(&mut self) -> Result<(), transport::Disconnected> {
        if self.outgoing_buffer.is_empty() {
            return Ok(());
        }

        loop {
            if self.outgoing_buffer.is_empty() {
                break;
            }
            let bytes_written = match self.stream.write(&self.outgoing_buffer) {
                Ok(bytes_written) => bytes_written,
                Err(err) => match err.kind() {
                    ErrorKind::WouldBlock => break,
                    ErrorKind::Interrupted => continue,
                    _ => return Err(transport::Disconnected),
                },
            };

            if bytes_written == 0 {
                return Err(transport::Disconnected);
            }

            self.outgoing_buffer.drain(0..bytes_written);
        }

        Ok(())
    }

    pub fn send_bytes(
        &mut self,
        bytes: &[u8],
    ) -> Result<(), transport::Disconnected> {
        self.drain_outgoing()?;
        self.outgoing_buffer.extend_from_slice(bytes);
        self.drain_outgoing()?;
        Ok(())
    }

    pub fn split_message(&mut self) -> Option<Vec<u8>> {
        if self.incoming_buffer.len() < 4 {
            return None;
        }

        let message_length =
            u32::from_le_bytes(self.incoming_buffer[..4].try_into().unwrap())
                as usize;
        if self.incoming_buffer.len() < message_length + 4 {
            return None;
        }
        let bytes = self.incoming_buffer[4..message_length + 4].to_vec();
        self.incoming_buffer.drain(0..message_length + 4);
        Some(bytes)
    }

    pub fn try_receive_bytes(
        &mut self,
    ) -> Result<Option<Vec<u8>>, transport::Disconnected> {
        const CHUNK_SIZE: usize = 1024;
        const MAX_CHUNK_READ: usize = 1024;
        let mut buffer: [u8; CHUNK_SIZE] = [0; _];
        for _ in 0..MAX_CHUNK_READ {
            let bytes_read = match self.stream.read(&mut buffer) {
                Ok(bytes_read) => bytes_read,
                Err(err) => match err.kind() {
                    ErrorKind::WouldBlock => break,
                    ErrorKind::Interrupted => continue,
                    _ => return Err(transport::Disconnected),
                },
            };
            if bytes_read == 0 {
                return Err(transport::Disconnected);
            }
            self.incoming_buffer.extend_from_slice(&buffer[0..bytes_read]);
            if bytes_read < CHUNK_SIZE {
                break;
            }
        }
        Ok(self.split_message())
    }
}

impl<Out: Send + Sync + Serialize, In: Send + Sync + for<'de> Deserialize<'de>>
    Connection<Out, In> for NetworkConnection<Out, In>
{
    fn send(&mut self, msg: Out) -> Result<(), transport::Disconnected> {
        // TODO: Add different errors
        let mut bytes: Vec<u8> = vec![0, 0, 0, 0];

        bincode::serialize_into(&mut bytes, &msg)
            .map_err(|_| transport::Disconnected)?;

        // Header
        let length = bytes.len() as u32 - 4;
        let length_bytes = length.to_le_bytes();
        bytes[0..4].copy_from_slice(&length_bytes);

        self.send_bytes(&bytes)?;
        Ok(())
    }

    fn try_recv(&mut self) -> Result<Option<In>, transport::Disconnected> {
        self.drain_outgoing()?;

        let Some(bytes) = self.try_receive_bytes()? else {
            return Ok(None);
        };

        let deserialized = bincode::deserialize(&bytes)
            .map_err(|_| transport::Disconnected)?;
        Ok(Some(deserialized))
    }
}

#[cfg(test)]
mod test {
    use std::{
        net::{TcpListener, TcpStream},
        thread,
        time::{Duration, Instant},
    };

    use serde::{Deserialize, Serialize};

    use crate::protocol::{
        network::NetworkConnection,
        transport::{Connection, Disconnected},
    };

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    enum MsgA {
        Hello,
        World,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    enum MsgB {
        How,
        Are,
        You,
    }

    pub fn alice_bob<A: Send + Sync, B: Send + Sync>()
    -> (NetworkConnection<A, B>, NetworkConnection<B, A>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let local_addr = listener.local_addr().unwrap();
        let local_stream = TcpStream::connect(local_addr).unwrap();
        let (accept_stream, _addr) = listener.accept().unwrap();
        let alice = NetworkConnection::<A, B>::new(local_stream);
        let bob = NetworkConnection::<B, A>::new(accept_stream);
        (alice, bob)
    }

    fn recv_timeout<
        Out: Send + Sync + Serialize,
        In: Send + Sync + for<'de> Deserialize<'de>,
    >(
        conn: &mut NetworkConnection<Out, In>,
    ) -> Result<Option<In>, Disconnected> {
        let deadline = Instant::now() + Duration::from_secs(1);
        while Instant::now() < deadline {
            match conn.try_recv() {
                Ok(None) => thread::sleep(Duration::from_millis(1)),
                other => return other,
            }
        }
        Ok(None)
    }

    #[test]
    fn loopback_test() {
        let (mut alice, mut bob) = alice_bob::<MsgA, MsgB>();
        alice.send(MsgA::Hello).unwrap();
        assert_eq!(recv_timeout(&mut bob), Ok(Some(MsgA::Hello)));
        alice.send(MsgA::World).unwrap();
        assert_eq!(recv_timeout(&mut bob), Ok(Some(MsgA::World)));
        assert_eq!(bob.try_recv(), Ok(None));
        bob.send(MsgB::How).unwrap();
        assert_eq!(recv_timeout(&mut alice), Ok(Some(MsgB::How)));
        bob.send(MsgB::Are).unwrap();
        assert_eq!(recv_timeout(&mut alice), Ok(Some(MsgB::Are)));
        bob.send(MsgB::You).unwrap();
        assert_eq!(recv_timeout(&mut alice), Ok(Some(MsgB::You)));
        assert_eq!(alice.try_recv(), Ok(None));
    }
}
