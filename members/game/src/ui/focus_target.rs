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
                    window.player_controls.player_action(
                        &mut window.world_ref,
                        key,
                        &mut window.log,
                    );
                    window.player_controls.center_player(&mut window.camera);
                    window.world_buffer.update();
                }
                9 => return FocusTarget::Interface, // TAB
                _ => (),
            },
            FocusTarget::Interface => match key {
                9 => return FocusTarget::Player, // TAB,
                _ => {
                    return window.interface.key_press(
                        key,
                        &mut window.world_ref,
                        &mut window.log,
                        &mut window.camera,
                    );
                }
            },
            FocusTarget::MapSelection => match key {
                b'w' | b's' | b'd' | b'a' => {
                    window.world_ref.borrow_mut().area_selector.pos += Direction::try_from(key)
                        .expect("Prior match shouldn't pass incompatible values")
                        .into();
                    window.center_camera(window.world_ref.get_area_selector_pos());
                }
                b'e' => {
                    if let Some(callback) = window.world_ref.get_area_selector_callback() {
                        callback
                            .borrow_mut()
                            .call(&mut window.world_ref, window.player_controls.get_player());
                    }
                    // this **SCHEDULES** an update... might wanna rename it
                    window.world_buffer.update();
                    if let Some(player) = window.player_controls.get_player() {
                        window.camera.center(player.get_pos());
                    }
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
