use crate::prelude::*;

pub struct SkillsTab {
    selection: usize,
}

impl SkillsTab {
    pub fn new() -> Self {
        SkillsTab { selection: 0 }
    }

    pub fn selection_up(&mut self) {
        self.selection = if self.selection == 0 {
            0
        } else {
            self.selection - 1
        };
    }
    pub fn selection_down(&mut self) {
        // self.selection = (self.options.len() - 1).min(self.selection + 1);
    }
}

impl InterfaceTab for SkillsTab {
    fn get_name(&self) -> &'static str {
        "Skills"
    }

    fn key_press(
        &mut self,
        key: u8,
        _world: &mut WorldRef,
        _log: &mut Log,
        _camera: &mut Camera,
        _flow: &mut (FocusTarget, InterruptCommand),
    ) -> bool {
        match key {
            b'q' => return true,
            b'w' => self.selection_up(),
            b's' => self.selection_down(),
            _ => (),
        }
        false
    }

    fn write_buffer(&self, ui_buffer: &mut Buffer) {
        ui_buffer.push_text((0, 0), "SKILLS");
    }
}
