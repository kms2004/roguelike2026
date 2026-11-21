use crate::{prelude::*, ui::interface::highlight_option};

/// pseudo tab responsible for closing the game
pub struct QuitTab {
    confirm: bool,
}

impl QuitTab {
    pub fn new() -> Self {
        QuitTab { confirm: false }
    }
}

impl InterfaceTab for QuitTab {
    fn get_name(&self) -> &'static str {
        "QUIT"
    }

    fn key_press(
        &mut self,
        key: u8,
        _world: &mut WorldRef,
        _log: &mut Log,
        _camera: &mut Camera,
        flow: &mut (FocusTarget, InterruptCommand),
    ) -> bool {
        match key {
            b'q' => return true,
            b'w' => self.confirm = false,
            b's' => self.confirm = true,
            b'e' => {
                if self.confirm {
                    flow.1 = InterruptCommand::QuitGame;
                }
                return true;
            }
            _ => (),
        }
        false
    }

    fn write_buffer(&self, ui_buffer: &mut Buffer) {
        ui_buffer.push_text((0, 0), "Do u really wanna quit?");
        if self.confirm {
            ui_buffer.push_text((0, 1), "NO");
            highlight_option(ui_buffer, (0, 2), "YES");
        } else {
            highlight_option(ui_buffer, (0, 1), "NO");
            ui_buffer.push_text((0, 2), "YES");
        }
    }
}
