use nortech_core::{
    crafting,
    entities::{
        BlockCtx, BlockEntity, BlockEntityType, extension::BlockEntityExtension,
    },
    inventory::Inventory,
    items::ItemStack,
    menu::{ClickButton, MenuElement, MenuView, ProgressKind},
    player::PlayerId,
    registry::{Registries, recipes::RecipeRegistry},
};
use serde::{Deserialize, Serialize};

#[cfg(test)]
mod test;

const GRID_WIDTH: usize = 3;
const GRID_SIZE: usize = GRID_WIDTH * GRID_WIDTH;
const OUTPUT_INDEX: usize = GRID_SIZE;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraftingTableEntity {
    inventory: Inventory,
}

#[derive(Clone, Copy)]
pub struct CraftingTable;

impl Default for CraftingTableEntity {
    fn default() -> Self {
        Self { inventory: Inventory::new(GRID_SIZE) }
    }
}

impl CraftingTableEntity {
    pub fn preview(&self, recipes: &RecipeRegistry) -> Option<ItemStack> {
        crafting::preview(&self.inventory, GRID_WIDTH, GRID_WIDTH, recipes)
    }

    pub fn take_output(
        &mut self,
        registries: &Registries,
        held: &mut Option<ItemStack>,
    ) {
        crafting::take_output(
            &mut self.inventory,
            GRID_WIDTH,
            GRID_WIDTH,
            registries,
            held,
        );
    }

    fn grid_slots(&self) -> Vec<MenuElement> {
        Vec::from_fn(GRID_WIDTH, |row| {
            let first = row * GRID_WIDTH;
            MenuElement::Slots {
                colums: GRID_WIDTH as u8,
                first: first as u16,
                stacks: Vec::from_fn(GRID_WIDTH, |col| {
                    self.inventory.get(first + col).cloned()
                }),
            }
        })
    }

    fn progress(preview: Option<&ItemStack>) -> MenuElement {
        MenuElement::Progress {
            value: u16::from(preview.is_some()),
            max: 1,
            kind: ProgressKind::Arrow,
        }
    }

    fn output_slot(preview: Option<ItemStack>) -> MenuElement {
        MenuElement::Slots {
            colums: 1,
            first: OUTPUT_INDEX as u16,
            stacks: vec![preview],
        }
    }
}

impl BlockEntity for CraftingTableEntity {
    fn tick(&mut self, _ctx: &mut BlockCtx<'_>) {}

    fn save(&self) -> Vec<u8> {
        bincode::serialize(self).unwrap()
    }

    fn on_use(
        &mut self,
        ctx: &mut BlockCtx<'_>,
        _by: PlayerId,
    ) -> Option<MenuView> {
        let preview = self.preview(&ctx.registries.recipes);
        Some(MenuView {
            title: "Crafting Table".to_owned(),
            elements: vec![MenuElement::Row(vec![
                MenuElement::Col(self.grid_slots()),
                Self::progress(preview.as_ref()),
                Self::output_slot(preview),
            ])],
        })
    }

    fn on_removed(&mut self, ctx: &mut BlockCtx<'_>) {
        self.drop_inventory(ctx);
    }

    fn inventory(&self) -> Option<&Inventory> {
        Some(&self.inventory)
    }

    fn inventory_mut(&mut self) -> Option<&mut Inventory> {
        Some(&mut self.inventory)
    }

    fn on_menu_click(
        &mut self,
        ctx: &mut BlockCtx<'_>,
        slot: u16,
        button: ClickButton,
        held: &mut Option<ItemStack>,
    ) {
        crafting::on_menu_click(
            &mut self.inventory,
            GRID_WIDTH,
            GRID_WIDTH,
            ctx.registries,
            slot,
            button,
            held,
        );
    }
}

impl BlockEntityType for CraftingTable {
    fn create(&self) -> Box<dyn BlockEntity> {
        Box::new(CraftingTableEntity::default())
    }

    fn load(
        &self,
        bytes: &[u8],
    ) -> Result<Box<dyn BlockEntity>, Box<dyn std::error::Error>> {
        bincode::deserialize::<'_, CraftingTableEntity>(bytes)
            .map(|val| Box::new(val) as _)
            .map_err(|val| Box::new(val) as _)
    }
}
