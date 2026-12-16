use std::{collections::HashMap, fmt};

use serde::{Deserialize, Serialize};

use crate::registry::{
    blocks::BlockRegistry, items::ItemRegistry, recipes::RecipeRegistry,
    tiers::TierRegistry, tool_kinds::ToolKindRegistry,
};

pub mod blocks;
pub mod entities;
pub mod items;
pub mod recipes;
pub mod tiers;
pub mod tool_kinds;
pub mod world_gen;

/// Numeric id handed out by a `Registry`, in registration order starting at
/// 0. Implemented by compact id types like `BlockId`.
pub trait RegistryId: Copy {
    /// The id at position `index`, or `None` if it doesn't fit in the type.
    fn from_index(index: usize) -> Option<Self>;
    /// Position of this id in its registry.
    fn index(self) -> usize;
}

/// Something stored in a `Registry`. Its name is its stable identity, its id
/// is assigned at registration.
pub trait RegistryObject {
    type Id: RegistryId;

    fn name(&self) -> &str;
}

/// Returned when two entries of a registry have the same name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplicateName(pub String);

impl fmt::Display for DuplicateName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "duplicate registry name `{}`", self.0)
    }
}

impl std::error::Error for DuplicateName {}

/// Name <-> id mapping for `T`. Ids are given in registration order, so the
/// same list of entries always gives the same ids.
///
/// Serialized as the plain list of entries, in id order. Deserializing
/// rebuilds the name lookup and refuses duplicate names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    try_from = "Vec<T>",
    into = "Vec<T>",
    bound(
        serialize = "T: Serialize + Clone",
        deserialize = "T: Deserialize<'de>"
    )
)]
pub struct Registry<T: RegistryObject> {
    items: Vec<T>,
    name_to_index: HashMap<String, usize>,
}

impl<T: RegistryObject> Registry<T> {
    pub fn new() -> Self {
        Self { items: Vec::new(), name_to_index: HashMap::new() }
    }

    pub fn insert(&mut self, value: T) -> Result<T::Id, T> {
        let index = self.items.len();
        if self.name_to_index.contains_key(value.name()) {
            return Err(value);
        }
        let id = T::Id::from_index(index).expect("registry is full");
        self.name_to_index.insert(value.name().to_owned(), index);
        self.items.push(value);
        Ok(id)
    }

    pub fn get(&self, name: &str) -> Option<&T> {
        self.items.get(*self.name_to_index.get(name)?)
    }

    pub fn get_from_id(&self, id: T::Id) -> Option<&T> {
        self.items.get(id.index())
    }

    pub fn get_id(&self, name: &str) -> Option<T::Id> {
        // Every stored index fits in an id, as `insert` checks it.
        self.name_to_index.get(name).and_then(|&i| T::Id::from_index(i))
    }

    pub const fn len(&self) -> usize {
        self.items.len()
    }

    pub const fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Every id, in registration order.
    pub fn ids(&self) -> impl Iterator<Item = T::Id> + '_ {
        (0..self.items.len()).filter_map(T::Id::from_index)
    }

    /// Every entry with its id, in registration order.
    pub fn iter(&self) -> impl Iterator<Item = (T::Id, &T)> + '_ {
        self.ids().zip(&self.items)
    }

    /// Registers every entry of `values`, in order.
    pub fn extend(
        &mut self,
        values: impl IntoIterator<Item = T>,
    ) -> Result<(), DuplicateName> {
        for value in values {
            self.insert(value)
                .map_err(|value| DuplicateName(value.name().to_owned()))?;
        }
        Ok(())
    }
}

impl<T: RegistryObject> TryFrom<Vec<T>> for Registry<T> {
    type Error = DuplicateName;

    fn try_from(values: Vec<T>) -> Result<Self, Self::Error> {
        let mut this = Self::new();
        this.extend(values)?;
        Ok(this)
    }
}

impl<T: RegistryObject> From<Registry<T>> for Vec<T> {
    fn from(registry: Registry<T>) -> Self {
        registry.items
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Registries {
    pub blocks: BlockRegistry,
    pub items: ItemRegistry,
    pub recipes: RecipeRegistry,
    pub tool_kinds: ToolKindRegistry,
    pub tiers: TierRegistry,
}
