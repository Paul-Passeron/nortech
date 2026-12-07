use super::*;
use crate::items::ItemMetadata;

fn registry() -> ItemRegistry {
    let mut r = ItemRegistry::new();
    r.insert(ItemDef::default_item_def("iron", "")).ok().unwrap();
    r.insert(ItemDef::default_item_def("gold", "")).ok().unwrap();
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
        );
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
        );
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
            );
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
                        #[allow(clippy::redundant_clone)]
                        item: snd_item_type.clone(),
                        count: snd_count.try_into().unwrap(),
                    },)
                })
            );
            assert_eq!(
                inv.get(slot),
                Some(&ItemStack {
                    #[allow(clippy::redundant_clone)]
                    item: fst_item_type.clone(),
                    count: fst_count.try_into().unwrap()
                })
            );
        }
    }
}

fn item(id: ItemId) -> ItemType {
    ItemType { id, metadata: ItemMetadata { stack_size_override: None } }
}

fn item_with_stack_size(id: ItemId, stack_size: u32) -> ItemType {
    ItemType {
        id,
        metadata: ItemMetadata {
            stack_size_override: Some(stack_size.try_into().unwrap()),
        },
    }
}

fn stack(item: ItemType, count: u32) -> ItemStack {
    ItemStack { item, count: count.try_into().unwrap() }
}

#[test]
fn new_inventory_has_requested_slot_count_and_all_slots_empty() {
    for size in [0, 1, 9, 36] {
        let inv = Inventory::new(size);
        assert_eq!(inv.slot_count(), size);
        for slot in 0..size {
            assert_eq!(inv.get(slot), None);
        }
    }
}

#[test]
fn get_out_of_bounds_returns_none() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    let inv = inventory(vec![Some(stack(item(iron), 10)); 3]);
    assert_eq!(inv.get(3), None);
    assert_eq!(inv.get(100), None);
    assert_eq!(inv.get(usize::MAX), None);
}

#[test]
fn insert_into_invalid_slot_returns_error_and_leaves_inventory_unchanged() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    let mut inv = inventory(vec![None, Some(stack(item(iron), 5)), None]);
    let before = inv.clone();

    for slot in [3, 4, 100] {
        assert_eq!(
            inv.insert(&r, slot, stack(item(iron), 1)),
            Err(InventoryError::InvalidSlot { max: 3, got: slot })
        );
        assert_eq!(inv, before);
    }
}

#[test]
fn insert_into_zero_sized_inventory_returns_error() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    let mut inv = Inventory::new(0);
    assert_eq!(
        inv.insert(&r, 0, stack(item(iron), 1)),
        Err(InventoryError::InvalidSlot { max: 0, got: 0 })
    );
}

#[test]
fn insert_only_affects_target_slot() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    let gold = r.get_id("gold").unwrap();
    let mut inv = inventory(vec![
        Some(stack(item(gold), 3)),
        None,
        Some(stack(item(iron), 7)),
    ]);

    assert_eq!(
        inv.insert(&r, 1, stack(item(iron), 12)),
        Ok(InsertResponse { leftover: None })
    );

    assert_eq!(inv.get(0), Some(&stack(item(gold), 3)));
    assert_eq!(inv.get(1), Some(&stack(item(iron), 12)));
    assert_eq!(inv.get(2), Some(&stack(item(iron), 7)));
}

#[test]
fn insert_more_than_stack_size_into_empty_slot_fills_slot_and_returns_excess() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    for (count, expected_leftover) in
        [(65, 1), (100, 36), (128, 64), (1000, 936)]
    {
        let mut inv = inventory(vec![None; 3]);
        assert_eq!(
            inv.insert(&r, 1, stack(item(iron), count)),
            Ok(InsertResponse {
                leftover: Some(stack(item(iron), expected_leftover))
            })
        );
        assert_eq!(inv.get(1), Some(&stack(item(iron), 64)));
    }
}

#[test]
fn merging_same_item_above_stack_size_fills_slot_and_returns_excess() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    for (fst, snd, expected_leftover) in
        [(32, 33, 1), (32, 64, 32), (63, 2, 1), (1, 64, 1), (40, 100, 76)]
    {
        let mut inv = inventory(vec![Some(stack(item(iron), fst)), None]);
        assert_eq!(
            inv.insert(&r, 0, stack(item(iron), snd)),
            Ok(InsertResponse {
                leftover: Some(stack(item(iron), expected_leftover))
            })
        );
        assert_eq!(inv.get(0), Some(&stack(item(iron), 64)));
        assert_eq!(inv.get(1), None);
    }
}

