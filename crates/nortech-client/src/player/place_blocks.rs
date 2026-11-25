use bevy::prelude::*;
use nortech_core::{
    BlockId,
    protocol::{BreakBlockMsg, PlaceBlockMsg, transport::Connection},
};

use super::targetted_block::TargetedBlockPlugin;
use crate::{net::ClientConnectionRes, player::targetted_block::TargetedBlock};

pub struct PlaceBreakBlocksPlugin;

impl PlaceBreakBlocksPlugin {
    fn break_and_place_blocks(
        buttons: Res<ButtonInput<MouseButton>>,
        targeted_block: Res<TargetedBlock>,
        mut connection: ResMut<ClientConnectionRes>,
    ) {
        let Some(info) = targeted_block.0 else { return };
        if buttons.just_pressed(MouseButton::Left) {
            let _ = connection
                .0
                .get()
                .send(BreakBlockMsg { pos: info.block }.into());
        } else if buttons.just_pressed(MouseButton::Right) {
            let pos_of_block_to_place = info.block.facing(info.face);
            let _ = connection.0.get().send(
                PlaceBlockMsg {
                    pos: pos_of_block_to_place,
                    block: BlockId::STONE,
                }
                .into(),
            );
        }
    }
}

impl Plugin for PlaceBreakBlocksPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            Self::break_and_place_blocks
                .after(TargetedBlockPlugin::update_targeted_block),
        );
    }
}
