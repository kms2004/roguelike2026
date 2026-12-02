use crate::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FocusTarget {
    Player,
    Interface,
    MapSelection,
}

impl FocusTarget {
    pub fn key_press<W: WindowInterface<I>, I: InterfaceTrait>(
        self,
        key: u8,
        window: &mut W,
    ) -> FocusTarget {
        let world_ref = window.get_world_ref().clone();
        match self {
            FocusTarget::Player => match key {
                b'e' => window.get_mut_player_controls().flip_interact(),
                b'w' | b'd' | b'a' | b's' => window.player_action(key),
                9 => return FocusTarget::Interface, // TAB
                _ => (),
            },
            FocusTarget::Interface => match key {
                9 => return FocusTarget::Player, // TAB,
                _ => {
                    return window.handle_key_press(key);
                }
            },
            FocusTarget::MapSelection => match key {
                b'w' | b's' | b'd' | b'a' => {
                    world_ref.borrow_mut().area_selector.pos += Direction::try_from(key)
                        .expect("Prior match shouldn't pass incompatible values")
                        .into();
                    window.center_area_selector();
                }
                b'e' => {
                    window.call_area_selector();
                    // this **SCHEDULES** an update... might wanna rename it
                    window.update_world_buffer();
                    window.center_player();
                    return FocusTarget::Interface;
                }
                _ => (),
            },
        }
        self
    }
}

impl From<FocusTarget> for GameCommand {
    fn from(value: FocusTarget) -> Self {
        GameCommand::ChangeFocus(value)
    }
}
