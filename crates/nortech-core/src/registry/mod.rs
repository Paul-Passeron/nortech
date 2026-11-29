use std::{collections::HashMap, fmt, hash::Hash};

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

pub trait RegistryObject {
    fn name(&self) -> &str;
}

impl RegistryObject for BlockDef {
    fn name(&self) -> &str {
        &self.name
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Registry<T: RegistryObject> {
    items: Vec<T>,
    name_to_id: HashMap<String, u32>,
}

impl<T: RegistryObject> Registry<T> {
    pub fn new() -> Self {
        Self { items: Vec::new(), name_to_id: HashMap::new() }
    }

    pub fn insert(&mut self, value: T) -> Result<u32, T> {
        let id = self.items.len() as u32;
        let name = value.name();
        if self.name_to_id.contains_key(name) {
            return Err(value);
        }
        self.name_to_id.insert(name.to_owned(), id);
        self.items.push(value);
        Ok(id)
    }

    pub fn get(&self, name: &str) -> Option<&T> {
        let id = self.get_id(name)?;
        self.get_from_id(id)
    }

    pub fn get_from_id(&self, id: u32) -> Option<&T> {
        self.items.get(id as usize)
    }

    pub fn get_id(&self, name: &str) -> Option<u32> {
        self.name_to_id.get(name).copied()
    }
}

impl<T: RegistryObject> Default for Registry<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// Block registry. Air is always registered first, so its id is
/// `BlockId::AIR`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Vec<BlockDef>", into = "Vec<BlockDef>")]
pub struct BlockRegistry(Registry<BlockDef>);

pub struct DuplicateName;

impl fmt::Display for DuplicateName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Duplicate name")
    }
}

impl TryFrom<Vec<BlockDef>> for BlockRegistry {
    type Error = DuplicateName;

    fn try_from(value: Vec<BlockDef>) -> Result<Self, Self::Error> {
        let mut this = Self::new();
        for def in value {
            this.insert(def).map_err(|_| DuplicateName)?;
        }
        Ok(this)
    }
}

impl From<BlockRegistry> for Vec<BlockDef> {
    fn from(val: BlockRegistry) -> Self {
        val.0.items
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
        let id = self.0.insert(value)?;
        Ok(BlockId(u16::try_from(id).expect("too many blocks registered")))
    }

    pub fn get(&self, name: &str) -> Option<&BlockDef> {
        self.0.get(name)
    }

    pub fn get_from_id(&self, id: BlockId) -> Option<&BlockDef> {
        self.0.get_from_id(u32::from(id.0))
    }

    pub fn get_id(&self, name: &str) -> Option<BlockId> {
        // Every stored id fits in a u16, as `insert` checks it.
        self.0.get_id(name).map(|id| BlockId(id as u16))
    }

    pub fn get_all_blocks(&self) -> impl Iterator<Item = BlockId> + '_ {
        let max_id =
            u16::try_from(self.0.items.len()).expect("Too many blocks");
        (0..max_id).map(BlockId)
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
