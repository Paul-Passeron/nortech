use super::BlockCtx;
use crate::{
    entities::{BlockEntity, BlockEntityType},
    items::{Inventory, ItemStack},
    menu::{MenuElement, MenuView, ProgressKind},
    player::PlayerId,
};

const MAX_PROGRESS: u16 = 100;
const INVENTORY_SIZE: usize = 2;

#[derive(Debug, Clone)]
pub struct FurnaceEntity {
    inventory: Inventory,
    // TODO: Have a real recipe system. This is just to try it out
    progress: u16,
}

impl Default for FurnaceEntity {
    fn default() -> Self {
        Self {
            inventory: Inventory::new(INVENTORY_SIZE),
            progress: Default::default(),
        }
    }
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
                    stacks: vec![self.input().cloned()],
                },
                MenuElement::Progress {
                    value: self.progress,
                    max: MAX_PROGRESS,
                    kind: ProgressKind::Arrow,
                },
                MenuElement::Slots {
                    colums: 1,
                    stacks: vec![self.output().cloned()],
                },
            ])],
        })
    }
}

impl FurnaceEntity {
    fn input(&self) -> Option<&ItemStack> {
        self.inventory.get(0)
    }

    fn output(&self) -> Option<&ItemStack> {
        self.inventory.get(1)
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
