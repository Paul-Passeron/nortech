use serde::{Deserialize, Serialize};

use crate::{
    BlockId,
    registry::{
        Registry, RegistryId, RegistryObject,
        items::ItemId,
        recipes::{
            shaped::{RawShapedRecipe, ShapedRecipe},
            shapeless::{RawShapelessRecipe, ShapelessRecipe},
            smelting::{RawSmeltingRecipe, SmeltingRecipe},
        },
    },
};

pub mod shaped;
pub mod shapeless;
pub mod smelting;

pub type CraftingGrid = [[Option<ItemId>; 3]; 3];

// TODO: I think in the future, recipes will have to be a trait of some kind to
// allow users to register custom recipe types. For the moment though, I thunk
// having them as an enum is fine :)

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RawRecipe {
    Smelting(RawSmeltingRecipe),
    Shaped(RawShapedRecipe),
    Shapeless(RawShapelessRecipe),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Recipe {
    Smelting(SmeltingRecipe),
    Shaped(ShapedRecipe),
    Shapeless(ShapelessRecipe),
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
            Self::Shaped(shaped_recipe) => &shaped_recipe.name,
            Self::Shapeless(shapeless_recipe) => &shapeless_recipe.name,
        }
    }
}

impl RegistryObject for RawRecipe {
    type Id = RecipeId;

    fn name(&self) -> &str {
        match self {
            Self::Smelting(smelting_recipe) => &smelting_recipe.name,
            Self::Shaped(shaped_recipe) => &shaped_recipe.name,
            Self::Shapeless(shapeless_recipe) => &shapeless_recipe.name,
        }
    }
}

impl RawRecipe {
    pub fn resolve<
        Block: RegistryObject<Id = BlockId>,
        Item: RegistryObject<Id = ItemId>,
    >(
        &self,
        block_registry: &Registry<Block>,
        item_registry: &Registry<Item>,
    ) -> Option<Recipe> {
        match self {
            Self::Smelting(raw_smelting_recipe) => Some(Recipe::Smelting(
                raw_smelting_recipe.resolve(block_registry, item_registry)?,
            )),
            Self::Shaped(raw_shaped_recipe) => Some(Recipe::Shaped(
                raw_shaped_recipe.resolve(block_registry, item_registry)?,
            )),
            Self::Shapeless(raw_shapeless_recipe) => Some(Recipe::Shapeless(
                raw_shapeless_recipe.resolve(block_registry, item_registry)?,
            )),
        }
    }
}

pub type RawRecipeRegistry = Registry<RawRecipe>;
pub type RecipeRegistry = Registry<Recipe>;
