use std::{error::Error, marker::PhantomData};

use crate::{menu::MenuView, player::PlayerId};

pub mod furnace;
pub mod greeter;

pub struct BlockCtx<'a> {
    _phantom: PhantomData<&'a ()>,
}

impl BlockCtx<'_> {
    pub const fn new() -> Self {
        Self { _phantom: PhantomData }
    }
}

pub trait BlockEntity: Send + 'static {
    fn tick(&mut self, ctx: &mut BlockCtx<'_>);
    fn on_use(
        &mut self,
        _ctx: &mut BlockCtx<'_>,
        _by: PlayerId,
    ) -> Option<MenuView> {
        None
    }
    fn on_removed(&mut self, _ctx: &mut BlockCtx<'_>) {} // drop contents
    fn save(&self) -> Vec<u8>;
}

pub trait BlockEntityType: Send + Sync + 'static {
    fn create(&self) -> Box<dyn BlockEntity>;
    fn load(
        &self,
        bytes: &[u8],
    ) -> Result<Box<dyn BlockEntity>, Box<dyn Error>>;
}
