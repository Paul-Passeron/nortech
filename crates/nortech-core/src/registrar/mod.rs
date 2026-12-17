use std::{
    collections::{BTreeSet, HashSet},
    fs::read_to_string,
    path::Path,
};

use ron::extensions::Extensions;

use crate::{
    entities::{
        BlockEntityType, crafting_table::CraftingTable, furnace::Furnace,
        greeter::Greeter,
    },
    registrar::error::RegistrarError,
    registry::{
        Registries, Registry, RegistryObject,
        blocks::{BlockDef, BlockRegistry, RawBlockDef, RawBlockRegistry},
        entities::{BlockEntityTypeEntry, BlockEntityTypeRegistry},
        items::{ItemDef, ItemRegistry, RawItemDef, RawItemRegistry},
        recipes::{RawRecipe, RawRecipeRegistry, Recipe, RecipeRegistry},
        tiers::{TierDef, TierRegistry},
        tool_kinds::{ToolKindDef, ToolKindRegistry},
        world_gen::{WorldGenEntry, WorldGenRegistry},
    },
    world_gen::{
        WorldGen, WorldGenConfig,
        noise_gen::{self, NoiseGen},
        superflat::{self, Superflat},
    },
};

pub mod error;

#[cfg(test)]
mod test;

pub struct Registrar {
    blocks: RawBlockRegistry,
    items: RawItemRegistry,
    recipes: RawRecipeRegistry,
    tool_kinds: ToolKindRegistry,
    tiers: TierRegistry,
    entities: BlockEntityTypeRegistry,
    world_gens: WorldGenRegistry,
}

pub struct Regs {
    pub registries: Registries,
    pub entities: BlockEntityTypeRegistry,
    pub world_gens: WorldGenRegistry,
}

fn read_ron<T: for<'de> serde::Deserialize<'de>>(
    path: impl AsRef<Path>,
) -> Result<T, RegistrarError> {
    let options = ron::Options::default().with_default_extension(
        Extensions::IMPLICIT_SOME.union(Extensions::UNWRAP_VARIANT_NEWTYPES),
    );
    let s = read_to_string(path).map_err(RegistrarError::Io)?;
    options.from_str(&s).map_err(RegistrarError::Parse)
}

/// Prefixes `name` with `namespace`, unless it already has one.
fn add_namespace(namespace: &str, name: &mut String) {
    if !name.contains(':') {
        *name = format!("{namespace}:{name}");
    }
}

/// Reads the config of a world generator. Block names without a namespace get
/// `namespace`.
pub(crate) fn read_world_gen_config<
    C: WorldGenConfig + for<'de> serde::Deserialize<'de>,
>(
    namespace: &str,
    path: impl AsRef<Path>,
) -> Result<C, RegistrarError> {
    let mut config: C = read_ron(path)?;
    for name in config.block_names_mut() {
        add_namespace(namespace, name);
    }
    Ok(config)
}

/// Reports every block `config` names that isn't in `blocks`.
fn check_world_gen_config(
    config: &impl WorldGenConfig,
    blocks: &BlockRegistry,
) -> Result<(), Vec<RegistrarError>> {
    let unknown: BTreeSet<_> = config
        .block_names()
        .filter(|name| blocks.get_id(name).is_none())
        .collect();
    if unknown.is_empty() {
        return Ok(());
    }
    Err(unknown.into_iter().map(RegistrarError::unknown::<BlockDef>).collect())
}

trait Namespaceable {
    fn mut_name(&mut self) -> &mut String;

    fn mut_refs(&mut self) -> Vec<&mut String> {
        vec![]
    }

    fn in_registrar(registrar: &Registrar, name: &str) -> bool;
}

impl Namespaceable for RawBlockDef {
    fn mut_name(&mut self) -> &mut String {
        &mut self.name
    }

