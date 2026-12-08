use glam::Vec3;
use serde::{Deserialize, Serialize};

use super::BlockCtx;
use crate::{
    entities::{BlockEntity, BlockEntityType},
    inventory::{ExtractResponse, Inventory, SlotRule},
    items::{ItemMetadata, ItemStack, ItemType},
    menu::{MenuElement, MenuView, ProgressKind},
    player::PlayerId,
    registry::{
        Registries,
        items::ItemRegistry,
        recipes::{Recipe, RecipeId, smelting::SmeltingRecipe},
    },
};

#[cfg(test)]
mod test;

const INVENTORY_SIZE: usize = 3;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FurnaceEntity {
    inventory: Inventory,
    progress: u16,

    current_recipe: Option<RecipeId>,
    burn_time_left: u32,
}

impl Default for FurnaceEntity {
    fn default() -> Self {
        let inventory = Inventory::new(INVENTORY_SIZE).with_slot_rule(
            FurnaceSlot::Output.index(),
            SlotRule::CannotInsertByClick,
        );
        Self {
            inventory,
            progress: Default::default(),
            current_recipe: None,
            burn_time_left: 0,
        }
    }
}

pub struct Furnace;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FurnaceSlot {
    Input,
    Fuel,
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

        if !self.try_fuel(&registries.items) {
            return;
        }
        if self.burn_time_left == 0 {
            return;
        }

        self.burn_time_left = self.burn_time_left.saturating_sub(1);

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
            elements: vec![
                MenuElement::Row(vec![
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
                ]),
                MenuElement::Row(vec![
                    MenuElement::Slots {
                        colums: 1,
                        first: FurnaceSlot::Fuel.index() as u16,
                        stacks: vec![self.fuel().cloned()],
                    },
                    // TODO: add padding
                ]),
            ],
        })
    }

    fn inventory(&self) -> Option<&Inventory> {
        Some(&self.inventory)
    }

    fn inventory_mut(&mut self) -> Option<&mut Inventory> {
        Some(&mut self.inventory)
    }

    fn on_removed(&mut self, ctx: &mut BlockCtx<'_>) {
        self.drop_inventory(ctx);
        self.drop_current_recipe(ctx);
    }
}

impl FurnaceSlot {
    fn index(self) -> usize {
        match self {
            Self::Input => 0,
            Self::Fuel => 1,
            Self::Output => 2,
        }
    }
}

impl FurnaceEntity {
    fn input(&self) -> Option<&ItemStack> {
        self.get_stack(FurnaceSlot::Input)
    }

    fn fuel(&self) -> Option<&ItemStack> {
        self.get_stack(FurnaceSlot::Fuel)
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
        if !self.try_fuel(&registries.items) {
            return;
        }
        let _ = self
            .inventory
            .extract(FurnaceSlot::Input.index(), recipe.input.1.get());
        self.current_recipe = Some(recipe_id);
        self.progress = 1;
    }

    fn try_fuel(&mut self, registry: &ItemRegistry) -> bool {
        if self.burn_time_left > 0 {
            return true;
        }

        let Some(fuel) = self.get_stack(FurnaceSlot::Fuel) else {
            return false;
        };

        let Some(fuel_def) = registry.get_from_id(fuel.id()) else {
            return false;
        };
        let Some(burn_time_left) = fuel_def.fuel else {
            return false;
        };

        let Ok(ExtractResponse { removed: Some(_consumed) }) =
            self.inventory.extract(FurnaceSlot::Fuel.index(), 1)
        else {
            return false;
        };

        self.burn_time_left = burn_time_left.get();

        true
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

    fn drop_stack(&mut self, ctx: &mut BlockCtx<'_>, stack: ItemStack) {
        ctx.drop(stack, ctx.pos.as_vec3() + Vec3::splat(0.5), Vec3::ZERO);
    }

    fn drop_slot(&mut self, ctx: &mut BlockCtx<'_>, slot: usize) {
        let Some(stack) = self.inventory.get(slot) else {
            return;
        };
        self.drop_stack(ctx, stack.clone());
    }

    fn drop_inventory(&mut self, ctx: &mut BlockCtx<'_>) {
        for slot in 0..self.inventory.slot_count() {
            self.drop_slot(ctx, slot);
        }
    }

    fn drop_current_recipe(&mut self, ctx: &mut BlockCtx<'_>) {
        let Some(recipe_id) = self.current_recipe else {
            return;
        };
        let Some(recipe) = ctx.registries.recipes.get_from_id(recipe_id) else {
            return;
        };
        let recipe = match recipe {
            Recipe::Smelting(recipe) => recipe,
        };

        let input_stack = ItemStack {
            item: ItemType {
                id: recipe.input.0,
                metadata: ItemMetadata { stack_size_override: None },
            },
            count: recipe.input.1,
        };
        self.drop_stack(ctx, input_stack);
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
