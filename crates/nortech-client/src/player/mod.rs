use bevy::prelude::*;
use movement::{CameraSensitivity, FlyCamera};
use nortech_core::player::PLAYER_EYE_HEIGHT;

use crate::{
    Welcomed,
    logging::Logger,
    player::{
        inventory::{
            InventoryComponent, PlayerInventoryPlugin, PlayerInventoryState,
        },
        movement::{
            BodyStateComponent, MovementMode, change_movement_mode,
            send_player_move, update_look, update_position,
        },
        place_blocks::PlaceBreakBlocksPlugin,
        targetted_block::TargetedBlockPlugin,
    },
    registry::{BlockRegistryRes, ItemRegistryRes},
    sets::ClientSet,
};

pub mod inventory;
pub mod movement;
pub mod place_blocks;
pub mod targetted_block;

pub struct PlayerPlugin;

#[derive(Debug, Component)]
#[require(
    CameraSensitivity,
    Transform,
    MovementMode,
    BodyStateComponent,
    InventoryComponent = InventoryComponent::default_for_player(),
    PlayerInventoryState,
)]
pub struct Player;

impl PlayerPlugin {
    const SPAWN_EYE_POSITION: Vec3 =
        Vec3::new(7.0, 7.0 + PLAYER_EYE_HEIGHT, 7.0);
    const SPAWN_EYE_DIRECTION: Vec3 = Vec3::new(1.0, 0.0, 0.0);

    fn spawn_player(mut commands: Commands) {
        commands.spawn((
            Player,
            Visibility::default(),
            Transform::from_translation(Self::SPAWN_EYE_POSITION).looking_at(
                Self::SPAWN_EYE_POSITION + Self::SPAWN_EYE_DIRECTION,
                Vec3::Y,
            ),
            FlyCamera,
        ));
    }

    fn get_welcomed(
        mut welcome: On<Welcomed>,
        mut player: Single<
            (&mut Transform, &mut InventoryComponent),
            With<Player>,
        >,
        mut block_r: ResMut<BlockRegistryRes>,
        mut item_r: ResMut<ItemRegistryRes>,
        logger: Res<Logger>,
    ) {
        // Block textures are rebuilt by `BlockTexturesPlugin` when the
        // registry changes.
        std::mem::swap(&mut block_r.0, &mut welcome.registries.blocks);
        logger.info(format!(
            "Loaded block registry with {} entries.",
            block_r.0.count()
        ));

        std::mem::swap(&mut item_r.0, &mut welcome.registries.items);
        logger.info(format!(
            "Loaded item registry with {} entries.",
            item_r.0.len()
        ));

        player.0.translation = welcome.spawn;
        *player.1.as_deref_mut() = welcome.inventory.clone();
    }
}

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            TargetedBlockPlugin,
            PlaceBreakBlocksPlugin,
            PlayerInventoryPlugin,
        ))
        .add_systems(Startup, Self::spawn_player)
        .add_systems(Update, update_look.in_set(ClientSet::GameplayInput))
        .add_systems(
            Update,
            (change_movement_mode, update_position)
                .chain()
                .in_set(ClientSet::Input),
        )
        .add_systems(Update, send_player_move.in_set(ClientSet::Send))
        .add_observer(Self::get_welcomed);
    }
}
