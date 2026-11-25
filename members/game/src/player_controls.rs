use crate::prelude::*;

pub type PlayerRef = Option<EntityRef>;

pub struct PlayerControls {
    player: Option<EntityRef>,
    /// default action for directional keys is moving
    /// by flipping this flag a direction action is performed instead
    /// **it should be deactivated on both second activation or directional input**
    do_interact: bool,
}

impl PlayerControls {
    pub fn new() -> Self {
        PlayerControls {
            player: None,
            do_interact: false,
        }
    }
    #[inline]
    pub fn flip_interact(&mut self) {
        self.do_interact = !self.do_interact;
    }
    pub fn get_interact(&self) -> bool {
        self.do_interact
    }
    pub fn set_player(&mut self, player: &EntityRef) {
        self.player = Some(player.clone());
    }
    pub fn get_player_mut(&mut self) -> &mut Option<EntityRef> {
        &mut self.player
    }
    pub fn get_player(&self) -> &Option<EntityRef> {
        &self.player
    }
    pub fn player_action(&mut self, world_ref: &mut WorldRef, input: u8, log: &mut Log) {
        // on moving away, close the inventory
        world_ref.reset_invtab();
        if let Some(player) = &self.player {
            let direction = match input {
                b'w' => Direction::North,
                b's' => Direction::South,
                b'd' => Direction::East,
                b'a' => Direction::West,
                _ => {
                    // print!("{}", input);
                    return;
                }
            }
            .into();
            if self.do_interact {
                world_ref.interact(player, direction, log);
                self.flip_interact();
            } else {
                world_ref.move_by(player, direction, log);
            }
        }
    }
    pub fn center_player(&self, camera: &mut Camera) {
        if let Some(player) = &self.player {
            camera.center(player.get_pos())
        };
    }
}
