use crate::prelude::*;

pub struct SkillsTab {}

impl SkillsTab {
    pub fn new() -> Self {
        SkillsTab {}
    }
}

impl InterfaceTab for SkillsTab {
    fn get_name(&self) -> &'static str {
        "Skills"
    }

    fn key_press(
        &mut self,
        key: u8,
        world: &mut World,
        log: &mut Log,
        camera: &mut Camera,
        flow: &mut (FocusTarget, InterruptCommand),
    ) -> bool {
        match key {
            b'q' => return true,
            _ => (),
        }
        false
    }

    fn write_buffer(&self, ui_buffer: &mut Buffer) {
        ui_buffer.push_text((0, 0), "SKILLS");
    }
}
