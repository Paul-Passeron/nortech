use std::{collections::HashMap, num::NonZeroU32};

use serde::{Deserialize, Serialize};

use crate::{
    BlockId,
    registry::{
        Registry, RegistryObject, items::ItemId, recipes::CraftingGrid,
    },
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename = "Shapeless")]
pub struct RawShapelessRecipe {
    pub name: String,
    pub ingredients: Vec<String>,
    pub result: (String, NonZeroU32),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShapelessRecipe {
    pub name: String,
    pub ingredients: HashMap<ItemId, u32>,
    pub result: (ItemId, NonZeroU32),
}

impl ShapelessRecipe {
    pub fn matches(&self, grid: &CraftingGrid) -> bool {
        count_items(grid.iter().flatten().flatten().copied())
            == self.ingredients
    }
}

fn count_items(items: impl Iterator<Item = ItemId>) -> HashMap<ItemId, u32> {
    let mut counts = HashMap::new();
    for item in items {
        *counts.entry(item).or_insert(0) += 1;
    }
    counts
}

impl RawShapelessRecipe {
    pub fn resolve<
        Block: RegistryObject<Id = BlockId>,
        Item: RegistryObject<Id = ItemId>,
    >(
        &self,
        _block_registry: &Registry<Block>,
        item_registry: &Registry<Item>,
    ) -> Option<ShapelessRecipe> {
        if self.ingredients.is_empty() || self.ingredients.len() > 9 {
            return None;
        }
        let ids = self
            .ingredients
            .iter()
            .map(|ingredient| item_registry.get_id(ingredient))
            .collect::<Option<Vec<_>>>()?;
        let ingredients = count_items(ids.into_iter());
        Some(ShapelessRecipe {
            name: self.name.clone(),
            ingredients,
            result: (item_registry.get_id(&self.result.0)?, self.result.1),
        })
    }
}
