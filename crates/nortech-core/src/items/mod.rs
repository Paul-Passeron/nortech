use std::{num::NonZeroU32, sync::Arc};

use serde::{Deserialize, Serialize};

use crate::{
    BlockId,
    menu::ClickButton,
    registry::items::{
        DEFAULT_DEFAULT_STACK_SIZE, ItemDef, ItemId, ItemRegistry,
    },
};

#[cfg(test)]
mod test;

#[derive(
    Debug, Default, Clone, PartialEq, Eq, Hash, Serialize, Deserialize,
)]
pub struct ItemMetadata {
    pub stack_size_override: Option<NonZeroU32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ItemType {
    pub id: ItemId,
    pub metadata: ItemMetadata,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ItemStack {
    pub item: ItemType,
    pub count: NonZeroU32,
}

/// How much a slot can hold, on top of the item's own stack size: a slot
/// holds at most `min(stack size, count)` items.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SlotAcceptance {
    pub count: usize,
}

impl Default for SlotAcceptance {
    /// No limit beyond the item's stack size, which can be larger than
    /// `DEFAULT_DEFAULT_STACK_SIZE` (see `ItemMetadata::stack_size_override`).
    fn default() -> Self {
        Self { count: usize::MAX }
    }
}

/// Who may put items in a slot. Only restricts the player: `insert` and
/// `extract` are what the game itself uses (e.g. a furnace filling its
/// output), so they don't check it. Click handling must.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SlotRule {
    Any,
    CannotInsertByClick, // e.g. for outputs
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Inventory {
    slots: Box<[Option<ItemStack>]>,
    slot_rules: Arc<[SlotRule]>,
    slot_acceptance: Arc<[SlotAcceptance]>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct InsertResponse {
    pub leftover: Option<ItemStack>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExtractResponse {
    pub removed: Option<ItemStack>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ClickSlotResponse {
    pub held: Option<ItemStack>,
}

struct SlotLogicRes {
    new_held: Option<ItemStack>,
    new_slot: Option<ItemStack>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum InventoryError {
    InvalidSlot { max: usize, got: usize },
    Acceptance { max: usize, got: usize },
    Rule,
}

pub type InventoryResult<T> = Result<T, InventoryError>;

impl ItemRegistry {
    pub fn def(&self, item: ItemId) -> &ItemDef {
        self.get_from_id(item).unwrap()
    }

    pub fn name(&self, item: ItemId) -> &str {
        &self.def(item).name
    }

    pub fn default_stack_size(&self, item: ItemId) -> NonZeroU32 {
        self.def(item).default_stack_size
    }
}

impl Inventory {
    // TODO: create from builder instead ?
    pub fn new(size: usize) -> Self {
        Self {
            slots: (0..size).map(|_| None).collect(),
            slot_rules: (0..size).map(|_| SlotRule::Any).collect(),
            slot_acceptance: (0..size)
                .map(|_| SlotAcceptance::default())
                .collect(),
        }
    }

    pub fn slot_count(&self) -> usize {
        self.slots.len()
    }

    /// Sets the rule of `slot`.
    ///
    /// # Panics
    ///
    /// If `slot` is out of bounds.
    #[must_use]
    pub fn with_slot_rule(mut self, slot: usize, rule: SlotRule) -> Self {
        let mut rules = self.slot_rules.to_vec();
        rules[slot] = rule;
        self.slot_rules = rules.into();
        self
    }

    /// Sets the acceptance of `slot`.
    ///
    /// # Panics
    ///
    /// If `slot` is out of bounds.
    #[must_use]
    pub fn with_slot_acceptance(
        mut self,
        slot: usize,
        acceptance: SlotAcceptance,
    ) -> Self {
        let mut acceptances = self.slot_acceptance.to_vec();
        acceptances[slot] = acceptance;
        self.slot_acceptance = acceptances.into();
        self
    }

    pub fn slot_rule(&self, slot: usize) -> Option<SlotRule> {
        self.slot_rules.get(slot).copied()
    }

    pub fn slot_acceptance(&self, slot: usize) -> Option<SlotAcceptance> {
        self.slot_acceptance.get(slot).copied()
    }

    fn get_stack_size(registry: &ItemRegistry, item: &ItemType) -> NonZeroU32 {
        item.metadata
            .stack_size_override
            .unwrap_or_else(|| registry.default_stack_size(item.id))
    }

    /// Puts `stack` in `slot`, merging with what's there if it's the same
    /// item. What doesn't fit (stack size, slot acceptance, or a different
    /// item already there) is returned as `leftover`.
    pub fn insert(
        &mut self,
        registry: &ItemRegistry,
        slot: usize,
        stack: ItemStack,
    ) -> InventoryResult<InsertResponse> {
        if self.slot_count() <= slot {
            return Err(InventoryError::InvalidSlot {
                max: self.slot_count(),
                got: slot,
            });
        }
        let current = self.slots[slot].as_ref();
        if current.is_some_and(|current| current.item != stack.item) {
            return Ok(InsertResponse { leftover: Some(stack) });
        }

        let stack_size = Self::get_stack_size(registry, &stack.item).get();
        let accepted =
            u32::try_from(self.slot_acceptance[slot].count).unwrap_or(u32::MAX);
        let capacity = stack_size.min(accepted);
        let current_count = current.map_or(0, |current| current.count.get());
        // Saturating: the slot may already hold more than it now accepts.
        let moved =
            capacity.saturating_sub(current_count).min(stack.count.get());
        let Some(new_count) = NonZeroU32::new(current_count + moved) else {
            // Nothing there and nothing accepted.
            return Ok(InsertResponse { leftover: Some(stack) });
        };

        let leftover = NonZeroU32::new(stack.count.get() - moved)
            .map(|count| ItemStack { item: stack.item.clone(), count });
        self.slots[slot] =
            Some(ItemStack { item: stack.item, count: new_count });
        Ok(InsertResponse { leftover })
    }

    pub fn extract(
        &mut self,
        slot: usize,
        max_ammount: u32,
    ) -> InventoryResult<ExtractResponse> {
        if self.slot_count() <= slot {
            return Err(InventoryError::InvalidSlot {
                max: self.slot_count(),
                got: slot,
            });
        }

        if max_ammount == 0 {
            return Ok(ExtractResponse { removed: None });
        }

        let Some(the_slot) = self.get(slot) else {
            return Ok(ExtractResponse { removed: None });
        };

        if the_slot.count.get() <= max_ammount {
            let removed = std::mem::take(&mut self.slots[slot]);
            return Ok(ExtractResponse { removed });
        }

        self.slots[slot].as_mut().unwrap().count =
            (self.slots[slot].as_ref().unwrap().count.get() - max_ammount)
                .try_into()
                .unwrap();

        let item = self.slots[slot].as_ref().unwrap().item.clone();

        Ok(ExtractResponse {
            removed: Some(ItemStack {
                item,
                count: max_ammount.try_into().unwrap(),
            }),
        })
    }

    fn click_slot_impl(
        &mut self,
        slot: usize,
        button: ClickButton,
        held: Option<ItemStack>,
        registry: &ItemRegistry,
    ) -> InventoryResult<ClickSlotResponse> {
        if slot >= self.slot_count() {
            return Err(InventoryError::InvalidSlot {
                max: self.slot_count(),
                got: slot,
            });
        }

        let current_slot = self.get(slot).cloned();

        // validation:
        let slot_acceptance = self.slot_acceptance(slot).unwrap();
        let slot_rule = self.slot_rule(slot).unwrap();

        let res = Self::click_logic(
            current_slot,
            held,
            button,
            slot_acceptance,
            slot_rule,
            registry,
        )?;

        *self.slots.get_mut(slot).unwrap() = res.new_slot;
        Ok(ClickSlotResponse { held: res.new_held })
    }

    fn click_logic(
        current_slot: Option<ItemStack>,
        held: Option<ItemStack>,
        button: ClickButton,
        acceptance: SlotAcceptance,
        rule: SlotRule,
        registry: &ItemRegistry,
    ) -> InventoryResult<SlotLogicRes> {
        match (current_slot, held) {
            (None, None) => Ok(SlotLogicRes { new_held: None, new_slot: None }),
            (Some(s), None) => {
                let n = match button {
                    ClickButton::Primary => s.count().get(),
                    ClickButton::Secondary => {
                        (s.count().get() as f32 / 2.0).ceil() as u32
                    }
                };
                let new_held = n
                    .try_into()
                    .ok()
                    .map(|n| ItemStack { item: s.item.clone(), count: n });

                let new_slot = (s.count().get() - n)
                    .try_into()
                    .ok()
                    .map(|n| ItemStack { item: s.item, count: n });

                Ok(SlotLogicRes { new_held, new_slot })
            }
            (None, Some(h)) => {
                if acceptance.count < h.count.get() as usize {
                    return Err(InventoryError::Acceptance {
                        max: acceptance.count,
                        got: h.count.get() as usize,
                    });
                }

                let accepts = match rule {
                    SlotRule::Any => true,
                    SlotRule::CannotInsertByClick => false,
                    // TODO: more rules
                };

                if !accepts {
                    return Err(InventoryError::Rule);
                }

                let n = match button {
                    ClickButton::Primary => h.count().get(),
                    ClickButton::Secondary => 1,
                }
                .min(Self::get_stack_size(registry, &h.item).get());

                if n == 0 {
                    return Ok(SlotLogicRes { new_held: None, new_slot: None });
                }

                let new_held = n
                    .try_into()
                    .ok()
                    .map(|n| ItemStack { item: h.item.clone(), count: n });

                let new_slot = (h.count().get() - n)
                    .try_into()
                    .ok()
                    .map(|n| ItemStack { item: h.item, count: n });

                Ok(SlotLogicRes { new_held, new_slot })
            }
            (Some(s), Some(h)) if s.item_type() == h.item_type() => {
                let can_insert = acceptance.count >= h.count.get() as usize
                    && match rule {
                        SlotRule::Any => true,
                        SlotRule::CannotInsertByClick => false,
                        // TODO: more rules
                    };

                if can_insert {
                    let space = Self::get_stack_size(registry, &s.item)
                        .get()
                        .saturating_sub(s.count().get());

                    let n = match button {
                        ClickButton::Primary => h.count.get(),
                        ClickButton::Secondary => 1,
                    }
                    .min(space);

                    let new_slot = (s.count.get() + n)
                        .try_into()
                        .ok()
                        .map(|n| ItemStack { item: s.item, count: n });

                    let new_held = (h.count.get() - n)
                        .try_into()
                        .ok()
                        .map(|n| ItemStack { item: h.item, count: n });

                    Ok(SlotLogicRes { new_held, new_slot })
                } else {
                    let space = Self::get_stack_size(registry, &h.item)
                        .get()
                        .saturating_sub(h.count().get());

                    let n = space.min(s.count.get());

                    let new_slot = (s.count.get() - n)
                        .try_into()
                        .ok()
                        .map(|n| ItemStack { item: s.item, count: n });

                    let new_held = (h.count.get() + n)
                        .try_into()
                        .ok()
                        .map(|n| ItemStack { item: h.item, count: n });

                    Ok(SlotLogicRes { new_held, new_slot })
                }
            }
            (Some(s), Some(h)) => {
                let can_insert = acceptance.count >= h.count.get() as usize
                    && match rule {
                        SlotRule::Any => true,
                        SlotRule::CannotInsertByClick => false,
                        // TODO: more rules
                    };
                if !can_insert
                    || h.count().get()
                        > Self::get_stack_size(registry, &h.item).get()
                {
                    return Ok(SlotLogicRes { new_held: None, new_slot: None });
                }

                Ok(SlotLogicRes { new_held: Some(s), new_slot: Some(h) })
            }
        }
    }

    pub fn click_slot(
        &mut self,
        slot: usize,
        button: ClickButton,
        held: Option<ItemStack>,
        registry: &ItemRegistry,
    ) -> InventoryResult<ClickSlotResponse> {
        self.transaction(|this| {
            this.click_slot_impl(slot, button, held, registry)
        })
    }

    pub fn preview_click_slot(
        &self,
        slot: usize,
        button: ClickButton,
        held: Option<ItemStack>,
        registry: &ItemRegistry,
    ) -> InventoryResult<ClickSlotResponse> {
        self.preview_transaction(|this| {
            this.click_slot_impl(slot, button, held, registry)
        })
    }

    pub fn transaction<F, T, E>(&mut self, f: F) -> Result<T, E>
    where
        F: FnOnce(&mut Self) -> Result<T, E>,
    {
        let mut working = self.clone();
        let res = f(&mut working)?;
        *self = working;
        Ok(res)
    }

    pub fn preview_transaction<F, T, E>(&self, f: F) -> Result<T, E>
    where
        F: FnOnce(&mut Self) -> Result<T, E>,
    {
        let mut working = self.clone();
        let res = f(&mut working)?;
        Ok(res)
    }

    pub fn preview_insert(
        &self,
        registry: &ItemRegistry,
        slot: usize,
        stack: ItemStack,
    ) -> InventoryResult<InsertResponse> {
        self.preview_transaction(move |this| this.insert(registry, slot, stack))
    }

    pub fn preview_extract(
        &self,
        slot: usize,
        max_ammount: u32,
    ) -> InventoryResult<ExtractResponse> {
        self.preview_transaction(move |this| this.extract(slot, max_ammount))
    }

    pub fn get(&self, slot: usize) -> Option<&ItemStack> {
        self.slots.get(slot)?.as_ref()
    }
}

impl ItemDef {
    #[must_use]
    pub fn default_item_def(
        name: impl Into<String>,
        texture: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            default_stack_size: DEFAULT_DEFAULT_STACK_SIZE,
            texture: texture.into(),
            block: None,
        }
    }

    #[must_use]
    pub fn with_default_stack_size(self, size: NonZeroU32) -> Self {
        Self { default_stack_size: size, ..self }
    }

    #[must_use]
    pub fn for_block(self, name: impl Into<BlockId>) -> Self {
        Self { block: Some(name.into()), ..self }
    }
}

impl ItemStack {
    pub const fn id(&self) -> ItemId {
        self.item.id
    }

    pub const fn count(&self) -> NonZeroU32 {
        self.count
    }

    pub const fn item_type(&self) -> &ItemType {
        &self.item
    }

    pub const fn metadata(&self) -> &ItemMetadata {
        &self.item.metadata
    }
}
