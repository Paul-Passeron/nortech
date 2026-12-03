use super::BlockCtx;
use crate::{
    entities::{BlockEntity, BlockEntityType},
    items::ItemStack,
    menu::{MenuElement, MenuView, ProgressKind},
    player::PlayerId,
};

const MAX_PROGRESS: u16 = 100;

#[derive(Debug, Clone, Default)]
pub struct FurnaceEntity {
    input: Option<ItemStack>,
    output: Option<ItemStack>,
    // TODO: Have a real recipe system. This is just to try it out
    progress: u16,
}

pub struct Furnace;

impl BlockEntity for FurnaceEntity {
    fn tick(&mut self, _ctx: &mut BlockCtx<'_>) {
        if self.progress == MAX_PROGRESS {
            self.progress = 0;
        } else {
            self.progress += 1;
        }
    }

    fn save(&self) -> Vec<u8> {
        // TODO: not used yet
        vec![]
    }

    fn on_use(
        &mut self,
        _ctx: &mut BlockCtx<'_>,
        _by: PlayerId,
    ) -> Option<MenuView> {
        Some(MenuView {
            title: "Furnace".into(),
            elements: vec![MenuElement::Row(vec![
                MenuElement::Slots {
                    colums: 1,
                    stacks: vec![self.input.clone()],
                },
                MenuElement::Progress {
                    value: self.progress,
                    max: MAX_PROGRESS,
                    kind: ProgressKind::Arrow,
                },
                MenuElement::Slots {
                    colums: 1,
                    stacks: vec![self.output.clone()],
                },
            ])],
        })
    }

    fn on_removed(&mut self, _ctx: &mut BlockCtx<'_>) {
        eprintln!("Furnace removed");
    }
}

impl BlockEntityType for Furnace {
    fn create(&self) -> Box<dyn BlockEntity> {
        Box::new(FurnaceEntity::default())
    }

    fn load(
        &self,
        _bytes: &[u8],
    ) -> Result<Box<dyn BlockEntity>, Box<dyn std::error::Error>> {
        // TODO: load from serialized bytes
        Ok(Box::new(FurnaceEntity::default()))
    }
}
