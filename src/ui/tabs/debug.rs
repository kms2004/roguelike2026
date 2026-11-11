use crate::{prelude::*, ui::interface::display_options};

pub struct TabDebug {
    options: &'static [&'static str],
    selection: usize,
}

impl TabDebug {
    pub fn new() -> TabDebug {
        TabDebug {
            options: &["write message"],
            selection: 0,
        }
    }
    pub fn selection_up(&mut self) {
        self.selection = if self.selection == 0 {
            0
        } else {
            self.selection - 1
        };
    }
    pub fn selection_down(&mut self) {
        self.selection = (self.options.len() - 1).min(self.selection + 1);
    }
    pub fn run_option(&mut self, _world: &mut World, log: &mut Log) {
        match self.selection {
            0 => {
                log.push_message(read_line());
            }
            _ => (),
        }
    }
}

impl InterfaceTab for TabDebug {
    fn get_name(&self) -> &'static str {
        "DEBUG"
    }
    // returns whether
    fn key_press(
        &mut self,
        key: u8,
        world: &mut World,
        log: &mut Log,
        _flow: &mut (FocusTarget, InterruptCommand),
    ) -> bool {
        match key {
            b'w' => self.selection_up(),
            b's' => self.selection_down(),
            b'q' => return true,
            b'e' => self.run_option(world, log),
            _ => (),
        }
        false
    }
    fn write_buffer(&self, ui_buffer: &mut Buffer) {
        ui_buffer.push_text((0, 0), "DEBUG");
        display_options(self.options.iter(), self.selection, (0, 1), ui_buffer);
    }
}
