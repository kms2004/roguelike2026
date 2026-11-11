use crate::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FocusTarget {
    Player,
    Interface,
    MapSelection,
}

impl FocusTarget {
    pub fn key_press(self, key: u8, window: &mut Window) -> FocusTarget {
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
                9 => return FocusTarget::Interface, // TAB
                _ => (),
            },
            FocusTarget::Interface => match key {
                9 => return FocusTarget::Player, // TAB,
                _ => window.interface.key_press(key),
            },
            FocusTarget::MapSelection => todo!(),
        }
        self
    }
}
