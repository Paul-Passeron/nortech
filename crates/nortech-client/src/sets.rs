use bevy::prelude::*;

/// The order of a client frame in `Update`. Plugins put their systems in one
/// of these instead of ordering against each other's systems directly.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ClientSet {
    /// Read local input: look, move.
    Input,
    /// Drain `ServerMsg`s and apply them to the replica world.
    Receive,
    /// Send `ClientMsg`s built from this frame's input (e.g. `PlayerMove`).
    Send,
    /// Turn world changes into meshes.
    Render,
    /// Render UI overlay
    Ui,
}

pub struct ClientSetsPlugin;

impl Plugin for ClientSetsPlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(
            Update,
            (
                ClientSet::Input,
                ClientSet::Receive,
                ClientSet::Send,
                ClientSet::Render,
                ClientSet::Ui,
            )
                .chain(),
        );
    }
}
