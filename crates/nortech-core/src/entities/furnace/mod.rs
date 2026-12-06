use serde::{Deserialize, Serialize};

use super::BlockCtx;
use crate::{
    entities::{BlockEntity, BlockEntityType},
    items::{Inventory, ItemMetadata, ItemStack, ItemType, SlotRule},
    menu::{MenuElement, MenuView, ProgressKind},
    player::PlayerId,
    registry::{
        Registries,
        recipes::{Recipe, RecipeId, smelting::SmeltingRecipe},
    },
};

#[cfg(test)]
mod test;

const INVENTORY_SIZE: usize = 2;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FurnaceEntity {
    inventory: Inventory,
    progress: u16,

    current_recipe: Option<RecipeId>,
}

impl Default for FurnaceEntity {
    fn default() -> Self {
        let inventory = Inventory::new(INVENTORY_SIZE).with_slot_rule(
            FurnaceSlot::Output.index(),
            SlotRule::CannotInsertByClick,
        );
        Self { inventory, progress: Default::default(), current_recipe: None }
    }
}

pub struct Furnace;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FurnaceSlot {
    Input,
    Output,
}

impl BlockEntity for FurnaceEntity {
    fn tick(&mut self, ctx: &mut BlockCtx<'_>) {
        let registries = ctx.registries;

        let Some(recipe_id) = self.current_recipe else {
            self.try_start(registries);
            return;
        };

        let recipe = Self::smelting_recipe(registries, recipe_id)
            .expect("a furnace that is smelting always has a valid recipe");

        self.progress = (self.progress + 1).min(recipe.processing_time);
        if self.progress < recipe.processing_time {
            return;
        }

        if self.try_output(registries, recipe) {
            self.progress = 0;
            self.current_recipe = None;
        }
    }

    fn save(&self) -> Vec<u8> {
        bincode::serialize(self).unwrap()
    }

    fn on_use(
        &mut self,
        ctx: &mut BlockCtx<'_>,
        _by: PlayerId,
    ) -> Option<MenuView> {
        let max_progress = self.max_progress(ctx.registries).unwrap_or(1);
        Some(MenuView {
            title: "Furnace".into(),
            elements: vec![MenuElement::Row(vec![
                MenuElement::Slots {
                    colums: 1,
                    first: FurnaceSlot::Input.index() as u16,
                    stacks: vec![self.input().cloned()],
                },
                MenuElement::Progress {
                    value: self.progress,
                    max: max_progress,
                    kind: ProgressKind::Arrow,
                },
                MenuElement::Slots {
                    colums: 1,
                    first: FurnaceSlot::Output.index() as u16,
                    stacks: vec![self.output().cloned()],
                },
            ])],
        })
    }

    fn inventory(&self) -> Option<&Inventory> {
        Some(&self.inventory)
    }

    fn inventory_mut(&mut self) -> Option<&mut Inventory> {
        Some(&mut self.inventory)
    }
}

impl FurnaceSlot {
    fn index(self) -> usize {
        match self {
            FurnaceSlot::Input => 0,
            FurnaceSlot::Output => 1,
        }
    }
}

impl FurnaceEntity {
    fn input(&self) -> Option<&ItemStack> {
        self.get_stack(FurnaceSlot::Input)
    }

    fn output(&self) -> Option<&ItemStack> {
        self.get_stack(FurnaceSlot::Output)
    }

    fn get_stack(&self, slot: FurnaceSlot) -> Option<&ItemStack> {
        self.inventory.get(slot.index())
    }

    fn try_start(&mut self, registries: &Registries) {
        let Some(recipe_id) = self.get_matching_recipe(registries) else {
            return;
        };
        let recipe = Self::smelting_recipe(registries, recipe_id)
            .expect("matched recipe ids come from the registry");

        let _ = self
            .inventory
            .extract(FurnaceSlot::Input.index(), recipe.input.1.get());
        self.current_recipe = Some(recipe_id);
        self.progress = 1;
    }

    fn try_output(
        &mut self,
        registries: &Registries,
        recipe: &SmeltingRecipe,
    ) -> bool {
        let stack = ItemStack {
            item: ItemType {
                id: recipe.output.0,
                metadata: ItemMetadata { stack_size_override: None },
            },
            count: recipe.output.1,
        };
        let output = FurnaceSlot::Output.index();

        let fits = self
            .inventory
            .preview_insert(&registries.items, output, stack.clone())
            .is_ok_and(|out| out.leftover.is_none());
        if !fits {
            return false;
        }

        let _ = self.inventory.insert(&registries.items, output, stack);
        true
    }

    fn get_matching_recipe(&self, registries: &Registries) -> Option<RecipeId> {
        let input = self.input()?;

        let mut smelting_recipes =
            registries.recipes.iter().filter_map(|(id, entry)| match entry {
                Recipe::Smelting(smelting_recipe) => {
                    Some((id, smelting_recipe))
                }
            });

        smelting_recipes.find_map(|(id, recipe)| {
            Self::is_matching_recipe(input, recipe).then_some(id)
        })
    }

    fn is_matching_recipe(input: &ItemStack, recipe: &SmeltingRecipe) -> bool {
        recipe.input.0 == input.id() && recipe.input.1 <= input.count()
    }

    fn smelting_recipe(
        registries: &Registries,
        id: RecipeId,
    ) -> Option<&SmeltingRecipe> {
        match registries.recipes.get_from_id(id)? {
            Recipe::Smelting(recipe) => Some(recipe),
        }
    }

    fn max_progress(&self, registries: &Registries) -> Option<u16> {
        let recipe = Self::smelting_recipe(registries, self.current_recipe?)?;
        Some(recipe.processing_time)
    }
}

impl BlockEntityType for Furnace {
    fn create(&self) -> Box<dyn BlockEntity> {
        Box::new(FurnaceEntity::default())
    }

    fn load(
        &self,
        bytes: &[u8],
    ) -> Result<Box<dyn BlockEntity>, Box<dyn std::error::Error>> {
        bincode::deserialize::<'_, FurnaceEntity>(bytes)
            .map(|val| Box::new(val) as _)
            .map_err(|val| Box::new(val) as _)
    }
}
