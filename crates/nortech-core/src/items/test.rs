use super::*;

fn registry() -> ItemRegistry {
    let mut r = ItemRegistry::new();

    r.insert(ItemDef {
        name: "iron".to_owned(),
        default_stack_size: 64.try_into().unwrap(),
    })
    .ok()
    .unwrap();

    r.insert(ItemDef {
        name: "gold".to_owned(),
        default_stack_size: 64.try_into().unwrap(),
    })
    .ok()
    .unwrap();

    r
}

fn inventory(slots: Vec<Option<ItemStack>>) -> Inventory {
    let registry = registry();
    let mut inv = Inventory::new(slots.len());
    for (i, s) in slots.into_iter().enumerate() {
        if let Some(s) = s {
            inv.insert(&registry, i, s).ok().unwrap();
        }
    }
    inv
}

#[test]
fn creating_registry_and_empty_inventory_works() {
    let _ = registry();
    let _ = inventory(vec![None; 10]);
}

#[test]
fn adding_less_than_max_stack_size_to_empty_slot_works_and_leaves_no_leftover()
{
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    let insertions = [
        (iron, 1, 0),
        (iron, 1, 1),
        (iron, 1, 2),
        (iron, 1, 3),
        (iron, 1, 4),
        (iron, 1, 5),
        (iron, 10, 0),
        (iron, 10, 1),
        (iron, 10, 2),
        (iron, 10, 3),
        (iron, 10, 4),
        (iron, 10, 5),
        (iron, 25, 0),
        (iron, 25, 1),
        (iron, 25, 2),
        (iron, 25, 3),
        (iron, 25, 4),
        (iron, 25, 5),
        (iron, 63, 0),
        (iron, 63, 1),
        (iron, 63, 2),
        (iron, 63, 3),
        (iron, 63, 4),
        (iron, 63, 5),
    ];
    for (item, count, slot) in insertions {
        let mut inv = inventory(vec![None; 10]);
        let item_type = ItemType {
            id: item,
            metadata: ItemMetadata { stack_size_override: None },
        };
        assert_eq!(
            inv.insert(
                &r,
                slot,
                ItemStack {
                    item: item_type.clone(),
                    count: count.try_into().unwrap(),
                },
            ),
            Ok(InsertResponse { leftover: None })
        );
        assert_eq!(
            inv.get(slot),
            Some(&ItemStack {
                item: item_type,
                count: count.try_into().unwrap()
            })
        )
    }
}

#[test]
fn adding_exactly_max_stack_size_to_empty_slot_works_and_leaves_no_leftover() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    let insertions = [
        (iron, 64, 0),
        (iron, 64, 1),
        (iron, 64, 2),
        (iron, 64, 3),
        (iron, 64, 4),
        (iron, 64, 5),
    ];
    for (item, count, slot) in insertions {
        let mut inv = inventory(vec![None; 10]);
        let item_type = ItemType {
            id: item,
            metadata: ItemMetadata { stack_size_override: None },
        };
        assert_eq!(
            inv.insert(
                &r,
                slot,
                ItemStack {
                    item: item_type.clone(),
                    count: count.try_into().unwrap(),
                },
            ),
            Ok(InsertResponse { leftover: None })
        );
        assert_eq!(
            inv.get(slot),
            Some(&ItemStack {
                item: item_type,
                count: count.try_into().unwrap()
            })
        )
    }
}

#[test]
fn adding_smae_item_multiple_times_with_total_below_stack_size_leaves_no_leftover()
 {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    let max_slot_count = 10;
    for slot in 0..max_slot_count {
        let insertions = [
            (iron, 32, 27),
            (iron, 32, 28),
            (iron, 32, 29),
            (iron, 32, 30),
            (iron, 32, 32),
            (iron, 32, 31),
        ];
        for (item, fst, snd) in insertions {
            let mut inv = inventory(vec![None; 10]);
            let item_type = ItemType {
                id: item,
                metadata: ItemMetadata { stack_size_override: None },
            };
            assert_eq!(
                inv.insert(
                    &r,
                    slot,
                    ItemStack {
                        item: item_type.clone(),
                        count: fst.try_into().unwrap(),
                    },
                ),
                Ok(InsertResponse { leftover: None })
            );
            assert_eq!(
                inv.get(slot),
                Some(&ItemStack {
                    item: item_type.clone(),
                    count: fst.try_into().unwrap()
                })
            );

            assert_eq!(
                inv.insert(
                    &r,
                    slot,
                    ItemStack {
                        item: item_type.clone(),
                        count: snd.try_into().unwrap(),
                    },
                ),
                Ok(InsertResponse { leftover: None })
            );
            assert_eq!(
                inv.get(slot),
                Some(&ItemStack {
                    item: item_type,
                    count: (fst + snd).try_into().unwrap()
                })
            )
        }
    }
}

#[test]
fn adding_other_item_returns_the_input_stack_as_leftover() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    let gold = r.get_id("gold").unwrap();
    let max_slot_count = 10;
    for slot in 0..max_slot_count {
        let insertions = [
            (iron, 32, gold, 27),
            (iron, 32, gold, 28),
            (iron, 32, gold, 29),
            (iron, 32, gold, 30),
            (iron, 32, gold, 32),
            (iron, 32, gold, 31),
        ];
        for (fst_item, fst_count, snd_item, snd_count) in insertions {
            let mut inv = inventory(vec![None; 10]);
            let fst_item_type = ItemType {
                id: fst_item,
                metadata: ItemMetadata { stack_size_override: None },
            };
            let snd_item_type = ItemType {
                id: snd_item,
                metadata: ItemMetadata { stack_size_override: None },
            };
            assert_eq!(
                inv.insert(
                    &r,
                    slot,
                    ItemStack {
                        item: fst_item_type.clone(),
                        count: fst_count.try_into().unwrap(),
                    },
                ),
                Ok(InsertResponse { leftover: None })
            );
            assert_eq!(
                inv.get(slot),
                Some(&ItemStack {
                    item: fst_item_type.clone(),
                    count: fst_count.try_into().unwrap()
                })
            );

            assert_eq!(
                inv.insert(
                    &r,
                    slot,
                    ItemStack {
                        item: snd_item_type.clone(),
                        count: snd_count.try_into().unwrap(),
                    },
                ),
                Ok(InsertResponse {
                    leftover: Some(ItemStack {
                        item: snd_item_type.clone(),
                        count: snd_count.try_into().unwrap(),
                    },)
                })
            );
            assert_eq!(
                inv.get(slot),
                Some(&ItemStack {
                    item: fst_item_type.clone(),
                    count: fst_count.try_into().unwrap()
                })
            );
        }
    }
}
