use bevy::prelude::*;
use movement::{CameraSensitivity, FlyCamera};
use nortech_core::{
    TICK_PER_SECOND,
    player::{PLAYER_EYE_HEIGHT, PlayerId},
};

use crate::{
    Welcomed,
    logging::Logger,
    player::{
        break_block::BreakOverlayPlugin,
        gamepad::GamepadPlugin,
        inventory::{
            InventoryComponent, PlayerInventoryPlugin, PlayerInventoryState,
            toggle_inventory,
        },
        movement::{
            BodyStateComponent, BufferedInput, MovementMode,
            PhysicalTranslation, PreviousPhysicalTranslation, buffer_input,
            change_movement_mode, interpolate_translation, send_player_move,
            update_look, update_position,
        },
        place_blocks::PlaceBreakBlocksPlugin,
        targetted_block::TargetedBlockPlugin,
    },
    registry::{BlockRegistryRes, ItemRegistryRes, TierRegistryRes},
    sets::ClientSet,
};

pub mod break_block;
pub mod gamepad;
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
    PhysicalTranslation,
    PreviousPhysicalTranslation,
    InventoryComponent = InventoryComponent::default_for_player(),
    PlayerInventoryState,
    PlayerIdComponent,
)]
pub struct Player;

#[derive(Debug, Default, Component)]
pub struct PlayerIdComponent(pub Option<PlayerId>);

impl PlayerPlugin {
    const SPAWN_EYE_POSITION: Vec3 =
        Vec3::new(7.0, 7.0 + PLAYER_EYE_HEIGHT, 7.0);
    const SPAWN_EYE_DIRECTION: Vec3 = Vec3::new(1.0, 0.0, 0.0);

    fn spawn_player(mut commands: Commands) {
        commands.spawn((
            Player,
            PhysicalTranslation(Self::SPAWN_EYE_POSITION),
            PreviousPhysicalTranslation(Self::SPAWN_EYE_POSITION),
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
            (
                &mut Transform,
                &mut PhysicalTranslation,
                &mut PreviousPhysicalTranslation,
                &mut InventoryComponent,
                &mut PlayerIdComponent,
            ),
            With<Player>,
        >,
        mut block_r: ResMut<BlockRegistryRes>,
        mut item_r: ResMut<ItemRegistryRes>,
        mut tier_r: ResMut<TierRegistryRes>,
        logger: Res<Logger>,
    ) {
        // Block textures are rebuilt by `BlockTexturesPlugin` when the
        // registry changes.
        std::mem::swap(&mut block_r.0, &mut welcome.registries.blocks);
        logger.info(format!(
            "Loaded block registry with {} entries.",
            block_r.0.len()
        ));

        std::mem::swap(&mut item_r.0, &mut welcome.registries.items);
        logger.info(format!(
            "Loaded item registry with {} entries.",
            item_r.0.len()
        ));

        std::mem::swap(&mut tier_r.0, &mut welcome.registries.tiers);
        logger.info(format!(
            "Loaded tier registry with {} entries.",
            tier_r.0.len()
        ));

        player.0.translation = welcome.spawn;
        player.1.0 = welcome.spawn;
        player.2.0 = welcome.spawn;
        *player.3.as_deref_mut() = welcome.inventory.clone();
        player.4.0 = Some(welcome.player_id);
    }
}

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            TargetedBlockPlugin,
            PlaceBreakBlocksPlugin,
            PlayerInventoryPlugin,
            BreakOverlayPlugin,
            GamepadPlugin,
        ))
        .insert_resource(Time::<Fixed>::from_hz(f64::from(TICK_PER_SECOND)))
        .init_resource::<BufferedInput>()
        .add_systems(Startup, Self::spawn_player)
        .add_systems(Update, update_look.in_set(ClientSet::GameplayInput))
        .add_systems(Update, change_movement_mode.in_set(ClientSet::Input))
        .add_systems(Update, toggle_inventory.in_set(ClientSet::Input))
        .add_systems(
            RunFixedMainLoop,
            (
                buffer_input
                    .in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop),
                interpolate_translation
                    .in_set(RunFixedMainLoopSystems::AfterFixedMainLoop),
            ),
        )
        .add_systems(FixedUpdate, (update_position, send_player_move).chain())
        .add_observer(Self::get_welcomed);
    }
}
