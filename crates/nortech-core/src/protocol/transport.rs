#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Disconnected;

pub trait Connection<Out, In>: Send {
    fn send(&mut self, msg: Out) -> Result<(), Disconnected>;

    fn try_recv(&mut self) -> Result<Option<In>, Disconnected>;
}