#[test]
fn inserting_into_full_slot_returns_whole_input_as_leftover() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    for count in [1, 10, 64] {
        let mut inv = inventory(vec![Some(stack(item(iron), 64))]);
        assert_eq!(
            inv.insert(&r, 0, stack(item(iron), count)),
            Ok(InsertResponse { leftover: Some(stack(item(iron), count)) })
        );
        assert_eq!(inv.get(0), Some(&stack(item(iron), 64)));
    }
}

#[test]
fn stack_size_override_is_respected_on_empty_slot() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    let small = item_with_stack_size(iron, 16);

    let mut inv = inventory(vec![None]);
    assert_eq!(
        inv.insert(&r, 0, stack(small.clone(), 16)),
        Ok(InsertResponse { leftover: None })
    );
    assert_eq!(inv.get(0), Some(&stack(small.clone(), 16)));

    let mut inv = inventory(vec![None]);
    assert_eq!(
        inv.insert(&r, 0, stack(small.clone(), 20)),
        Ok(InsertResponse { leftover: Some(stack(small.clone(), 4)) })
    );
    assert_eq!(inv.get(0), Some(&stack(small, 16)));
}

#[test]
fn stack_size_override_is_respected_when_merging() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    let small = item_with_stack_size(iron, 16);

    let mut inv = Inventory::new(1);
    inv.insert(&r, 0, stack(small.clone(), 10)).unwrap();
    assert_eq!(
        inv.insert(&r, 0, stack(small.clone(), 6)),
        Ok(InsertResponse { leftover: None })
    );
    assert_eq!(inv.get(0), Some(&stack(small.clone(), 16)));

    let mut inv = Inventory::new(1);
    inv.insert(&r, 0, stack(small.clone(), 10)).unwrap();
    assert_eq!(
        inv.insert(&r, 0, stack(small.clone(), 10)),
        Ok(InsertResponse { leftover: Some(stack(small.clone(), 4)) })
    );
    assert_eq!(inv.get(0), Some(&stack(small, 16)));
}

#[test]
fn stack_size_override_can_be_larger_than_default() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    let big = item_with_stack_size(iron, 256);

    let mut inv = Inventory::new(1);
    assert_eq!(
        inv.insert(&r, 0, stack(big.clone(), 200)),
        Ok(InsertResponse { leftover: None })
    );
    assert_eq!(
        inv.insert(&r, 0, stack(big.clone(), 56)),
        Ok(InsertResponse { leftover: None })
    );
    assert_eq!(inv.get(0), Some(&stack(big, 256)));
}

#[test]
fn same_id_with_different_metadata_does_not_merge() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    let plain = item(iron);
    let overridden = item_with_stack_size(iron, 16);

    let mut inv = inventory(vec![Some(stack(plain.clone(), 5))]);
    assert_eq!(
        inv.insert(&r, 0, stack(overridden.clone(), 3)),
        Ok(InsertResponse { leftover: Some(stack(overridden, 3)) })
    );
    assert_eq!(inv.get(0), Some(&stack(plain, 5)));
}

#[test]
fn extract_from_invalid_slot_returns_error_and_leaves_inventory_unchanged() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    let mut inv = inventory(vec![Some(stack(item(iron), 5)); 2]);
    let before = inv.clone();

    for slot in [2, 3, 100] {
        assert_eq!(
            inv.extract(slot, 1),
            Err(InventoryError::InvalidSlot { max: 2, got: slot })
        );
        assert_eq!(inv, before);
    }
}

#[test]
fn extract_from_empty_slot_returns_nothing() {
    let mut inv = inventory(vec![None; 3]);
    for max in [0, 1, 64, u32::MAX] {
        assert_eq!(inv.extract(1, max), Ok(ExtractResponse { removed: None }));
        assert_eq!(inv.get(1), None);
    }
}

