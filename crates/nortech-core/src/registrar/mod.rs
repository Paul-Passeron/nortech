use std::{collections::HashSet, fs::read_to_string, path::Path};

use ron::extensions::Extensions;

use crate::{
    registrar::error::RegistrarError,
    registry::{
        Registries, Registry, RegistryObject,
        blocks::RawBlockDef,
        entities::BlockEntityTypeRegistry,
        items::{RawItemDef, RawItemRegistry},
        recipes::{RawRecipe, RawRecipeRegistry},
        tiers::{TierDef, TierRegistry},
        tool_kinds::{ToolKindDef, ToolKindRegistry},
    },
};

pub mod error;

#[derive(Debug, Clone)]
pub struct Registrar {
    blocks: Vec<RawBlockDef>,
    block_names: HashSet<String>,

    items: RawItemRegistry,
    recipes: RawRecipeRegistry,
    tool_kinds: ToolKindRegistry,
    tiers: TierRegistry,
}

type Regs = (Registries, BlockEntityTypeRegistry);

fn read_ron<T: for<'de> serde::Deserialize<'de>>(
    path: impl AsRef<Path>,
) -> Result<T, RegistrarError> {
    let options = ron::Options::default().with_default_extension(
        Extensions::IMPLICIT_SOME.union(Extensions::UNWRAP_VARIANT_NEWTYPES),
    );
    let s = read_to_string(path).map_err(RegistrarError::Io)?;
    options.from_str(&s).map_err(RegistrarError::Parse)
}

trait Namespaceable {
    fn mut_name(&mut self) -> &mut String;

    fn in_registrar(registrar: &Registrar, name: &str) -> bool;
}

impl Namespaceable for RawBlockDef {
    fn mut_name(&mut self) -> &mut String {
        &mut self.name
    }

    fn in_registrar(registrar: &Registrar, name: &str) -> bool {
        registrar.block_names.contains(name)
    }
}

impl Namespaceable for RawItemDef {
    fn mut_name(&mut self) -> &mut String {
        &mut self.name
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
            RawRecipe::Smelting(recipe) => &mut recipe.name,
            RawRecipe::Shaped(recipe) => &mut recipe.name,
            RawRecipe::Shapeless(recipe) => &mut recipe.name,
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
            blocks: Vec::new(),
            block_names: HashSet::new(),
            items: Registry::new(),
            recipes: Registry::new(),
            tool_kinds: Registry::new(),
            tiers: Registry::new(),
        }
    }

    pub fn snapshot<T, Err>(
        &mut self,
        f: impl Fn(&mut Self) -> Result<T, Err>,
    ) -> Result<T, Err> {
        // TODO: Maybe try to use the monotonicity of the registries instead of
        // cloning them (Discard every registry greater than the current one)
        let mut this = self.clone();
        let res = f(&mut this)?;
        *self = this;
        Ok(res)
    }

    fn get_raw_in_data_dir<T>(
        &self,
        namespace: &str,
        path: impl AsRef<Path>,
        errs: &mut Vec<RegistrarError>,
    ) -> Vec<T>
    where
        T: Namespaceable + for<'de> serde::Deserialize<'de>,
    {
        let mut names = HashSet::new();
        let mut raws: Vec<T> = match read_ron(path) {
            Ok(raws) => raws,
            Err(err) => {
                return match err {
                    RegistrarError::Io(_) => vec![],
                    err => {
                        errs.push(err);
                        vec![]
                    }
                };
            }
        };

        for raw in &mut raws {
            let name = raw.mut_name();
            if name.contains(":") {
                errs.push(RegistrarError::InvalidObjectName(name.clone()));
                return vec![];
            }
            *name = format!("{namespace}:{name}");

            if !names.insert(name.as_str()) || T::in_registrar(self, name) {
                errs.push(RegistrarError::duplicate::<RawBlockDef>(
                    name.clone(),
                ));
                return vec![];
            }
        }

        raws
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
        self.block_names
            .extend(raws.blocks.iter().map(RawBlockDef::name).map(Into::into));
        // The unwraps are fine since the blocks are checked when building
        // `RawRegistries`
        self.blocks.extend(raws.blocks);
        self.items.extend(raws.items).unwrap();
        self.tiers.extend(raws.tiers).unwrap();
        self.tool_kinds.extend(raws.tool_kinds).unwrap();
        self.recipes.extend(raws.recipes).unwrap();
    }

    fn collect_raw_registries(
        &mut self,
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

    pub fn link(self) -> Result<Regs, Vec<RegistrarError>> {
        todo!()
    }
}
