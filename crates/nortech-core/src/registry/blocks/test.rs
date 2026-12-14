use super::*;
use crate::registry::{DuplicateName, blocks::BlockRegistry};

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
    let air = BlockDef {
        name: "air".into(),
        solid: true,
        seethrough: true,
        texture: None,
        item: None,
        entity: None,
        hardness: None,
        tool: None,
        tier: None,
    };
    let mut r = BlockRegistry::with_air();
    let err = r.insert(air).unwrap_err();
    assert_eq!(err.name, "air");
}

#[test]
fn serialized_with_air() {
    let blocks: Vec<BlockDef> = BlockRegistry::default().into();
    assert!(blocks.iter().any(|def| def.name == "air"));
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
