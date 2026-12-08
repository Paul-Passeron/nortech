use std::{collections::HashMap, num::NonZeroU32};

use serde::{Deserialize, Serialize};

use crate::registry::{
    blocks::BlockRegistry,
    items::{ItemId, ItemRegistry},
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename = "Shaped")]
pub struct RawShapedRecipe {
    pub name: String,
    pub keys: HashMap<String, String>,
    pub pattern: Vec<String>,
    pub result: (String, NonZeroU32),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShapedRecipe {
    pub name: String,
    pub pattern: [[Option<ItemId>; 3]; 3],
    pub result: (ItemId, NonZeroU32),
}

impl RawShapedRecipe {
    pub fn resolve(
        &self,
        _block_registry: &BlockRegistry,
        item_registry: &ItemRegistry,
    ) -> Option<ShapedRecipe> {
        let keys = self
            .keys
            .iter()
            .map(|(key, item_name)| {
                let mut chars = key.chars();
                let (Some(c), None) = (chars.next(), chars.next()) else {
                    return None;
                };
                if c == ' ' {
                    return None;
                }
                Some((c, item_registry.get_id(item_name)?))
            })
            .collect::<Option<HashMap<char, ItemId>>>()?;

        if self.pattern.is_empty() || self.pattern.len() > 3 {
            return None;
        }

        let mut pattern = [[None; 3]; 3];
        for (row, line) in pattern.iter_mut().zip(&self.pattern) {
            if line.chars().count() > 3 {
                return None;
            }
            for (slot, c) in row.iter_mut().zip(line.chars()) {
                *slot = match c {
                    ' ' => None,
                    c => Some(*keys.get(&c)?),
                };
            }
        }

        if pattern.iter().flatten().all(Option::is_none) {
            return None;
        }

        let result = item_registry.get_id(&self.result.0)?;

        Some(ShapedRecipe {
            name: self.name.clone(),
            pattern,
            result: (result, self.result.1),
        })
    }
}
