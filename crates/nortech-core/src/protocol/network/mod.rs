use std::{
    io::{ErrorKind, Read, Write},
    marker::PhantomData,
    net::TcpStream,
};

use serde::{Deserialize, Serialize};

use crate::protocol::transport::{Connection, ConnectionError};

#[cfg(test)]
mod test;

pub const MAX_MESSAGE_SIZE: usize = 1024 * 1024 * 32;

pub struct NetworkConnection<Out, In> {
    stream: TcpStream,
    incoming_buffer: Vec<u8>,
    outgoing_buffer: Vec<u8>,
    _phantom: PhantomData<(Out, In)>,
}

const fn check_message_size(size: usize) -> Result<(), ConnectionError> {
    if size > MAX_MESSAGE_SIZE {
        return Err(ConnectionError::MessageTooLarge {
            size,
            max: MAX_MESSAGE_SIZE,
        });
    }
    Ok(())
}

impl<Out: Send + Sync, In: Send + Sync> NetworkConnection<Out, In> {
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

    fn drain_outgoing(&mut self) -> Result<(), ConnectionError> {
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
                    _ => return Err(err.into()),
                },
            };

            if bytes_written == 0 {
                return Err(ConnectionError::Disconnected);
            }

            self.outgoing_buffer.drain(0..bytes_written);
        }

        Ok(())
    }

    pub fn send_bytes(&mut self, bytes: &[u8]) -> Result<(), ConnectionError> {
        self.drain_outgoing()?;
        self.outgoing_buffer.extend_from_slice(bytes);
        self.drain_outgoing()?;
        Ok(())
    }

    pub fn split_message(
        &mut self,
    ) -> Result<Option<Vec<u8>>, ConnectionError> {
        if self.incoming_buffer.len() < 4 {
            return Ok(None);
        }

        let message_length =
            u32::from_le_bytes(self.incoming_buffer[..4].try_into().unwrap())
                as usize;
        check_message_size(message_length)?;
        if self.incoming_buffer.len() < message_length + 4 {
            return Ok(None);
        }
        let bytes = self.incoming_buffer[4..message_length + 4].to_vec();
        self.incoming_buffer.drain(0..message_length + 4);
        Ok(Some(bytes))
    }

    pub fn try_receive_bytes(
        &mut self,
    ) -> Result<Option<Vec<u8>>, ConnectionError> {
        const CHUNK_SIZE: usize = 1024;
        const MAX_CHUNK_READ: usize = 1024;

        if let Some(bytes) = self.split_message()? {
            return Ok(Some(bytes));
        }

        let mut buffer: [u8; CHUNK_SIZE] = [0; _];
        for _ in 0..MAX_CHUNK_READ {
            let bytes_read = match self.stream.read(&mut buffer) {
                Ok(bytes_read) => bytes_read,
                Err(err) => match err.kind() {
                    ErrorKind::WouldBlock => break,
                    ErrorKind::Interrupted => continue,
                    _ => return Err(err.into()),
                },
            };
            if bytes_read == 0 {
                return Err(ConnectionError::Disconnected);
            }
            self.incoming_buffer.extend_from_slice(&buffer[0..bytes_read]);
            if bytes_read < CHUNK_SIZE {
                break;
            }
        }
        self.split_message()
    }
}

impl<Out: Send + Sync + Serialize, In: Send + Sync + for<'de> Deserialize<'de>>
    Connection<Out, In> for NetworkConnection<Out, In>
{
    fn send(&mut self, msg: Out) -> Result<(), ConnectionError> {
        let mut bytes: Vec<u8> = vec![0, 0, 0, 0];

        bincode::serialize_into(&mut bytes, &msg)
            .map_err(ConnectionError::Serialize)?;

        // Header
        let length = bytes.len() - 4;
        check_message_size(length)?;
        let length_bytes = (length as u32).to_le_bytes();
        bytes[0..4].copy_from_slice(&length_bytes);

        self.send_bytes(&bytes)?;
        Ok(())
    }

    fn try_recv(&mut self) -> Result<Option<In>, ConnectionError> {
        self.drain_outgoing()?;

        let Some(bytes) = self.try_receive_bytes()? else {
            return Ok(None);
        };

        let deserialized = bincode::deserialize(&bytes)
            .map_err(ConnectionError::Deserialize)?;
        Ok(Some(deserialized))
    }
}
