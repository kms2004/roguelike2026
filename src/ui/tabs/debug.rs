use crate::prelude::*;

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
        self.selection = 0.max(self.selection - 1);
    }
    pub fn selection_down(&mut self) {
        self.selection = (self.options.len() - 1).min(self.selection + 1);
    }
}

impl InterfaceTab for TabDebug {
    fn get_name(&self) -> &'static str {
        "DEBUG"
    }

    fn update(&mut self, world: &mut Window) {
        ()
    }
    fn key_press(&mut self, key: u8) {
        todo!()
    }
    fn write_buffer(&self, ui_buffer: &mut Buffer) {
        ui_buffer.push_text((0, 0), "DEBUG");
    }
}
