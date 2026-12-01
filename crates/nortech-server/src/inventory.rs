use nortech_core::{
    items::{InsertResponse, ItemStack},
    player::PlayerId,
};

use crate::Server;

impl Server {
    pub fn get_first_free_slot_in_client_inventory_accepting(
        &self,
        stack: &ItemStack,
        player: PlayerId,
    ) -> Option<usize> {
        let state = self.player_state(player);
        (0..state.inventory.slot_count()).find(|&slot| {
            state.inventory.preview_insert(
                &self.registries.items,
                slot,
                stack.clone(),
            ) == Ok(InsertResponse { leftover: None })
        })
    }
}
