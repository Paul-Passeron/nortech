use std::error::Error;

use glam::Vec3;

use crate::{
    BlockId, BlockPos, World,
    inventory::Inventory,
    items::ItemStack,
    menu::{ClickButton, MenuView},
    player::PlayerId,
    registry::Registries,
};

pub mod extension;

pub struct BlockCtx<'a> {
    pub pos: BlockPos,
    pub world: &'a World,
    pub registries: &'a Registries,
    cmds: &'a mut Vec<WorldCmd>,
}

pub enum WorldCmd {
    /// Breaks a block, if any at `pos`
    BreakBlock { pos: BlockPos },

    /// Places `block` at `pos` if the containing chunk is loaded. `block` ==
    /// `BlockId::AIR` is not accepted, and will simply be discarded
    PlaceBlock { block: BlockId, pos: BlockPos },

    /// Drop `item` on the ground at the given position and velocity
    Drop { item: ItemStack, pos: Vec3, velocity: Vec3 },

    /// Give items to `player`, and drop the overflowing items to the ground
    Give { player: PlayerId, items: Vec<ItemStack> },
}

impl<'a> BlockCtx<'a> {
    pub const fn new(
        pos: BlockPos,
        world: &'a World,
        registries: &'a Registries,
        cmds: &'a mut Vec<WorldCmd>,
    ) -> Self {
        Self { pos, world, registries, cmds }
    }

    /// Appends a break block command, to be ran in the current tick. If the
    /// block cannot be placed according to the current state of the world,
    /// `false` is returned and the command isn't sent. Open question: should we
    /// really do that, or allow commands that seem erroneous, but will be fine
    /// due to command queuing.
    pub fn break_block(&mut self, pos: BlockPos) -> bool {
        if !self.world.is_loaded(pos.chunk()) {
            return false;
        }
        if self.world.get_block_or_air(pos) == BlockId::AIR {
            return false;
        }
        self.cmds.push(WorldCmd::BreakBlock { pos });
        true
    }

    /// Appends a place block command, returns `false` if the current state
    /// of the world allows it.
    pub fn place_block(&mut self, block: BlockId, pos: BlockPos) -> bool {
        if !self.world.is_loaded(pos.chunk()) {
            return false;
        }
        if self.world.get_block_or_air(pos) != BlockId::AIR {
            return false;
        }
        self.cmds.push(WorldCmd::PlaceBlock { block, pos });
        true
    }

    pub fn drop(&mut self, item: ItemStack, pos: Vec3, velocity: Vec3) -> bool {
        let chunk = BlockPos::from(pos).chunk();
        if !self.world.is_loaded(chunk) {
            return false;
        }
        self.cmds.push(WorldCmd::Drop { item, pos, velocity });
        true
    }

    pub fn give(&mut self, player: PlayerId, items: Vec<ItemStack>) {
        if items.is_empty() {
            return;
        }
        self.cmds.push(WorldCmd::Give { player, items });
    }
}

pub trait BlockEntity: Send + 'static {
    fn tick(&mut self, ctx: &mut BlockCtx<'_>);

    fn on_use(
        &mut self,
        _ctx: &mut BlockCtx<'_>,
        _by: PlayerId,
    ) -> Option<MenuView> {
        None
    }

    fn on_removed(&mut self, _ctx: &mut BlockCtx<'_>) {}

    fn inventory(&self) -> Option<&Inventory> {
        None
    }

    fn inventory_mut(&mut self) -> Option<&mut Inventory> {
        None
    }

    fn on_inventory_changed(&mut self, _ctx: &mut BlockCtx<'_>) {}

    fn on_menu_click(
        &mut self,
        ctx: &mut BlockCtx<'_>,
        slot: u16,
        button: ClickButton,
        held: &mut Option<ItemStack>,
    ) {
        let Some(inventory) = self.inventory_mut() else { return };
        if let Ok(res) = inventory.click_slot(
            slot.into(),
            button,
            held.clone(),
            &ctx.registries.items,
        ) && res.held != *held
        {
            *held = res.held;
            self.on_inventory_changed(ctx);
        }
    }

    fn save(&self) -> Vec<u8>;
}

pub trait BlockEntityType: Send + Sync + 'static {
    fn create(&self) -> Box<dyn BlockEntity>;
    fn load(
        &self,
        bytes: &[u8],
    ) -> Result<Box<dyn BlockEntity>, Box<dyn Error>>;
}