#[test]
fn extract_zero_returns_nothing_and_leaves_slot_unchanged() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    let mut inv = inventory(vec![Some(stack(item(iron), 10))]);
    assert_eq!(inv.extract(0, 0), Ok(ExtractResponse { removed: None }));
    assert_eq!(inv.get(0), Some(&stack(item(iron), 10)));
}

#[test]
fn extract_less_than_count_removes_requested_amount() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    for (count, max, remaining) in [(10, 1, 9), (10, 9, 1), (64, 32, 32)] {
        let mut inv = inventory(vec![Some(stack(item(iron), count))]);
        assert_eq!(
            inv.extract(0, max),
            Ok(ExtractResponse { removed: Some(stack(item(iron), max)) })
        );
        assert_eq!(inv.get(0), Some(&stack(item(iron), remaining)));
    }
}

#[test]
fn extract_exactly_count_empties_slot() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    for count in [1, 10, 64] {
        let mut inv = inventory(vec![Some(stack(item(iron), count))]);
        assert_eq!(
            inv.extract(0, count),
            Ok(ExtractResponse { removed: Some(stack(item(iron), count)) })
        );
        assert_eq!(inv.get(0), None);
    }
}

#[test]
fn extract_more_than_count_removes_whole_stack_and_empties_slot() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    for (count, max) in [(1, 2), (10, 11), (10, 64), (64, u32::MAX)] {
        let mut inv = inventory(vec![Some(stack(item(iron), count))]);
        assert_eq!(
            inv.extract(0, max),
            Ok(ExtractResponse { removed: Some(stack(item(iron), count)) })
        );
        assert_eq!(inv.get(0), None);
    }
}

#[test]
fn extract_preserves_item_metadata() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    let small = item_with_stack_size(iron, 16);
    let mut inv = inventory(vec![Some(stack(small.clone(), 12))]);
    assert_eq!(
        inv.extract(0, 5),
        Ok(ExtractResponse { removed: Some(stack(small.clone(), 5)) })
    );
    assert_eq!(inv.get(0), Some(&stack(small, 7)));
}

#[test]
fn extract_only_affects_target_slot() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    let gold = r.get_id("gold").unwrap();
    let mut inv = inventory(vec![
        Some(stack(item(gold), 3)),
        Some(stack(item(iron), 20)),
        Some(stack(item(iron), 7)),
    ]);
    inv.extract(1, 5).unwrap();
    assert_eq!(inv.get(0), Some(&stack(item(gold), 3)));
    assert_eq!(inv.get(1), Some(&stack(item(iron), 15)));
    assert_eq!(inv.get(2), Some(&stack(item(iron), 7)));
}

#[test]
fn repeated_extracts_drain_slot() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    let mut inv = inventory(vec![Some(stack(item(iron), 10))]);
    for _ in 0..3 {
        assert_eq!(
            inv.extract(0, 3),
            Ok(ExtractResponse { removed: Some(stack(item(iron), 3)) })
        );
    }
    assert_eq!(inv.get(0), Some(&stack(item(iron), 1)));
    assert_eq!(
        inv.extract(0, 3),
        Ok(ExtractResponse { removed: Some(stack(item(iron), 1)) })
    );
    assert_eq!(inv.get(0), None);
    assert_eq!(inv.extract(0, 3), Ok(ExtractResponse { removed: None }));
}

#[test]
fn insert_then_extract_roundtrips() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    let mut inv = Inventory::new(4);
    inv.insert(&r, 2, stack(item(iron), 42)).unwrap();
    assert_eq!(
        inv.extract(2, 42),
        Ok(ExtractResponse { removed: Some(stack(item(iron), 42)) })
    );
    assert_eq!(inv, Inventory::new(4));
}

#[test]
fn slot_emptied_by_extract_accepts_a_different_item() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    let gold = r.get_id("gold").unwrap();
    let mut inv = inventory(vec![Some(stack(item(iron), 10))]);
    inv.extract(0, 10).unwrap();
    assert_eq!(
        inv.insert(&r, 0, stack(item(gold), 5)),
        Ok(InsertResponse { leftover: None })
    );
    assert_eq!(inv.get(0), Some(&stack(item(gold), 5)));
}

