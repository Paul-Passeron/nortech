use serde::{Deserialize, Serialize};

use crate::registry::{
    Registry, RegistryId, RegistryObject,
    blocks::BlockRegistry,
    items::ItemRegistry,
    recipes::smelting::{RawSmeltingRecipe, SmeltingRecipe},
};

pub mod smelting;

// TODO: I think in the future, recipes will have to be a trait of some kind to
// allow users to register custom recipe types. For the moment though, I thunk
// having them as an enum is fine :)

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RawRecipe {
    Smelting(RawSmeltingRecipe),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Recipe {
    Smelting(SmeltingRecipe),
}

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
)]
pub struct RecipeId(pub(crate) u16);

impl RegistryId for RecipeId {
    fn from_index(index: usize) -> Option<Self> {
        Some(Self(index.try_into().ok()?))
    }

    fn index(self) -> usize {
        self.0 as _
    }
}

impl RegistryObject for Recipe {
    type Id = RecipeId;

    fn name(&self) -> &str {
        match self {
            Self::Smelting(smelting_recipe) => &smelting_recipe.name,
        }
    }
}

impl RegistryObject for RawRecipe {
    type Id = RecipeId;

    fn name(&self) -> &str {
        match self {
            Self::Smelting(smelting_recipe) => &smelting_recipe.name,
        }
    }
}

impl RawRecipe {
    pub fn resolve(
        &self,
        block_registry: &BlockRegistry,
        item_registry: &ItemRegistry,
    ) -> Option<Recipe> {
        match self {
            RawRecipe::Smelting(raw_smelting_recipe) => Some(Recipe::Smelting(
                raw_smelting_recipe.resolve(block_registry, item_registry)?,
            )),
        }
    }
}

pub type RawRecipeRegistry = Registry<RawRecipe>;
pub type RecipeRegistry = Registry<Recipe>;
