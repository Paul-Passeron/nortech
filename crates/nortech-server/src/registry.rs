use std::{collections::HashMap, fs::read_to_string, path::Path};

use nortech_core::{
    entities::greeter::Greeter,
    registry::{
        Registries,
        blocks::{BlockDef, BlockRegistry, RawBlockDef},
        entities::{BlockEntityTypeEntry, BlockEntityTypeRegistry},
        items::{ItemDef, ItemId, ItemRegistry, RawItemDef},
    },
};
use ron::extensions::Extensions;

#[derive(Debug)]
pub enum RegistryError {
    Io(std::io::Error),
    Parse(ron::error::SpannedError),
    Item(String),
    Block(String),
    BlockEntity(String),
}

pub fn registry_from_ron_file(
    path: impl AsRef<Path>,
) -> Result<BlockRegistry, RegistryError> {
    let s = read_to_string(path).map_err(RegistryError::Io)?;
    let options = ron::Options::default()
        .with_default_extension(Extensions::IMPLICIT_SOME);
    options.from_str(&s).map_err(RegistryError::Parse)
}

pub fn get_linked_registries(
    blocks_path: impl AsRef<Path>,
    items_path: impl AsRef<Path>,
) -> Result<(Registries, BlockEntityTypeRegistry), RegistryError> {
    let options = ron::Options::default()
        .with_default_extension(Extensions::IMPLICIT_SOME);

    let blocks_file = read_to_string(blocks_path).map_err(RegistryError::Io)?;
    let blocks: Vec<RawBlockDef> =
        options.from_str(&blocks_file).map_err(RegistryError::Parse)?;

    let items_file = read_to_string(items_path).map_err(RegistryError::Io)?;
    let items: Vec<RawItemDef> =
        options.from_str(&items_file).map_err(RegistryError::Parse)?;
    let item_map: HashMap<_, _> =
        items.iter().enumerate().map(|(i, def)| (&def.name, i)).collect();

    let mut block_reg = BlockRegistry::new();
    let mut item_reg = ItemRegistry::new();
    let mut entities = BlockEntityTypeRegistry::new();

    entities
        .insert(BlockEntityTypeEntry {
            name: "greeter".to_owned(),
            ty: Box::new(Greeter),
        })
        .map_err(|err| RegistryError::BlockEntity(err.name))?;

    for block in &blocks {
        let item = if let Some(name) = block.item.as_ref() {
            match item_map.get(name) {
                Some(id) => Some(ItemId(*id as u16)),
                None => {
                    eprintln!(
                        "Missing item `{name}` in block `{}` def.",
                        block.name
                    );
                    None
                }
            }
        } else {
            None
        };

        let entity = if let Some(name) = block.entity.as_ref() {
            match entities.get_id(name) {
                Some(id) => Some(id),
                None => {
                    eprintln!(
                        "Missing entity `{name}` in block `{}`'s def.",
                        block.name
                    );
                    None
                }
            }
        } else {
            None
        };

        let block_def = BlockDef {
            name: block.name.clone(),
            solid: block.solid,
            texture: block.texture.clone(),
            item,
            entity,
        };

        block_reg
            .registry_mut()
            .insert(block_def)
            .map_err(|err| RegistryError::Block(err.name))?;
    }

    for item in &items {
        let block = if let Some(name) = item.block.as_ref() {
            if let Some(id) = block_reg.registry().get_id(name) {
                Some(id)
            } else {
                eprintln!(
                    "Missing block `{name}` in item `{}`'s def.",
                    item.name
                );
                None
            }
        } else {
            None
        };

        let item_def = ItemDef {
            name: item.name.clone(),
            default_stack_size: item.default_stack_size,
            block,
            texture: item.texture.clone(),
        };

        item_reg
            .insert(item_def)
            .map_err(|err| RegistryError::Item(err.name))?;
    }

    Ok((Registries { blocks: block_reg, items: item_reg }, entities))
}
