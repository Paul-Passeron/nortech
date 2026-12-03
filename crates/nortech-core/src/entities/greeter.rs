use super::BlockEntity;
use crate::{TICK_PER_SECOND, entities::BlockEntityType};

#[derive(Debug, Clone, Default)]
pub struct GreeterEntity {
    pub tick_count: u64,
}

pub struct Greeter;

impl BlockEntity for GreeterEntity {
    fn tick(&mut self, ctx: &mut super::BlockCtx<'_>) {
        println!(
            "Hello from greeter ! pos = {:?}, time = {:.2}",
            ctx.pos,
            self.tick_count as f32 / TICK_PER_SECOND as f32
        );
        self.tick_count = self.tick_count.wrapping_add(1);
    }

    fn save(&self) -> Vec<u8> {
        // TODO: The type should be tagged with the bytes, but
        // this doesn't need to account for that, it just writes
        // the bytes it needs knowing that we have a greeter.
        self.tick_count.to_le_bytes().to_vec()
    }
}

impl BlockEntityType for Greeter {
    fn create(&self) -> Box<dyn BlockEntity> {
        Box::new(GreeterEntity::default())
    }

    fn load(&self, bytes: &[u8]) -> Box<dyn BlockEntity> {
        let tick_count = u64::from_le_bytes(bytes.try_into().unwrap());
        Box::new(GreeterEntity { tick_count })
    }
}
