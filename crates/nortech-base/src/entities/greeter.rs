use std::{error::Error, fmt};

use nortech_core::{
    TICK_PER_SECOND,
    entities::{BlockCtx, BlockEntity, BlockEntityType},
    menu::{MenuElement, MenuView},
    player::PlayerId,
};

#[derive(Debug, Clone, Default)]
pub struct GreeterEntity {
    pub tick_count: u64,
}

#[derive(Clone, Copy)]
pub struct Greeter;

impl BlockEntity for GreeterEntity {
    fn tick(&mut self, _ctx: &mut BlockCtx<'_>) {
        self.tick_count = self.tick_count.wrapping_add(1);
    }

    fn save(&self) -> Vec<u8> {
        // TODO: The type should be tagged with the bytes, but
        // this doesn't need to account for that, it just writes
        // the bytes it needs knowing that we have a greeter.
        self.tick_count.to_le_bytes().to_vec()
    }

    fn on_use(
        &mut self,
        _ctx: &mut BlockCtx<'_>,
        _by: PlayerId,
    ) -> Option<MenuView> {
        Some(MenuView {
            title: "Greeter".to_owned(),
            elements: vec![
                MenuElement::Label("Hello, World !".to_owned()),
                MenuElement::Label(format!(
                    "Time is {:.2}",
                    self.tick_count as f32 / TICK_PER_SECOND as f32
                )),
            ],
        })
    }
}

#[derive(Debug)]
struct WrongByteLen(pub usize);

impl fmt::Display for WrongByteLen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "wrong byte len: got {}", self.0)
    }
}

impl Error for WrongByteLen {}

impl BlockEntityType for Greeter {
    fn create(&self) -> Box<dyn BlockEntity> {
        Box::new(GreeterEntity::default())
    }

    fn load(
        &self,
        bytes: &[u8],
    ) -> Result<Box<dyn BlockEntity>, Box<dyn Error>> {
        let tick_count = u64::from_le_bytes(
            bytes.try_into().map_err(|_| WrongByteLen(bytes.len()))?,
        );
        Ok(Box::new(GreeterEntity { tick_count }))
    }
}