    fn mut_refs(&mut self) -> Vec<&mut String> {
        [
            self.item.as_mut(),
            self.texture.as_mut(),
            self.entity.as_mut(),
            self.tool.as_mut(),
            self.tier.as_mut(),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    fn in_registrar(registrar: &Registrar, name: &str) -> bool {
        registrar.blocks.get_id(name).is_some()
    }
}

impl Namespaceable for RawItemDef {
    fn mut_name(&mut self) -> &mut String {
        &mut self.name
    }

    fn mut_refs(&mut self) -> Vec<&mut String> {
        [
            self.block.as_mut(),
            Some(&mut self.texture),
            self.tool_kind.as_mut(),
            self.tier.as_mut(),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    fn in_registrar(registrar: &Registrar, name: &str) -> bool {
        registrar.items.get_id(name).is_some()
    }
}

impl Namespaceable for TierDef {
    fn mut_name(&mut self) -> &mut String {
        &mut self.name
    }

    fn in_registrar(registrar: &Registrar, name: &str) -> bool {
        registrar.tiers.get_id(name).is_some()
    }
}

impl Namespaceable for ToolKindDef {
    fn mut_name(&mut self) -> &mut String {
        &mut self.name
    }

    fn in_registrar(registrar: &Registrar, name: &str) -> bool {
        registrar.tool_kinds.get_id(name).is_some()
    }
}

impl Namespaceable for RawRecipe {
    fn mut_name(&mut self) -> &mut String {
        match self {
            Self::Smelting(recipe) => &mut recipe.name,
            Self::Shaped(recipe) => &mut recipe.name,
            Self::Shapeless(recipe) => &mut recipe.name,
        }
    }

    fn mut_refs(&mut self) -> Vec<&mut String> {
        match self {
            Self::Smelting(recipe) => {
                vec![&mut recipe.input.0, &mut recipe.output.0]
            }
            Self::Shaped(recipe) => {
                recipe.keys.values_mut().chain([&mut recipe.result.0]).collect()
            }
            Self::Shapeless(recipe) => recipe
                .ingredients
                .iter_mut()
                .chain([&mut recipe.result.0])
                .collect(),
        }
    }

    fn in_registrar(registrar: &Registrar, name: &str) -> bool {
        registrar.recipes.get_id(name).is_some()
    }
}

struct RawRegistries {
    blocks: Vec<RawBlockDef>,
    items: Vec<RawItemDef>,
    tiers: Vec<TierDef>,
    tool_kinds: Vec<ToolKindDef>,
    recipes: Vec<RawRecipe>,
}

impl Registrar {
    pub fn new() -> Self {
        Self {
            blocks: RawBlockRegistry::with_air(),
            items: Registry::new(),
            recipes: Registry::new(),
            tool_kinds: Registry::new(),
            tiers: Registry::new(),
            entities: Registry::new(),
            world_gens: Registry::new(),
        }
    }

    pub fn add_data_dir(
        &mut self,
        namespace: impl Into<String>,
        dir: impl AsRef<Path>,
    ) -> Result<(), Vec<RegistrarError>> {
        let p = dir.as_ref();
        if !p.exists() {
            return Err(vec![RegistrarError::DataDirNotFound(p.to_path_buf())]);
        }

        let namespace = namespace.into();
        let mut errs = vec![];

        let raws = self.collect_raw_registries(p, namespace, &mut errs);

        self.finish_add_data_dir(errs, raws)
    }

    pub fn register_entity<Ty: BlockEntityType>(
        &mut self,
        namespace: impl Into<String>,
        name: impl Into<String>,
        ty: Ty,
    ) -> Result<(), RegistrarError> {
        self.entities
            .insert(BlockEntityTypeEntry {
                name: format!("{}:{}", namespace.into(), name.into()),
                ty: Box::new(ty),
            })
            .map_err(|entry| {
                RegistrarError::duplicate::<BlockEntityTypeEntry>(entry.name)
            })?;
        Ok(())
    }

    pub fn register_world_gen<G: WorldGen + 'static>(
        &mut self,
        namespace: impl Into<String>,
        name: impl Into<String>,
        builder: impl Fn(u32, &Registries) -> G + 'static,
    ) -> Result<(), RegistrarError> {
        let name = format!("{}:{}", namespace.into(), name.into());
        self.world_gens.insert_world_gen(name, builder).map_err(|entry| {
            RegistrarError::duplicate::<WorldGenEntry>(entry.name())
        })?;
        Ok(())
    }

    fn get_raw_in_data_dir<T>(
        &self,
        namespace: &str,
        path: impl AsRef<Path>,
        errs: &mut Vec<RegistrarError>,
    ) -> Vec<T>
    where
        T: Namespaceable + RegistryObject + for<'de> serde::Deserialize<'de>,
    {
        let mut names = HashSet::new();
        let mut raws: Vec<T> = raws(path, errs);

        for raw in &mut raws {
            for r in raw.mut_refs() {
                add_namespace(namespace, r);
            }

            let name = raw.mut_name();
            if name.contains(':') {
                errs.push(RegistrarError::InvalidObjectName(name.clone()));
                continue;
            }
            *name = format!("{namespace}:{name}");

            if !names.insert(name.as_str()) || T::in_registrar(self, name) {
                errs.push(RegistrarError::duplicate::<T>(name.clone()));
            }
        }

        raws
    }

    fn finish_add_data_dir(
        &mut self,
        errs: Vec<RegistrarError>,
        raws: RawRegistries,
    ) -> Result<(), Vec<RegistrarError>> {
        if !errs.is_empty() {
            return Err(errs);
        }
        self.extend_raw_registries(raws);
        Ok(())
    }

    fn extend_raw_registries(&mut self, raws: RawRegistries) {
        // The unwraps are fine since the blocks are checked when building
        // `RawRegistries`
        self.blocks.extend(raws.blocks).unwrap();
        self.items.extend(raws.items).unwrap();
        self.tiers.extend(raws.tiers).unwrap();
        self.tool_kinds.extend(raws.tool_kinds).unwrap();
        self.recipes.extend(raws.recipes).unwrap();
    }

    fn collect_raw_registries(
        &self,
        p: &Path,
        namespace: String,
        errs: &mut Vec<RegistrarError>,
    ) -> RawRegistries {
        // First, we collect raw registries, namespaced
        let blocks = self.get_raw_in_data_dir::<RawBlockDef>(
            &namespace,
            p.join("blocks.ron"),
            errs,
        );
        let items = self.get_raw_in_data_dir::<RawItemDef>(
            &namespace,
            p.join("items.ron"),
            errs,
        );
        let tiers = self.get_raw_in_data_dir::<TierDef>(
            &namespace,
            p.join("tiers.ron"),
            errs,
        );
        let tool_kinds = self.get_raw_in_data_dir::<ToolKindDef>(
            &namespace,
            p.join("tool_kinds.ron"),
            errs,
        );
        let recipes = self.get_raw_in_data_dir::<RawRecipe>(
            &namespace,
            p.join("recipes.ron"),
            errs,
        );
        RawRegistries { blocks, items, tiers, tool_kinds, recipes }
    }

    #[allow(clippy::option_option)]
    fn lookup<T>(
        r: &Registry<T>,
        query: Option<&str>,
        errs: &mut Vec<RegistrarError>,
    ) -> Option<Option<T::Id>>
    where
        T: RegistryObject,
    {
        match lookup_registry(r, query) {
            Ok(x) => Some(x),
            Err(err) => {
                errs.push(err);
                None
            }
        }
    }

    fn get_block_reg(
        &self,
        errs: &mut Vec<RegistrarError>,
    ) -> Registry<BlockDef> {
        // Air comes from the raw registry, like every other block.
        let mut block_reg = BlockRegistry::new();
        for (_, block) in self.blocks.iter() {
            let Some(block_def) = self.get_block_def(errs, block) else {
                continue;
            };

            match block_reg
                .insert(block_def)
                .map_err(|err| RegistrarError::duplicate::<BlockDef>(err.name))
            {
                Ok(_id) => (),
                Err(err) => errs.push(err),
            }
        }
        block_reg
    }

    fn get_block_def(
        &self,
        errs: &mut Vec<RegistrarError>,
        block: &RawBlockDef,
    ) -> Option<BlockDef> {
        let item = Self::lookup(&self.items, block.item.as_deref(), errs);
        let entity =
            Self::lookup(&self.entities, block.entity.as_deref(), errs);
        let tool = Self::lookup(&self.tool_kinds, block.tool.as_deref(), errs);
        let tier = Self::lookup(&self.tiers, block.tier.as_deref(), errs);
        Some(BlockDef {
            name: block.name.clone(),
            solid: block.solid,
            texture: block.texture.clone(),
            item: item?,
            entity: entity?,
            seethrough: block.seethrough,
            hardness: block.hardness,
            tool: tool?,
            tier: tier?,
        })
    }

    fn get_item_def(
        &self,
        errs: &mut Vec<RegistrarError>,
        item: &RawItemDef,
    ) -> Option<ItemDef> {
        // Every lookup runs before any `?`, so each bad reference is reported.
        let block = Self::lookup(&self.blocks, item.block.as_deref(), errs);
        let tool_kind =
            Self::lookup(&self.tool_kinds, item.tool_kind.as_deref(), errs);
        let tier = Self::lookup(&self.tiers, item.tier.as_deref(), errs);

        Some(ItemDef {
            name: item.name.clone(),
            default_stack_size: item.default_stack_size,
            block: block?,
            texture: item.texture.clone(),
            fuel: item.fuel,
            tool_kind: tool_kind?,
            speed_multiplier: item.speed_multiplier.max(1e-6),
            tier: tier?,
        })
    }

    fn get_item_reg(
        &self,
        errs: &mut Vec<RegistrarError>,
    ) -> Registry<ItemDef> {
        let mut item_reg = ItemRegistry::new();
        for (_, item) in self.items.iter() {
            let Some(item_def) = self.get_item_def(errs, item) else {
                continue;
            };

            if let Err(err) = item_reg
                .insert(item_def)
                .map_err(|err| RegistrarError::duplicate::<ItemDef>(err.name))
            {
                errs.push(err);
            }
        }
        item_reg
    }

    fn get_recipe_reg(
        &self,
        errs: &mut Vec<RegistrarError>,
    ) -> Registry<Recipe> {
        let mut recipe_reg = RecipeRegistry::new();
        for (_, recipe) in self.recipes.iter() {
            let Some(recipe) = self.get_recipe(errs, recipe) else {
                continue;
            };

            if let Err(err) = recipe_reg.insert(recipe).map_err(|err| {
                RegistrarError::duplicate::<Recipe>(err.name().to_owned())
            }) {
                errs.push(err);
            }
        }
        recipe_reg
    }

    fn get_recipe(
        &self,
        errs: &mut Vec<RegistrarError>,
        recipe: &RawRecipe,
    ) -> Option<Recipe> {
        let Some(recipe) = recipe.resolve(&self.blocks, &self.items) else {
            errs.push(RegistrarError::InvalidRecipe(recipe.name().to_owned()));
            return None;
        };
        Some(recipe)
    }

    pub fn link(self) -> Result<Regs, Vec<RegistrarError>> {
        let mut errs = vec![];

        let block_reg = self.get_block_reg(&mut errs);
        let item_reg = self.get_item_reg(&mut errs);
        let recipe_reg = self.get_recipe_reg(&mut errs);

        if !errs.is_empty() {
            return Err(errs);
        }

        Ok(Regs {
            registries: Registries {
                blocks: block_reg,
                items: item_reg,
                recipes: recipe_reg,
                tool_kinds: self.tool_kinds,
                tiers: self.tiers,
            },
            entities: self.entities,
            world_gens: self.world_gens,
        })
    }
}

impl Default for Registrar {
    fn default() -> Self {
        Self::new()
    }
}

fn raws<T>(path: impl AsRef<Path>, errs: &mut Vec<RegistrarError>) -> Vec<T>
where
    T: Namespaceable + for<'de> serde::Deserialize<'de>,
{
    match read_ron(path) {
        Ok(raws) => return raws,
        Err(RegistrarError::Io(err))
            if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => errs.push(err),
    }
    vec![]
}

fn lookup_registry<T: RegistryObject>(
    r: &Registry<T>,
    query: Option<&str>,
) -> Result<Option<T::Id>, RegistrarError> {
    let Some(name) = query else {
        return Ok(None);
    };
    let Some(id) = r.get_id(name) else {
        return Err(RegistrarError::unknown::<T>(name));
    };
    Ok(Some(id))
}

pub fn get_linked_registries(
    data_dir: impl AsRef<Path>,
) -> Result<Regs, Vec<RegistrarError>> {
    let mut r = Registrar::new();
    let data_dir = data_dir.as_ref();
    r.add_data_dir("nortech", data_dir)?;
    r.register_entity("nortech", "greeter", Greeter).map_err(|x| vec![x])?;
    r.register_entity("nortech", "furnace", Furnace).map_err(|x| vec![x])?;
    r.register_entity("nortech", "crafting_table", CraftingTable)
        .map_err(|x| vec![x])?;

    let noise: noise_gen::Config =
        read_world_gen_config("nortech", data_dir.join("world_gen/noise.ron"))
            .map_err(|x| vec![x])?;
    let noise_config = noise.clone();
    r.register_world_gen("nortech", "noise", move |seed, _| {
        NoiseGen::new(seed, noise_config.clone())
    })
    .map_err(|x| vec![x])?;

    let superflat: superflat::Config = read_world_gen_config(
        "nortech",
        data_dir.join("world_gen/superflat.ron"),
    )
    .map_err(|x| vec![x])?;
    let superflat_config = superflat.clone();
    r.register_world_gen("nortech", "superflat", move |_, _| {
        Superflat::new(superflat_config.clone())
    })
    .map_err(|x| vec![x])?;

    let regs = r.link()?;
    check_world_gen_config(&noise, &regs.registries.blocks)?;
    check_world_gen_config(&superflat, &regs.registries.blocks)?;
    Ok(regs)
}

pub fn asset_path(texture: &str) -> String {
    texture.rsplit_once(':').map_or_else(
        || texture.to_owned(),
        |(namespace, path)| format!("{namespace}://{path}"),
    )
}
