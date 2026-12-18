use crate::{
    player::{PlayerId, PlayerPosition},
    registrar::Registrar,
};

mod hook_ctx;

pub use hook_ctx::*;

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

    fn on_tick_begin(&mut self, _ctx: &mut HookCtx) {}
    fn on_tick_end(&mut self, _ctx: &mut HookCtx) {}
}
