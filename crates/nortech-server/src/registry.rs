use std::{any::type_name, fs::read_to_string, path::Path};

use nortech_core::{
    entities::{
        crafting_table::CraftingTable, furnace::Furnace, greeter::Greeter,
    },
    registry::{
        DuplicateName, Registries, Registry, RegistryObject,
        blocks::{BlockDef, BlockRegistry, RawBlockDef},
        entities::{BlockEntityTypeEntry, BlockEntityTypeRegistry},
        items::{ItemDef, ItemRegistry, RawItemDef, RawItemRegistry},
        recipes::{RawRecipe, RawRecipeRegistry, Recipe, RecipeRegistry},
        tiers::TierRegistry,
        tool_kinds::ToolKindRegistry,
    },
};
use ron::extensions::Extensions;

#[derive(Debug)]
pub enum RegistryError {
    Io(std::io::Error),
    Parse(ron::error::SpannedError),
    Unknown { registry: String, key: String },
    Duplicate { registry: String, key: String },
    InvalidRecipe,
}

impl RegistryError {
    pub fn unknown<T: RegistryObject>(name: impl Into<String>) -> Self {
        Self::Unknown { registry: type_name::<T>().into(), key: name.into() }
    }

    pub fn duplicate<T: RegistryObject>(name: impl Into<String>) -> Self {
        Self::Duplicate { registry: type_name::<T>().into(), key: name.into() }
    }
}

// TODO: This will be handled by a central registrar of some kind, so that the
// game, and potentially mods will be able to register their own entities, ...
pub fn get_default_entity_registry()
-> Result<BlockEntityTypeRegistry, RegistryError> {
    let mut entities = BlockEntityTypeRegistry::new();

    entities.insert_entity("greeter", Greeter).map_err(|err| {
        RegistryError::duplicate::<BlockEntityTypeEntry>(err.name)
    })?;

    entities.insert_entity("furnace", Furnace).map_err(|err| {
        RegistryError::duplicate::<BlockEntityTypeEntry>(err.name)
    })?;

    entities.insert_entity("crafting_table", CraftingTable).map_err(|err| {
        RegistryError::duplicate::<BlockEntityTypeEntry>(err.name)
    })?;

    Ok(entities)
}

fn read_ron<T: for<'de> serde::Deserialize<'de>>(
    path: impl AsRef<Path>,
) -> Result<T, RegistryError> {
    let options = ron::Options::default().with_default_extension(
        Extensions::IMPLICIT_SOME.union(Extensions::UNWRAP_VARIANT_NEWTYPES),
    );
    let s = read_to_string(path).map_err(RegistryError::Io)?;
    options.from_str(&s).map_err(RegistryError::Parse)
}

pub fn get_linked_registries(
    blocks_path: impl AsRef<Path>,
    items_path: impl AsRef<Path>,
    recipes_path: impl AsRef<Path>,
    tool_kinds_path: impl AsRef<Path>,
    tier_kinds_path: impl AsRef<Path>,
) -> Result<(Registries, BlockEntityTypeRegistry), RegistryError> {
    let blocks: Vec<RawBlockDef> = read_ron(blocks_path)?;
    let tool_kind_reg: ToolKindRegistry = read_ron(tool_kinds_path)?;
    let tier_reg: TierRegistry = read_ron(tier_kinds_path)?;
    let raw_recipes: RawRecipeRegistry =
        read_ron::<Vec<_>>(recipes_path)?.try_into().map_err(
            |err: DuplicateName| RegistryError::duplicate::<RawRecipe>(err.0),
        )?;

    let raw_items: RawItemRegistry =
        read_ron::<Vec<_>>(items_path)?.try_into().map_err(
            |err: DuplicateName| RegistryError::duplicate::<RawItemDef>(err.0),
        )?;

    let entities = get_default_entity_registry()?;

    let block_reg = get_block_reg(
        blocks,
        &tool_kind_reg,
        &tier_reg,
        &raw_items,
        &entities,
    )?;

    let item_reg =
        get_item_reg(&tool_kind_reg, &tier_reg, raw_items, &block_reg)?;

    let recipe_reg = get_recipe_reg(raw_recipes, &block_reg, &item_reg)?;

    Ok((
        Registries {
            blocks: block_reg,
            items: item_reg,
            recipes: recipe_reg,
            tool_kinds: tool_kind_reg,
            tiers: tier_reg,
        },
        entities,
    ))
}

