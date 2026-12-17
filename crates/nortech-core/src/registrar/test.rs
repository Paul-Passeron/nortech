use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU32, Ordering},
};

use super::*;
use crate::{
    BlockId,
    entities::{BlockCtx, BlockEntity, BlockEntityType},
    registry::blocks::AIR_NAME,
    world_gen::{
        noise_gen::Config as NoiseConfig,
        superflat::{Config as SuperflatConfig, LayerConfig, Superflat},
    },
};

/// Block entity that does nothing.
struct Dummy;

impl BlockEntity for Dummy {
    fn tick(&mut self, _ctx: &mut BlockCtx<'_>) {}

    fn save(&self) -> Vec<u8> {
        vec![]
    }
}

impl BlockEntityType for Dummy {
    fn create(&self) -> Box<dyn BlockEntity> {
        Box::new(Self)
    }

    fn load(
        &self,
        _bytes: &[u8],
    ) -> Result<Box<dyn BlockEntity>, Box<dyn Error>> {
        Ok(self.create())
    }
}

struct DataDir(PathBuf);

impl DataDir {
    fn new(files: &[(&str, &str)]) -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir()
            .join(format!("nortech-registrar-{}-{n}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        for (name, contents) in files {
            fs::write(dir.join(name), contents).unwrap();
        }
        Self(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for DataDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const STONE_BLOCK: &str = r#"[(name: "stone", item: "stone")]"#;
const STONE_ITEM: &str =
    r#"[(name: "stone", texture: "stone.png", block: "stone")]"#;

/// Registers one dir under `namespace` and links.
fn link_one(
    namespace: &str,
    files: &[(&str, &str)],
) -> Result<Regs, Vec<RegistrarError>> {
    let dir = DataDir::new(files);
    let mut r = Registrar::new();
    r.add_data_dir(namespace, dir.path())?;
    r.link()
}

fn unwrap_regs(res: Result<Regs, Vec<RegistrarError>>) -> Registries {
    match res {
        Ok(Regs { registries, .. }) => registries,
        Err(errs) => panic!("expected the registrar to link, got {errs:?}"),
    }
}

fn unwrap_errs(res: Result<Regs, Vec<RegistrarError>>) -> Vec<RegistrarError> {
    match res {
        Ok(_) => panic!("expected the registrar to fail"),
        Err(errs) => errs,
    }
}

fn is_unknown(err: &RegistrarError, name: &str) -> bool {
    matches!(err, RegistrarError::Unknown { key, .. } if key == name)
}

fn is_duplicate(err: &RegistrarError, name: &str) -> bool {
    matches!(err, RegistrarError::Duplicate { key, .. } if key == name)
}

#[test]
fn empty_registrar_has_only_air() {
    let Regs { registries: regs, entities, .. } = match Registrar::new().link()
    {
        Ok(linked) => linked,
        Err(errs) => panic!("{errs:?}"),
    };

    assert_eq!(regs.blocks.len(), 1);
    assert_eq!(regs.blocks.get_from_id(BlockId::AIR).unwrap().name, AIR_NAME);
    assert!(regs.items.is_empty());
    assert!(regs.recipes.is_empty());
    assert!(regs.tool_kinds.is_empty());
    assert!(regs.tiers.is_empty());
    assert!(entities.is_empty());
}

#[test]
fn empty_data_dir_is_fine() {
    let regs = unwrap_regs(link_one("base", &[]));

    assert_eq!(regs.blocks.len(), 1);
}

#[test]
fn missing_data_dir_is_an_error() {
    let mut r = Registrar::new();
    let missing = std::env::temp_dir().join("nortech-registrar-does-not-exist");
    let errs = r.add_data_dir("base", &missing).unwrap_err();

    assert!(matches!(
        errs.as_slice(),
        [RegistrarError::DataDirNotFound(p)] if *p == missing
    ));
}

#[test]
fn air_is_linked_once_at_id_zero() {
    let regs = unwrap_regs(link_one(
        "base",
        &[("blocks.ron", STONE_BLOCK), ("items.ron", STONE_ITEM)],
    ));

    assert_eq!(regs.blocks.len(), 2);
    assert_eq!(regs.blocks.get_id(AIR_NAME), Some(BlockId::AIR));
}

#[test]
fn definitions_get_the_namespace() {
    let regs = unwrap_regs(link_one(
        "base",
        &[
            ("blocks.ron", STONE_BLOCK),
            ("items.ron", STONE_ITEM),
            ("tool_kinds.ron", r#"[(name: "pickaxe")]"#),
            ("tiers.ron", r#"[(name: "wood", level: 1)]"#),
        ],
    ));

    assert!(regs.blocks.get_id("base:stone").is_some());
    assert!(regs.blocks.get_id("stone").is_none());
    assert!(regs.items.get_id("base:stone").is_some());
    assert!(regs.tool_kinds.get_id("base:pickaxe").is_some());
    assert!(regs.tiers.get_id("base:wood").is_some());
}

#[test]
fn unqualified_references_resolve_in_their_own_namespace() {
    let regs = unwrap_regs(link_one(
        "base",
        &[
            (
                "blocks.ron",
                r#"[(name: "ore", item: "ore", tool: "pickaxe", tier: "wood")]"#,
            ),
            (
                "items.ron",
                r#"[
                    (name: "ore", texture: "ore.png", block: "ore"),
                    (name: "pick", texture: "pick.png",
                     tool_kind: "pickaxe", tier: "wood"),
                ]"#,
            ),
            ("tool_kinds.ron", r#"[(name: "pickaxe")]"#),
            ("tiers.ron", r#"[(name: "wood", level: 1)]"#),
        ],
    ));

    let ore_block = regs.blocks.get_id("base:ore").unwrap();
    let ore_item = regs.items.get_id("base:ore").unwrap();
    let pickaxe = regs.tool_kinds.get_id("base:pickaxe");
    let wood = regs.tiers.get_id("base:wood");

    let block = regs.blocks.get_from_id(ore_block).unwrap();
    assert_eq!(block.item, Some(ore_item));
    assert_eq!(block.tool, pickaxe);
    assert_eq!(block.tier, wood);

    assert_eq!(
        regs.items.get_from_id(ore_item).unwrap().block,
        Some(ore_block)
    );

    let pick = regs.items.get("base:pick").unwrap();
    assert_eq!(pick.tool_kind, pickaxe);
    assert_eq!(pick.tier, wood);
}

#[test]
fn recipe_references_are_namespaced() {
    let regs = unwrap_regs(link_one(
        "base",
        &[
            (
                "items.ron",
                r#"[
                    (name: "ore", texture: "ore.png"),
                    (name: "ingot", texture: "ingot.png"),
                    (name: "rod", texture: "rod.png"),
                ]"#,
            ),
            (
                "recipes.ron",
                r#"[
                    Smelting(name: "smelt", input: ("ore", 1),
                             output: ("ingot", 1), processing_time: 10),
                    Shaped(name: "shaped", keys: {"I": "ingot"},
                           pattern: ["I", "I"], result: ("rod", 2)),
                    Shapeless(name: "shapeless", ingredients: ["rod"],
                              result: ("ingot", 1)),
                ]"#,
            ),
        ],
    ));

    assert_eq!(regs.recipes.len(), 3);
    let ore = regs.items.get_id("base:ore").unwrap();
    let ingot = regs.items.get_id("base:ingot").unwrap();
    let rod = regs.items.get_id("base:rod").unwrap();

    let Some(Recipe::Smelting(smelt)) = regs.recipes.get("base:smelt") else {
        panic!("expected base:smelt to be a smelting recipe");
    };
    assert_eq!(smelt.input.0, ore);
    assert_eq!(smelt.output.0, ingot);

    let Some(Recipe::Shaped(shaped)) = regs.recipes.get("base:shaped") else {
        panic!("expected base:shaped to be a shaped recipe");
    };
    assert_eq!(shaped.result.0, rod);
    assert!(shaped.pattern.iter().flatten().any(|key| *key == Some(ingot)));

    let Some(Recipe::Shapeless(shapeless)) = regs.recipes.get("base:shapeless")
    else {
        panic!("expected base:shapeless to be a shapeless recipe");
    };
    assert_eq!(shapeless.result.0, ingot);
    assert!(shapeless.ingredients.contains_key(&rod));
}

#[test]
fn block_entities_are_namespaced_and_referenced() {
    let dir = DataDir::new(&[(
        "blocks.ron",
        r#"[(name: "greeter", entity: "greeter")]"#,
    )]);
    let mut r = Registrar::new();
    r.register_entity("base", "greeter", Dummy).unwrap();
    r.add_data_dir("base", dir.path()).unwrap();
    let Regs { registries: regs, entities, .. } = r.link().unwrap();

    let greeter = entities.get_id("base:greeter");
    assert!(greeter.is_some());
    assert_eq!(regs.blocks.get("base:greeter").unwrap().entity, greeter);
}

#[test]
fn registering_an_entity_twice_is_a_duplicate() {
    let mut r = Registrar::new();
    r.register_entity("base", "greeter", Dummy).unwrap();
    let err = r.register_entity("base", "greeter", Dummy).unwrap_err();

    assert!(is_duplicate(&err, "base:greeter"));
}

#[test]
fn qualified_references_cross_namespaces() {
    let base = DataDir::new(&[(
        "items.ron",
        r#"[(name: "coal", texture: "coal.png")]"#,
    )]);
    let extra = DataDir::new(&[
        ("items.ron", r#"[(name: "dust", texture: "dust.png")]"#),
        (
            "recipes.ron",
            r#"[Shapeless(name: "dust", ingredients: ["base:coal"],
                          result: ("dust", 1))]"#,
        ),
    ]);
    let mut r = Registrar::new();
    r.add_data_dir("base", base.path()).unwrap();
    r.add_data_dir("extra", extra.path()).unwrap();
    let regs = unwrap_regs(r.link());

    let coal = regs.items.get_id("base:coal").unwrap();
    let dust = regs.items.get_id("extra:dust").unwrap();
    let Some(Recipe::Shapeless(recipe)) = regs.recipes.get("extra:dust") else {
        panic!("expected extra:dust to be a shapeless recipe");
    };
    assert!(recipe.ingredients.contains_key(&coal));
    assert_eq!(recipe.result.0, dust);
}

#[test]
fn unqualified_references_do_not_fall_back_to_other_namespaces() {
    let base = DataDir::new(&[(
        "items.ron",
        r#"[(name: "coal", texture: "coal.png")]"#,
    )]);
    let extra = DataDir::new(&[(
        "blocks.ron",
        r#"[(name: "coal_block", item: "coal")]"#,
    )]);
    let mut r = Registrar::new();
    r.add_data_dir("base", base.path()).unwrap();
    r.add_data_dir("extra", extra.path()).unwrap();
    let errs = unwrap_errs(r.link());

    assert!(errs.iter().any(|e| is_unknown(e, "extra:coal")), "{errs:?}");
}

#[test]
fn same_name_in_two_namespaces_is_two_entries() {
    let base = DataDir::new(&[(
        "items.ron",
        r#"[(name: "copper", texture: "a.png")]"#,
    )]);
    let extra = DataDir::new(&[(
        "items.ron",
        r#"[(name: "copper", texture: "b.png")]"#,
    )]);
    let mut r = Registrar::new();
    r.add_data_dir("base", base.path()).unwrap();
    r.add_data_dir("extra", extra.path()).unwrap();
    let regs = unwrap_regs(r.link());

    assert_eq!(regs.items.get("base:copper").unwrap().texture, "base:a.png");
    assert_eq!(regs.items.get("extra:copper").unwrap().texture, "extra:b.png");
}

#[test]
fn ids_follow_registration_order() {
    let base = DataDir::new(&[(
        "items.ron",
        r#"[(name: "a", texture: "a.png"), (name: "b", texture: "b.png")]"#,
    )]);
    let extra =
        DataDir::new(&[("items.ron", r#"[(name: "c", texture: "c.png")]"#)]);
    let mut r = Registrar::new();
    r.add_data_dir("base", base.path()).unwrap();
    r.add_data_dir("extra", extra.path()).unwrap();
    let regs = unwrap_regs(r.link());

    let names: Vec<_> =
        regs.items.iter().map(|(_, item)| item.name.as_str()).collect();
    assert_eq!(names, ["base:a", "base:b", "extra:c"]);
}

#[test]
fn qualified_definition_name_is_rejected() {
    let errs = unwrap_errs(link_one(
        "extra",
        &[("items.ron", r#"[(name: "base:coal", texture: "coal.png")]"#)],
    ));

    assert!(matches!(
        errs.as_slice(),
        [RegistrarError::InvalidObjectName(name)] if name == "base:coal"
    ));
}

#[test]
fn duplicate_name_in_one_file_is_rejected() {
    let errs = unwrap_errs(link_one(
        "base",
        &[(
            "items.ron",
            r#"[(name: "coal", texture: "a.png"),
                (name: "coal", texture: "b.png")]"#,
        )],
    ));

    assert!(errs.iter().any(|e| is_duplicate(e, "base:coal")), "{errs:?}");
}

#[test]
fn same_namespace_added_twice_is_a_duplicate() {
    let dir =
        DataDir::new(&[("items.ron", r#"[(name: "coal", texture: "a.png")]"#)]);
    let mut r = Registrar::new();
    r.add_data_dir("base", dir.path()).unwrap();
    let errs = r.add_data_dir("base", dir.path()).unwrap_err();

    assert!(errs.iter().any(|e| is_duplicate(e, "base:coal")), "{errs:?}");
}

#[test]
fn rejected_data_dir_adds_nothing() {
    let bad = DataDir::new(&[
        ("blocks.ron", STONE_BLOCK),
        ("items.ron", r#"[(name: "base:coal", texture: "coal.png")]"#),
    ]);
    let mut r = Registrar::new();
    assert!(r.add_data_dir("base", bad.path()).is_err());
    let regs = unwrap_regs(r.link());

    assert_eq!(regs.blocks.len(), 1, "only air");
    assert!(regs.items.is_empty());
}

#[test]
fn parse_error_is_reported() {
    let dir = DataDir::new(&[("items.ron", "[(name: ")]);
    let mut r = Registrar::new();
    let errs = r.add_data_dir("base", dir.path()).unwrap_err();

    assert!(matches!(errs.as_slice(), [RegistrarError::Parse(_)]));
}

#[test]
fn unknown_block_reference_fails_the_link() {
    let errs = unwrap_errs(link_one(
        "base",
        &[("blocks.ron", r#"[(name: "stone", item: "nope")]"#)],
    ));

    assert!(errs.iter().any(|e| is_unknown(e, "base:nope")), "{errs:?}");
}

#[test]
fn unknown_item_reference_fails_the_link() {
    let errs = unwrap_errs(link_one(
        "base",
        &[(
            "items.ron",
            r#"[(name: "pick", texture: "pick.png", tool_kind: "nope")]"#,
        )],
    ));

    assert!(errs.iter().any(|e| is_unknown(e, "base:nope")), "{errs:?}");
}

#[test]
fn unknown_entity_reference_fails_the_link() {
    let errs = unwrap_errs(link_one(
        "base",
        &[("blocks.ron", r#"[(name: "machine", entity: "machine")]"#)],
    ));

    assert!(errs.iter().any(|e| is_unknown(e, "base:machine")), "{errs:?}");
}

#[test]
fn recipe_with_unknown_item_fails_the_link() {
    let errs = unwrap_errs(link_one(
        "base",
        &[
            ("items.ron", r#"[(name: "rod", texture: "rod.png")]"#),
            (
                "recipes.ron",
                r#"[Shapeless(name: "rod", ingredients: ["nope"],
                              result: ("rod", 1))]"#,
            ),
        ],
    ));

    assert!(
        errs.iter().any(|e| matches!(
            e,
            RegistrarError::InvalidRecipe(name) if name == "base:rod"
        )),
        "{errs:?}"
    );
}

#[test]
fn errors_in_several_entries_are_all_reported() {
    let errs = unwrap_errs(link_one(
        "base",
        &[(
            "blocks.ron",
            r#"[(name: "a", item: "nope_a"), (name: "b", item: "nope_b")]"#,
        )],
    ));

    assert!(errs.iter().any(|e| is_unknown(e, "base:nope_a")), "{errs:?}");
    assert!(errs.iter().any(|e| is_unknown(e, "base:nope_b")), "{errs:?}");
}

fn is_duplicate_in(err: &RegistrarError, name: &str, registry: &str) -> bool {
    matches!(
        err,
        RegistrarError::Duplicate { key, registry: r }
            if key == name && r.ends_with(registry)
    )
}

#[test]
fn duplicate_errors_name_their_registry() {
    let dir = DataDir::new(&[
        (
            "items.ron",
            r#"[(name: "coal", texture: "a.png"),
                (name: "coal", texture: "b.png")]"#,
        ),
        (
            "recipes.ron",
            r#"[Shapeless(name: "r", ingredients: ["coal"], result: ("coal", 1)),
                Shapeless(name: "r", ingredients: ["coal"], result: ("coal", 1))]"#,
        ),
    ]);
    let errs = Registrar::new().add_data_dir("base", dir.path()).unwrap_err();

    assert!(
        errs.iter().any(|e| is_duplicate_in(e, "base:coal", "RawItemDef")),
        "{errs:?}"
    );
    assert!(
        errs.iter().any(|e| is_duplicate_in(e, "base:r", "RawRecipe")),
        "{errs:?}"
    );
}

#[test]
fn every_bad_reference_of_one_block_is_reported() {
    let errs = unwrap_errs(link_one(
        "base",
        &[(
            "blocks.ron",
            r#"[(name: "ore", item: "nope_item", entity: "nope_entity",
                 tool: "nope_tool", tier: "nope_tier")]"#,
        )],
    ));

    for name in ["nope_item", "nope_entity", "nope_tool", "nope_tier"] {
        let name = format!("base:{name}");
        assert!(errs.iter().any(|e| is_unknown(e, &name)), "{name}: {errs:?}");
    }
}

#[test]
fn every_bad_reference_of_one_item_is_reported() {
    let errs = unwrap_errs(link_one(
        "base",
        &[(
            "items.ron",
            r#"[(name: "pick", texture: "pick.png", block: "nope_block",
                 tool_kind: "nope_tool", tier: "nope_tier")]"#,
        )],
    ));

    for name in ["nope_block", "nope_tool", "nope_tier"] {
        let name = format!("base:{name}");
        assert!(errs.iter().any(|e| is_unknown(e, &name)), "{name}: {errs:?}");
    }
}

#[test]
fn every_bad_name_in_one_file_is_reported() {
    let dir = DataDir::new(&[(
        "items.ron",
        r#"[(name: "other:a", texture: "a.png"),
            (name: "other:b", texture: "b.png"),
            (name: "c", texture: "c.png"),
            (name: "c", texture: "c.png"),
            (name: "d", texture: "d.png"),
            (name: "d", texture: "d.png")]"#,
    )]);
    let errs = Registrar::new().add_data_dir("base", dir.path()).unwrap_err();

    for name in ["other:a", "other:b"] {
        assert!(
            errs.iter().any(|e| matches!(
                e,
                RegistrarError::InvalidObjectName(n) if n == name
            )),
            "{name}: {errs:?}"
        );
    }
    for name in ["base:c", "base:d"] {
        assert!(errs.iter().any(|e| is_duplicate(e, name)), "{name}: {errs:?}");
    }
}

#[test]
fn unreadable_registry_file_is_an_error() {
    // A directory where a file is expected: it exists, but can't be read.
    let dir = DataDir::new(&[]);
    fs::create_dir(dir.path().join("items.ron")).unwrap();
    let errs = Registrar::new().add_data_dir("base", dir.path()).unwrap_err();

    assert!(matches!(errs.as_slice(), [RegistrarError::Io(_)]), "{errs:?}");
}

#[test]
fn registered_world_gen_is_built_by_name() {
    let mut r = Registrar::new();
    r.register_world_gen("base", "flat", |_, _| {
        Superflat::new(SuperflatConfig {
            layers: vec![LayerConfig { block: "base:stone".into(), count: 8 }],
        })
    })
    .unwrap();
    let Ok(Regs { registries, world_gens, .. }) = r.link() else {
        panic!("expected the registrar to link");
    };

    let generator = world_gens.build("base:flat", 0, &registries).unwrap();
    assert_eq!(generator.surface_height(0, 0), 7);
    assert!(world_gens.build("base:missing", 0, &registries).is_none());
}

#[test]
fn duplicate_world_gen_is_an_error() {
    let mut r = Registrar::new();
    r.register_world_gen("base", "flat", |_, _| {
        Superflat::new(SuperflatConfig::default())
    })
    .unwrap();
    let err = r
        .register_world_gen("base", "flat", |_, _| {
            Superflat::new(SuperflatConfig::default())
        })
        .unwrap_err();

    assert!(is_duplicate(&err, "base:flat"), "{err:?}");
}

const NOISE: &str = r#"(
    surface_main: "other:grass",
    surface_detail: "dirt",
    filler: "stone",
    tree_log: "log",
    tree_leaves: "leaves",
    ores: [(
        block: "ore",
        replaces: "stone",
        y: (start: -4, end: 2),
        scale: 0.5,
        threshold: 0.1,
    )],
)"#;

#[test]
fn noise_config_names_are_namespaced() {
    let dir = DataDir::new(&[("noise.ron", NOISE)]);
    let config: NoiseConfig =
        read_world_gen_config("base", dir.path().join("noise.ron")).unwrap();

    assert_eq!(config.surface_detail, "base:dirt");
    assert_eq!(config.surface_main, "other:grass");
    assert_eq!(config.ores[0].block, "base:ore");
    assert_eq!(config.ores[0].replaces, "base:stone");
    assert_eq!(config.ores[0].y, -4..2);
}

#[test]
fn every_unknown_block_of_the_noise_config_is_reported_once() {
    let dir = DataDir::new(&[
        ("blocks.ron", STONE_BLOCK),
        ("items.ron", STONE_ITEM),
        ("noise.ron", NOISE),
    ]);
    let mut r = Registrar::new();
    r.add_data_dir("base", dir.path()).unwrap();
    let regs = unwrap_regs(r.link());
    let config: NoiseConfig =
        read_world_gen_config("base", dir.path().join("noise.ron")).unwrap();

    let errs = check_world_gen_config(&config, &regs.blocks).unwrap_err();
    let expected =
        ["base:dirt", "base:leaves", "base:log", "base:ore", "other:grass"];
    assert_eq!(errs.len(), expected.len(), "{errs:?}");
    for name in expected {
        assert!(errs.iter().any(|e| is_unknown(e, name)), "{name}: {errs:?}");
    }
}

#[test]
fn missing_world_gen_config_is_an_error() {
    let dir = DataDir::new(&[]);
    let err = read_world_gen_config::<NoiseConfig>(
        "base",
        dir.path().join("noise.ron"),
    )
    .unwrap_err();

    assert!(matches!(err, RegistrarError::Io(_)), "{err:?}");
}

#[test]
fn superflat_config_names_are_namespaced_and_checked() {
    let dir = DataDir::new(&[
        ("blocks.ron", STONE_BLOCK),
        ("items.ron", STONE_ITEM),
        (
            "superflat.ron",
            r#"(layers: [
                (block: "stone", count: 3),
                (block: "dirt", count: 2),
                (block: "other:grass", count: 1),
            ])"#,
        ),
    ]);
    let mut r = Registrar::new();
    r.add_data_dir("base", dir.path()).unwrap();
    let regs = unwrap_regs(r.link());
    let config: SuperflatConfig =
        read_world_gen_config("base", dir.path().join("superflat.ron"))
            .unwrap();

    assert_eq!(config.layers[0].block, "base:stone");
    let errs = check_world_gen_config(&config, &regs.blocks).unwrap_err();
    assert_eq!(errs.len(), 2, "{errs:?}");
    assert!(is_unknown(&errs[0], "base:dirt"), "{errs:?}");
    assert!(is_unknown(&errs[1], "other:grass"), "{errs:?}");
}
