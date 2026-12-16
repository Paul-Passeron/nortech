use std::{fmt, io};

/// Why a connection failed to send or receive a message.
#[derive(Debug)]
pub enum ConnectionError {
    /// The other side closed the connection, or it was reset.
    Disconnected,
    /// Any other I/O error on the underlying stream.
    Io(io::Error),
    /// The outgoing message could not be serialized.
    Serialize(bincode::Error),
    /// The incoming bytes are not a valid message.
    Deserialize(bincode::Error),
    /// A message is over the size limit. When receiving, the connection can't
    /// be used anymore: the rest of the stream is that message.
    MessageTooLarge { size: usize, max: usize },
}

impl fmt::Display for ConnectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Disconnected => write!(f, "disconnected"),
            Self::Io(err) => write!(f, "I/O error: {err}"),
            Self::Serialize(err) => write!(f, "could not serialize: {err}"),
            Self::Deserialize(err) => {
                write!(f, "could not deserialize: {err}")
            }
            Self::MessageTooLarge { size, max } => {
                write!(f, "message of {size} bytes is over the {max} limit")
            }
        }
    }
}

impl std::error::Error for ConnectionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Disconnected | Self::MessageTooLarge { .. } => None,
            Self::Io(err) => Some(err),
            Self::Serialize(err) | Self::Deserialize(err) => Some(err),
        }
    }
}

impl From<io::Error> for ConnectionError {
    /// Errors meaning the other side is gone become `Disconnected`.
    fn from(err: io::Error) -> Self {
        match err.kind() {
            io::ErrorKind::ConnectionReset
            | io::ErrorKind::ConnectionAborted
            | io::ErrorKind::BrokenPipe
            | io::ErrorKind::UnexpectedEof
            | io::ErrorKind::NotConnected => Self::Disconnected,
            _ => Self::Io(err),
        }
    }
}

pub trait Connection<Out, In>: Send {
    fn send(&mut self, msg: Out) -> Result<(), ConnectionError>;

    fn try_recv(&mut self) -> Result<Option<In>, ConnectionError>;
}
