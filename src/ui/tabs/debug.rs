use std::{cell::RefCell, rc::Rc};

use crate::{prelude::*, ui::interface::display_options};

pub struct TabDebug {
    options: &'static [&'static str],
    selection: usize,
    is_inside: bool,
    data_ref: Rc<RefCell<GameData>>,
}

impl TabDebug {
    pub fn new(data_ref: Rc<RefCell<GameData>>) -> TabDebug {
        TabDebug {
            options: &["write message", "teleport", "show_loaded"],
            selection: 0,
            is_inside: false,
            data_ref,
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
    pub fn run_option(&mut self, world: &mut World, log: &mut Log, camera: &mut Camera) {
        match self.selection {
            0 => {
                log.push_message(read_line());
            }
            1 => world
                .selector
                .reset(camera.pos() + HALF_CENTER)
                .set_callback(TeleportCallback {}.into_ref()),
            2 => self.is_inside = true,
            _ => (),
        }
    }
    fn write_datastats(&self, ui_buffer: &mut Buffer) {
        let data = self.data_ref.borrow();
        ui_buffer.push_text((0, 1), &format!("Classes: {}", data.classes.get_counter()));
        ui_buffer.push_text((0, 2), &format!("Skills: {}", data.skills.get_counter()));
        ui_buffer.push_text((0, 3), &format!("Races: {}", data.races.get_counter()));
        ui_buffer.push_text((0, 4), &format!("Env: {}", data.environment.get_counter()));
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
        camera: &mut Camera,
        flow: &mut (FocusTarget, InterruptCommand),
    ) -> bool {
        match key {
            b'w' => self.selection_up(),
            b's' => self.selection_down(),
            b'q' => {
                if self.is_inside {
                    self.is_inside = false
                } else {
                    return true;
                }
            }
            b'e' => {
                self.run_option(world, log, camera);
                if self.selection == 1 {
                    flow.0 = FocusTarget::MapSelection
                }
            }
            _ => (),
        }
        false
    }
    fn write_buffer(&self, ui_buffer: &mut Buffer) {
        ui_buffer.push_text((0, 0), "DEBUG");
        if self.is_inside {
            match self.selection {
                2 => self.write_datastats(ui_buffer),
                _ => ui_buffer.push_text_colour((0, 1), "no screen", Colour::Red.into()),
            }
        } else {
            display_options(self.options.iter(), self.selection, (0, 1), ui_buffer);
        }
    }
}

#[derive(Debug)]
struct TeleportCallback {}

impl SelectorCallback for TeleportCallback {
    fn call(&self, world: &mut World, player: &PlayerRef) {
        if let Some(player) = player {
            *player.borrow_mut().get_pos_mut() = world.selector.pos
        }
    }
}
