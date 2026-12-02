use crate::prelude::*;

pub trait WindowInterface<I: InterfaceTrait> {
    fn get_mut_player_controls(&mut self) -> &mut PlayerControls;
    fn get_player_controls(&self) -> &PlayerControls;
    fn get_world_ref(&self) -> WorldRef;
    fn update_world_buffer(&mut self);
    fn get_mut_camera(&mut self) -> &mut Camera;
    fn get_camera(&self) -> &Camera;
    fn center_player(&mut self) {
        let pos = if let Some(player) = &self.get_player_controls().get_player() {
            player.get_pos()
        } else {
            return;
        };
        self.get_mut_camera().center(pos)
    }
    fn center_area_selector(&mut self) {
        let pos = self.get_world_ref().get_area_selector_pos();
        self.get_mut_camera().center(pos);
    }
    fn get_viewport(&self) -> Vec2 {
        self.get_camera().viewport()
    }
    fn handle_key_press(&mut self, key: u8) -> FocusTarget {
        let world_ref = self.get_world_ref().clone();
        let mut interface_ref = self.get_interface();
        interface_ref.handle_key_press(key, world_ref, self.get_mut_camera())
    }
    fn get_interface(&self) -> I;
    fn call_area_selector(&mut self) {
        let mut world_ref = self.get_world_ref().clone();
        if let Some(callback) = world_ref.get_area_selector_callback() {
            callback
                .borrow_mut()
                .call(&mut world_ref, self.get_player_controls().get_player());
        }
    }
    fn player_action(&mut self, key: u8) {
        let mut world_ref = self.get_world_ref().clone();
        self.get_mut_player_controls()
            .player_action(&mut world_ref, key);
        self.center_player();
        self.update_world_buffer();
    }
}
