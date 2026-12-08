use glam::Vec3;

use crate::{
    entities::{BlockCtx, BlockEntity},
    items::ItemStack,
};

pub trait BlockEntityExtension: BlockEntity {
    fn drop_slot(&mut self, ctx: &mut BlockCtx<'_>, slot: usize) {
        let Some(inv) = self.inventory_mut() else {
            return;
        };
        let Some(stack) = inv.get(slot).cloned() else {
            return;
        };
        let _ = inv.extract(slot, stack.count().get());
        Self::drop_stack(ctx, stack.clone());
    }

    fn drop_inventory(&mut self, ctx: &mut BlockCtx<'_>) {
        let Some(inv) = self.inventory() else {
            return;
        };
        for slot in 0..inv.slot_count() {
            self.drop_slot(ctx, slot);
        }
    }

    fn drop_stack(ctx: &mut BlockCtx<'_>, stack: ItemStack) {
        ctx.drop(stack, ctx.pos.as_vec3() + Vec3::splat(0.5), Vec3::ZERO);
    }
}

impl<T: BlockEntity + ?Sized> BlockEntityExtension for T {}
