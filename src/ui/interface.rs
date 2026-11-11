use std::{any::Any, cell::RefCell, iter::Enumerate, rc::Rc, slice::Iter};

use crate::prelude::*;

/// handles all the interface behaviour
pub trait InterfaceTab {
    fn get_name(&self) -> &'static str;
    fn update(&mut self, world: &mut Window);
    fn key_press(&mut self, key: u8);
    fn write_buffer(&self, ui_buffer: &mut Buffer);
}

pub type InterfaceRef = Rc<RefCell<dyn InterfaceTab>>;

/// base for interfaces
pub struct InterfaceScreen {
    interfaces: Vec<InterfaceRef>,
    selection: usize,
    /// false in main menu, true in a tab
    is_inside: bool,
}

impl InterfaceScreen {
    pub fn new() -> Self {
        let mut interfaces: Vec<InterfaceRef> = Vec::new();
        interfaces.push(TabDebug::new().into_ref());
        interfaces.push(SkillsTab::new().into_ref());
        interfaces.push(InventoryTab::new().into_ref());
        InterfaceScreen {
            interfaces,
            selection: 0,
            is_inside: false,
        }
    }
    pub fn selection_up(&mut self) {
        self.selection = 0.max(self.selection - 1);
    }
    pub fn selection_down(&mut self) {
        self.selection = (self.interfaces.len() - 1).min(self.selection + 1);
    }
    pub fn selection_enter(&mut self) {
        self.is_inside = true;
    }
    pub fn selection_back(&mut self) {
        self.is_inside = false;
    }
    pub fn current_interface(&self) -> &InterfaceRef {
        self.interfaces
            .get(self.selection)
            .expect("Guardrails were exceeded")
    }
    pub fn current_interface_mut(&mut self) -> &mut InterfaceRef {
        self.interfaces
            .get_mut(self.selection)
            .expect("Guardrails were exceeded")
    }
    /// getting game data into the tab...
    pub fn update(&mut self, world: &mut Window) {
        if let Some(selected) = self.interfaces.get_mut(self.selection) {
            selected.borrow_mut().update(world);
        }
    }
    pub fn write_buffer(&self, ui_buffer: &mut Buffer) {
        if self.is_inside {
            self.current_interface()
                .borrow_mut()
                .write_buffer(ui_buffer);
            return;
        }
        display_options(
            self.interfaces
                .iter()
                .map(|x| x.borrow().get_name())
                .collect::<Vec<&str>>()
                .iter(),
            self.selection,
            (0, 0),
            ui_buffer,
        );
    }
    pub fn key_press(&mut self, key: u8) {
        if self.is_inside && key != 27 {
            self.current_interface_mut().borrow_mut().key_press(key);
            return;
        }
        match key {
            b'w' => self.selection_up(),
            b's' => self.selection_down(),
            b'd' => self.selection_enter(),
            27 => self.selection_back(), // ESC
            _ => (),
        }
    }
}

pub fn display_options(
    options: Iter<&str>,
    selection: usize,
    corner: impl Into<Vec2>,
    ui_buffer: &mut Buffer,
) {
    let corner: Vec2 = corner.into();
    for (k, v) in options.enumerate() {
        if k == selection {
            ui_buffer.push_text_colour(
                corner + (0, k as i32),
                &v,
                ColourDouble::from_bg(Colour::Green),
            );
        } else {
            ui_buffer.push_text((0, k as i32), v);
        }
    }
}
