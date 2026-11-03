use crate::prelude::*;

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
    pub fn flip_interact(&mut self) {
        self.do_interact = !self.do_interact;
    }
    pub fn set_player(&mut self, player: EntityRef) {
        self.player = Some(player);
    }
    pub fn get_player(&self) -> &Option<EntityRef> {
        &self.player
    }
    pub fn player_action(&self, world: &mut World, input: u8, log: &mut Log) {
        let closure = if self.do_interact {
            |world, entity_ref, v, log| World::interact(world, entity_ref, v, log)
        } else {
            |world, entity_ref, v, log| World::move_by(world, entity_ref, v, log)
        };
        if let Some(player) = &self.player {
            closure(
                world,
                player,
                match input {
                    b'w' => Direction::North,
                    b's' => Direction::South,
                    b'd' => Direction::East,
                    b'a' => Direction::West,
                    _ => {
                        // print!("{}", input);
                        return;
                    }
                }
                .into(),
                log,
            );
        }
    }
    pub fn center_player(&self, camera: &mut Camera) {
        if let Some(player) = &self.player {
            camera.center(player.get_pos())
        };
    }
}