#[test]
fn preview_insert_matches_insert_without_mutating() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    let gold = r.get_id("gold").unwrap();
    let cases = [
        (0, stack(item(iron), 10)),
        (0, stack(item(iron), 60)),
        (0, stack(item(gold), 1)),
        (1, stack(item(gold), 100)),
        (2, stack(item(iron), 1)),
    ];
    for (slot, s) in cases {
        let inv = inventory(vec![Some(stack(item(iron), 32)), None]);
        let preview = inv.preview_insert(&r, slot, s.clone());
        assert_eq!(inv, inventory(vec![Some(stack(item(iron), 32)), None]));

        #[allow(clippy::redundant_clone)]
        let mut real = inv.clone();
        assert_eq!(preview, real.insert(&r, slot, s));
    }
}

#[test]
fn preview_extract_matches_extract_without_mutating() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    for (slot, max) in [(0, 0), (0, 5), (0, 32), (0, 100), (1, 5), (2, 5)] {
        let inv = inventory(vec![Some(stack(item(iron), 32)), None]);
        let preview = inv.preview_extract(slot, max);
        assert_eq!(inv, inventory(vec![Some(stack(item(iron), 32)), None]));
        #[allow(clippy::redundant_clone)]
        let mut real = inv.clone();
        assert_eq!(preview, real.extract(slot, max));
    }
}

#[test]
fn successful_transaction_commits_all_changes() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    let mut inv = inventory(vec![Some(stack(item(iron), 10)), None]);

    let res = inv.transaction(|inv| -> InventoryResult<()> {
        let removed = inv.extract(0, 4)?.removed.unwrap();
        inv.insert(&r, 1, removed)?;
        Ok(())
    });

    assert_eq!(res, Ok(()));
    assert_eq!(inv.get(0), Some(&stack(item(iron), 6)));
    assert_eq!(inv.get(1), Some(&stack(item(iron), 4)));
}

#[test]
fn failed_transaction_rolls_back_all_changes() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    let mut inv = inventory(vec![Some(stack(item(iron), 10)), None]);
    let before = inv.clone();

    let res = inv.transaction(|inv| -> InventoryResult<()> {
        let removed = inv.extract(0, 4)?.removed.unwrap();
        inv.insert(&r, 1, removed.clone())?;
        // Invalid slot: should abort the whole transaction.
        inv.insert(&r, 5, removed)?;
        Ok(())
    });

    assert_eq!(res, Err(InventoryError::InvalidSlot { max: 2, got: 5 }));
    assert_eq!(inv, before);
}

#[test]
fn transaction_rolls_back_on_user_error() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    let mut inv = inventory(vec![None]);
    let before = inv.clone();

    let res: Result<(), &str> = inv.transaction(|inv| {
        inv.insert(&r, 0, stack(item(iron), 5)).unwrap();
        Err("nope")
    });

    assert_eq!(res, Err("nope"));
    assert_eq!(inv, before);
}

#[test]
fn transaction_returns_closure_value() {
    let mut inv = Inventory::new(3);
    let res: Result<usize, ()> = inv.transaction(|inv| Ok(inv.slot_count()));
    assert_eq!(res, Ok(3));
}

#[test]
fn preview_transaction_never_mutates_even_on_success() {
    let r = registry();
    let iron = r.get_id("iron").unwrap();
    let inv = inventory(vec![None, None]);
    let before = inv.clone();

    let res = inv.preview_transaction(|inv| -> InventoryResult<_> {
        inv.insert(&r, 0, stack(item(iron), 5))?;
        inv.insert(&r, 1, stack(item(iron), 7))?;
        Ok(inv.get(0).cloned())
    });

    assert_eq!(res, Ok(Some(stack(item(iron), 5))));
    assert_eq!(inv, before);
}

fn accepting(count: usize) -> SlotAcceptance {
    SlotAcceptance { count }
}

#[test]
fn new_inventory_slots_accept_anything_by_anyone() {
    let inv = Inventory::new(3);
    for slot in 0..3 {
        assert_eq!(inv.slot_rule(slot), Some(SlotRule::Any));
        assert_eq!(inv.slot_acceptance(slot), Some(SlotAcceptance::default()));
    }
    assert_eq!(inv.slot_rule(3), None);
    assert_eq!(inv.slot_acceptance(3), None);
}

