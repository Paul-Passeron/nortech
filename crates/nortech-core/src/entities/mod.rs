use serde::{Deserialize, Serialize};

use crate::{BlockPos, TICK_PER_SECOND};

#[derive(Debug, Clone, Default)]
pub struct GreeterState {
    pub tick_count: u64,
}

#[derive(Debug, Clone)]
pub enum BlockEntity {
    Greeter(GreeterState),
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlockEntityKind {
    Greeter,
}

impl BlockEntityKind {
    pub fn get_default_state(self) -> BlockEntity {
        match self {
            BlockEntityKind::Greeter => {
                BlockEntity::Greeter(GreeterState::default())
            }
        }
    }
}

impl GreeterState {
    pub fn tick(&mut self, pos: BlockPos) {
        // TODO: This should take some input and return / mutate something
        println!(
            "Hello from greeter ! pos = {pos:?}, time = {:.2}",
            self.tick_count as f32 / TICK_PER_SECOND as f32
        );
        self.tick_count = self.tick_count.wrapping_add(1);
    }
}

impl BlockEntity {
    pub fn tick(&mut self, pos: BlockPos) {
        match self {
            BlockEntity::Greeter(greeter_state) => greeter_state.tick(pos),
        }
    }
}
