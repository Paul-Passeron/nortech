use std::{collections::HashMap, fmt};

use serde::{Deserialize, Serialize};

use crate::BlockId;

const fn default_solid() -> bool {
    true
}

// TOOD: When the game gets there, add more fields, like the hardness of
// the block, or if it drops or not, ...
#[derive(Debug, Clone, Hash, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockDef {
    pub name: String,

    #[serde(default = "default_solid")]
    pub solid: bool,

    // TODO: Maybe have the texture be a path to the actual texture, the atlas
    // being stitched dynamically and resolved that way
    /// `None` for blocks that are never rendered, like air.

    #[serde(default)]
    pub texture: Option<String>,
}

/// Numeric id handed out by a `Registry`, in registration order starting at
/// 0. Implemented by compact id types like `BlockId`.
pub trait RegistryId: Copy {
    /// The id at position `index`, or `None` if it doesn't fit in the type.
    fn from_index(index: usize) -> Option<Self>;
    /// Position of this id in its registry.
    fn index(self) -> usize;
}

impl RegistryId for BlockId {
    fn from_index(index: usize) -> Option<Self> {
        u16::try_from(index).ok().map(Self)
    }

    fn index(self) -> usize {
        usize::from(self.0)
    }
}

/// Something stored in a `Registry`. Its name is its stable identity, its id
/// is assigned at registration.
pub trait RegistryObject {
    type Id: RegistryId;

    fn name(&self) -> &str;
}

impl RegistryObject for BlockDef {
    type Id = BlockId;

    fn name(&self) -> &str {
        &self.name
    }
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

/// Name -> id mapping for `T`. Ids are given in registration order, so the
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

impl<T: RegistryObject> Default for Registry<T> {
    fn default() -> Self {
        Self::new()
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

/// Block registry. Air is always registered first, so its id is
/// `BlockId::AIR`.
///
/// Serialized as the list of blocks *without* air, which is the format of the
/// registry file. Deserializing adds air back first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Vec<BlockDef>", into = "Vec<BlockDef>")]
pub struct BlockRegistry(Registry<BlockDef>);

impl TryFrom<Vec<BlockDef>> for BlockRegistry {
    type Error = DuplicateName;

    fn try_from(blocks: Vec<BlockDef>) -> Result<Self, Self::Error> {
        let mut this = Self::new();
        this.0.extend(blocks)?;
        Ok(this)
    }
}

impl From<BlockRegistry> for Vec<BlockDef> {
    fn from(registry: BlockRegistry) -> Self {
        // Air is added back by `BlockRegistry::new` when deserializing.
        Self::from(registry.0).into_iter().skip(1).collect()
    }
}

impl BlockRegistry {
    /// Returns a registry containing only air.
    pub fn new() -> Self {
        let mut this = Self(Registry::new());
        let air = BlockDef { name: "air".into(), solid: false, texture: None };
        let id = this.insert(air).unwrap();
        debug_assert_eq!(id, BlockId::AIR);
        this
    }

    pub fn insert(&mut self, value: BlockDef) -> Result<BlockId, BlockDef> {
        self.0.insert(value)
    }

    pub fn get(&self, name: &str) -> Option<&BlockDef> {
        self.0.get(name)
    }

    pub fn get_from_id(&self, id: BlockId) -> Option<&BlockDef> {
        self.0.get_from_id(id)
    }

    pub fn get_id(&self, name: &str) -> Option<BlockId> {
        self.0.get_id(name)
    }

    /// Every block id, air included, in id order.
    pub fn get_all_blocks(&self) -> impl Iterator<Item = BlockId> + '_ {
        self.0.ids()
    }

    /// Every block with its id, air included, in id order.
    pub fn iter(&self) -> impl Iterator<Item = (BlockId, &BlockDef)> + '_ {
        self.0.iter()
    }
}

fn regular_block(
    name: impl Into<String>,
    texture: impl Into<String>,
) -> BlockDef {
    BlockDef { name: name.into(), solid: true, texture: Some(texture.into()) }
}

impl Default for BlockRegistry {
    fn default() -> Self {
        let mut this = Self::new();
        this.insert(regular_block("dirt", "textures/blocks/dirt.png")).unwrap();
        this.insert(regular_block("stone", "textures/blocks/stone.png"))
            .unwrap();
        this.insert(regular_block("grass", "textures/blocks/grass.png"))
            .unwrap();
        this
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn ids_follow_registration_order() {
        let registry = BlockRegistry::default();
        let names: Vec<_> =
            registry.iter().map(|(_, def)| def.name.as_str()).collect();
        assert_eq!(names, ["air", "dirt", "stone", "grass"]);
        for (id, def) in registry.iter() {
            assert_eq!(registry.get_id(&def.name), Some(id));
            assert_eq!(registry.get_from_id(id), Some(def));
        }
        assert_eq!(registry.get_id("air"), Some(BlockId::AIR));
    }

    #[test]
    fn duplicate_names_are_refused() {
        let mut registry = BlockRegistry::new();
        let stone = regular_block("stone", "a.png");
        assert!(registry.insert(stone.clone()).is_ok());
        assert_eq!(registry.insert(stone.clone()), Err(stone.clone()));

        let err = BlockRegistry::try_from(vec![stone.clone(), stone]);
        assert_eq!(err, Err(DuplicateName("stone".into())));
    }

    #[test]
    fn air_cannot_be_redefined() {
        let air = BlockDef { name: "air".into(), solid: true, texture: None };
        let err = BlockRegistry::try_from(vec![air]);
        assert_eq!(err, Err(DuplicateName("air".into())));
    }

    #[test]
    fn serialized_without_air() {
        let blocks: Vec<BlockDef> = BlockRegistry::default().into();
        assert!(blocks.iter().all(|def| def.name != "air"));
        assert_eq!(blocks.len(), 3);
    }

    #[test]
    fn serde_round_trip() {
        let registry = BlockRegistry::default();
        let bytes = bincode::serialize(&registry).unwrap();
        let back: BlockRegistry = bincode::deserialize(&bytes).unwrap();
        assert_eq!(back, registry);
    }

    #[test]
    fn unknown_names_and_ids() {
        let registry = BlockRegistry::default();
        assert_eq!(registry.get_id("nope"), None);
        assert_eq!(registry.get_from_id(BlockId(999)), None);
    }
}
