use std::collections::HashMap;

use crate::{BlockId, registry::blocks::BlockRegistry};

/// Texture layer used for blocks unknown to the registry, and for textures
/// that failed to load.
pub const MISSING_TEXTURE_LAYER: u32 = 0;

pub struct BlockTextures {
    textures: HashMap<BlockId, Option<u32>>,

    /// Texture paths in layer order, starting at layer
    /// `MISSING_TEXTURE_LAYER + 1`.
    paths: Vec<String>,
}

impl BlockTextures {
    pub fn from_registry(registry: &BlockRegistry) -> Self {
        let mut textures = HashMap::new();
        let mut paths = Vec::new();
        for block in registry.get_all_blocks() {
            // We know for a fact that it is in the registry
            let info = registry.get_from_id(block).unwrap();

            // Only bump index if there is a texture
            let texture = info.texture.as_ref().map(|path| {
                if let Some((namespace, path)) = path.rsplit_once(":") {
                    paths.push(format!("{namespace}://{path}"));
                } else {
                    paths.push(path.clone());
                }
                MISSING_TEXTURE_LAYER + paths.len() as u32
            });
            textures.insert(block, texture);
        }
        Self { textures, paths }
    }

    /// Texture paths in layer order. The first path is for layer
    /// `MISSING_TEXTURE_LAYER + 1`.
    pub fn layer_paths(&self) -> &[String] {
        &self.paths
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureLookup {
    Some(u32),
    None,
    Missing,
}

impl BlockTextures {
    pub fn get(&self, block: BlockId) -> TextureLookup {
        match self.textures.get(&block) {
            Some(Some(id)) => TextureLookup::Some(*id),
            Some(None) => TextureLookup::None,
            None => TextureLookup::Missing,
        }
    }
}
