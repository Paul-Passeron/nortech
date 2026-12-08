use std::{collections::HashSet, num::NonZeroU32};

use serde::{Deserialize, Serialize};

use crate::registry::{
    blocks::BlockRegistry,
    items::{ItemId, ItemRegistry},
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
    pub ingredients: HashSet<ItemId>,
    pub result: (ItemId, NonZeroU32),
}

impl RawShapelessRecipe {
    pub fn resolve(
        &self,
        _block_registry: &BlockRegistry,
        item_registry: &ItemRegistry,
    ) -> Option<ShapelessRecipe> {
        let ingredients = self
            .ingredients
            .iter()
            .map(|ingredient| item_registry.get_id(ingredient))
            .collect::<Option<HashSet<_>>>()?;
        Some(ShapelessRecipe {
            name: self.name.clone(),
            ingredients,
            result: (item_registry.get_id(&self.result.0)?, self.result.1),
        })
    }
}
