use std::{collections::HashMap, num::NonZeroU32};

use serde::{Deserialize, Serialize};

use crate::{
    BlockId,
    registry::{
        Registry, RegistryObject, items::ItemId, recipes::CraftingGrid,
    },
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
    pub pattern: CraftingGrid,
    pub result: (ItemId, NonZeroU32),
}

impl ShapedRecipe {
    pub fn matches(&self, grid: &CraftingGrid) -> bool {
        trim(&self.pattern) == trim(grid)
    }
}

fn trim(grid: &CraftingGrid) -> Vec<&[Option<ItemId>]> {
    let row_filled = |r: &usize| grid[*r].iter().any(Option::is_some);
    let col_filled = |c: &usize| grid.iter().any(|row| row[*c].is_some());

    let (Some(top), Some(bottom)) =
        ((0..3).find(row_filled), (0..3).rev().find(row_filled))
    else {
        return Vec::new();
    };

    let left = (0..3).find(col_filled).unwrap_or(0);
    let right = (0..3).rev().find(col_filled).unwrap_or(2);

    grid[top..=bottom].iter().map(|row| &row[left..=right]).collect()
}

impl RawShapedRecipe {
    pub fn resolve<
        Block: RegistryObject<Id = BlockId>,
        Item: RegistryObject<Id = ItemId>,
    >(
        &self,
        _block_registry: &Registry<Block>,
        item_registry: &Registry<Item>,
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
