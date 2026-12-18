use glam::Vec3;

use crate::{
    BlockId, BlockPos, World,
    entities::WorldCmd,
    items::ItemStack,
    player::{PlayerId, PlayerPosition},
    registrar::Registrar,
    registry::Registries,
};

pub struct HookCtx<'a> {
    pub world: &'a World,
    pub registries: &'a Registries,
    pub cmds: &'a mut Vec<WorldCmd>,
}

impl<'a> HookCtx<'a> {
    pub const fn new(
        world: &'a World,
        registries: &'a Registries,
        cmds: &'a mut Vec<WorldCmd>,
    ) -> Self {
        Self { world, registries, cmds }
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

pub trait Mod: Send + Sync {
    fn namespace(&self) -> &'static str;
    fn register(&self, r: &mut Registrar);
    fn on_player_connected(
        &mut self,
        _player: PlayerId,
        _name: String,
        _position: PlayerPosition,
        _ctx: &mut HookCtx,
    ) {
    }
}