fn get_recipe_reg(
    raw_recipes: Registry<RawRecipe>,
    block_reg: &Registry<BlockDef>,
    item_reg: &Registry<ItemDef>,
) -> Result<Registry<Recipe>, RegistryError> {
    let mut recipe_reg = RecipeRegistry::new();
    for (_, recipe) in raw_recipes.iter() {
        recipe_reg
            .insert(
                recipe
                    .resolve(block_reg, item_reg)
                    .ok_or(RegistryError::InvalidRecipe)?,
            )
            .map_err(|err| RegistryError::duplicate::<Recipe>(err.name()))?;
    }
    Ok(recipe_reg)
}

fn get_item_reg(
    tool_kind_reg: &Registry<nortech_core::registry::tool_kinds::ToolKindDef>,
    tier_reg: &Registry<nortech_core::registry::tiers::TierDef>,
    raw_items: Registry<RawItemDef>,
    block_reg: &Registry<BlockDef>,
) -> Result<Registry<ItemDef>, RegistryError> {
    let mut item_reg = ItemRegistry::new();
    for (_, item) in raw_items.iter() {
        let block = lookup_registry(block_reg, item.block.as_deref())?;
        let tool_kind =
            lookup_registry(tool_kind_reg, item.tool_kind.as_deref())?;
        let tier = lookup_registry(tier_reg, item.tier.as_deref())?;
        let item_def = ItemDef {
            name: item.name.clone(),
            default_stack_size: item.default_stack_size,
            block,
            texture: item.texture.clone(),
            fuel: item.fuel,
            tool_kind,
            speed_multiplier: item.speed_multiplier.max(1e-6),
            tier,
        };

        item_reg
            .insert(item_def)
            .map_err(|err| RegistryError::duplicate::<ItemDef>(err.name))?;
    }
    Ok(item_reg)
}

fn get_block_reg(
    blocks: Vec<RawBlockDef>,
    tool_kind_reg: &Registry<nortech_core::registry::tool_kinds::ToolKindDef>,
    tier_reg: &Registry<nortech_core::registry::tiers::TierDef>,
    raw_items: &Registry<RawItemDef>,
    entities: &Registry<BlockEntityTypeEntry>,
) -> Result<Registry<BlockDef>, RegistryError> {
    let mut block_reg = BlockRegistry::with_air();
    for block in &blocks {
        let item = lookup_registry(raw_items, block.item.as_deref())?;
        let entity = lookup_registry(entities, block.entity.as_deref())?;
        let tool = lookup_registry(tool_kind_reg, block.tool.as_deref())?;
        let tier = lookup_registry(tier_reg, block.tier.as_deref())?;

        let block_def = BlockDef {
            name: block.name.clone(),
            solid: block.solid,
            texture: block.texture.clone(),
            item,
            entity,
            seethrough: block.seethrough,
            hardness: block.hardness,
            tool,
            tier,
        };

        block_reg
            .insert(block_def)
            .map_err(|err| RegistryError::duplicate::<BlockDef>(err.name))?;
    }
    Ok(block_reg)
}

fn lookup_registry<T: RegistryObject>(
    r: &Registry<T>,
    query: Option<&str>,
) -> Result<Option<T::Id>, RegistryError> {
    let Some(name) = query else {
        return Ok(None);
    };
    let Some(id) = r.get_id(name) else {
        return Err(RegistryError::unknown::<T>(name));
    };
    Ok(Some(id))
}