#[test]
fn builders_only_change_their_slot() {
    let inv = Inventory::new(2)
        .with_slot_rule(1, SlotRule::CannotInsertByClick)
        .with_slot_acceptance(1, accepting(4));
    assert_eq!(inv.slot_rule(0), Some(SlotRule::Any));
    assert_eq!(inv.slot_acceptance(0), Some(SlotAcceptance::default()));
    assert_eq!(inv.slot_rule(1), Some(SlotRule::CannotInsertByClick));
    assert_eq!(inv.slot_acceptance(1), Some(accepting(4)));
}

#[test]
fn acceptance_caps_insert_into_empty_slot() {
    let r = registry();
    let iron = item(r.get_id("iron").unwrap());
    let mut inv = Inventory::new(1).with_slot_acceptance(0, accepting(10));

    let res = inv.insert(&r, 0, stack(iron.clone(), 25)).unwrap();

    assert_eq!(inv.get(0), Some(&stack(iron.clone(), 10)));
    assert_eq!(res.leftover, Some(stack(iron, 15)));
}

#[test]
fn acceptance_caps_merging() {
    let r = registry();
    let iron = item(r.get_id("iron").unwrap());
    let mut inv = Inventory::new(1).with_slot_acceptance(0, accepting(10));
    inv.insert(&r, 0, stack(iron.clone(), 7)).unwrap();

    let res = inv.insert(&r, 0, stack(iron.clone(), 5)).unwrap();

    assert_eq!(inv.get(0), Some(&stack(iron.clone(), 10)));
    assert_eq!(res.leftover, Some(stack(iron, 2)));
}

#[test]
fn smaller_of_stack_size_and_acceptance_wins() {
    let r = registry();
    let small = item_with_stack_size(r.get_id("iron").unwrap(), 4);
    let mut inv = Inventory::new(1).with_slot_acceptance(0, accepting(10));

    let res = inv.insert(&r, 0, stack(small.clone(), 6)).unwrap();

    assert_eq!(inv.get(0), Some(&stack(small.clone(), 4)));
    assert_eq!(res.leftover, Some(stack(small, 2)));
}

#[test]
fn slot_accepting_nothing_stays_empty() {
    let r = registry();
    let iron = item(r.get_id("iron").unwrap());
    let mut inv = Inventory::new(1).with_slot_acceptance(0, accepting(0));

    let res = inv.insert(&r, 0, stack(iron.clone(), 3)).unwrap();

    assert_eq!(inv.get(0), None);
    assert_eq!(res.leftover, Some(stack(iron, 3)));
}

#[test]
fn full_slot_by_acceptance_returns_everything() {
    let r = registry();
    let iron = item(r.get_id("iron").unwrap());
    let mut inv = Inventory::new(1).with_slot_acceptance(0, accepting(5));
    inv.insert(&r, 0, stack(iron.clone(), 5)).unwrap();

    let res = inv.insert(&r, 0, stack(iron.clone(), 3)).unwrap();

    assert_eq!(inv.get(0), Some(&stack(iron.clone(), 5)));
    assert_eq!(res.leftover, Some(stack(iron, 3)));
}

#[test]
fn cannot_insert_by_click_does_not_restrict_insert_or_extract() {
    // The game itself fills output slots (e.g. a furnace), only clicks are
    // restricted.
    let r = registry();
    let iron = item(r.get_id("iron").unwrap());
    let mut inv =
        Inventory::new(1).with_slot_rule(0, SlotRule::CannotInsertByClick);

    let res = inv.insert(&r, 0, stack(iron.clone(), 3)).unwrap();
    assert_eq!(res.leftover, None);
    assert_eq!(inv.get(0), Some(&stack(iron.clone(), 3)));

    let res = inv.extract(0, 2).unwrap();
    assert_eq!(res.removed, Some(stack(iron.clone(), 2)));
    assert_eq!(inv.get(0), Some(&stack(iron, 1)));
}

#[test]
fn preview_insert_respects_acceptance_without_changing_anything() {
    let r = registry();
    let iron = item(r.get_id("iron").unwrap());
    let inv = Inventory::new(1).with_slot_acceptance(0, accepting(2));

    let res = inv.preview_insert(&r, 0, stack(iron.clone(), 5)).unwrap();

    assert_eq!(res.leftover, Some(stack(iron, 3)));
    assert_eq!(inv.get(0), None);
}
