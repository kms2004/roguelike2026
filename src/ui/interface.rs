use std::{cell::RefCell, rc::Rc};

use crate::prelude::*;

/// handles all the interface behaviour
pub trait InterfaceTab {
    fn get_name(&self) -> &'static str;
    fn update(&mut self, world: &mut Window);
    fn key_press(&mut self, code: char);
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
        interfaces.push(SkillsTab::new().into_ref());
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
    /// getting game data into the tab...
    pub fn update(&mut self, world: &mut Window) {
        if let Some(selected) = self.interfaces.get_mut(self.selection) {
            selected.borrow_mut().update(world);
        }
    }
    pub fn write_buffer(&self, ui_buffer: &mut Buffer) {}
}
