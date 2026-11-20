use bevy::prelude as b;

pub mod world;

fn main() {
    b::App::new().add_plugins(b::DefaultPlugins).run();
}
