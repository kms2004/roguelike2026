use crate::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FocusTarget {
    Player,
    Interface,
    MapSelection,
}

impl FocusTarget {
    pub fn key_press(self, key: u8, window: &mut Window) -> (FocusTarget, InterruptCommand) {
        match self {
            FocusTarget::Player => match key {
                b'e' => window.player_controls.flip_interact(),
                b'w' | b'd' | b'a' | b's' => {
                    window
                        .player_controls
                        .player_action(&mut window.world, key, &mut window.log);
                    window.player_controls.center_player(&mut window.camera);
                    window.world_buffer.update();
                }
                9 => return (FocusTarget::Interface, InterruptCommand::None), // TAB
                _ => (),
            },
            FocusTarget::Interface => match key {
                9 => return (FocusTarget::Player, InterruptCommand::None), // TAB,
                _ => {
                    return window
                        .interface
                        .key_press(key, &mut window.world, &mut window.log);
                }
            },
            FocusTarget::MapSelection => match key {
                b'w' => window.camera.translate(NORTH),
                b's' => window.camera.translate(SOUTH),
                b'd' => window.camera.translate(EAST),
                b'a' => window.camera.translate(WEST),
                b'e' => (), // callback for action
                _ => (),
            },
        }
        (self, InterruptCommand::None)
    }
}
