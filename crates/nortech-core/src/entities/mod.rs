use std::{error::Error, marker::PhantomData};

use crate::{BlockPos, menu::MenuView, player::PlayerId};

pub mod furnace;
pub mod greeter;

pub struct BlockCtx<'a> {
    pos: BlockPos,
    _phantom: PhantomData<&'a ()>,
}

impl BlockCtx<'_> {
    pub const fn new(pos: BlockPos) -> Self {
        Self { pos, _phantom: PhantomData }
    }

    pub const fn pos(&self) -> BlockPos {
        self.pos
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
