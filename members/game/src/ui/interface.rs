use std::{cell::RefCell, fmt::Display, rc::Rc, slice::Iter};

use crate::prelude::*;

/// handles all the interface behaviour
pub trait InterfaceTab {
    fn get_name(&self) -> &'static str;
    // fn update(&mut self, world: &mut World);
    /// returns whether to return to the tab list
    fn key_press(
        &mut self,
        key: u8,
        world: &mut WorldRef,
        log: &mut Log,
        camera: &mut Camera,
        flow: &mut (FocusTarget, InterruptCommand),
    ) -> bool;
    fn write_buffer(&self, ui_buffer: &mut Buffer);
    fn update(&mut self) {}
}

pub type InterfaceRef = Rc<RefCell<dyn InterfaceTab>>;

/// base for interfaces
pub struct InterfaceScreen {
    interfaces: Vec<(InterfaceRef, &'static str)>,
    selection: usize,
    /// false in main menu, true in a tab
    is_inside: bool,
}

impl InterfaceScreen {
    pub fn new(world_ref: Rc<RefCell<World>>) -> Self {
        #[cfg(feature = "interactive")]
        let data_ref = world_ref.borrow().data.clone();
        let interfaces: Vec<(InterfaceRef, &'static str)> = vec![
            #[cfg(feature = "interactive")]
            (TabDebug::new(data_ref).into_ref(), "debug"),
            (SkillsTab::new().into_ref(), "skills"),
            (InventoryTab::new(world_ref).into_ref(), "inventory"),
            (QuitTab::new().into_ref(), "quit"),
        ];
        InterfaceScreen {
            interfaces,
            selection: 0,
            is_inside: false,
        }
    }
    pub fn select_by_name(&mut self, name: &str) {
        if let Some((number, (_, _))) = &self
            .interfaces
            .iter()
            .enumerate()
            .find(|(_, (_, nome))| *nome == name)
        {
            self.selection = *number;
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
        self.selection = (self.interfaces.len() - 1).min(self.selection + 1);
    }
    pub fn selection_enter(&mut self) {
        self.is_inside = true;
    }
    pub fn selection_back(&mut self) {
        self.is_inside = false;
    }
    pub fn current_interface(&self) -> &InterfaceRef {
        &self
            .interfaces
            .get(self.selection)
            .expect("Guardrails were exceeded")
            .0
    }
    pub fn current_interface_mut(&mut self) -> &mut InterfaceRef {
        &mut self
            .interfaces
            .get_mut(self.selection)
            .expect("Guardrails were exceeded")
            .0
    }
    // /// getting game data into the tab...
    // pub fn update(&mut self, world: &mut Window) {
    //     if let Some(selected) = self.interfaces.get_mut(self.selection) {
    //         selected.borrow_mut().update(world);
    //     }
    // }
    pub fn update(&mut self) {
        self.current_interface_mut().borrow_mut().update();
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
                .map(|x| x.0.borrow().get_name())
                .collect::<Vec<&str>>()
                .iter(),
            self.selection,
            (0, 0),
            ui_buffer,
        );
    }
    pub fn key_press(
        &mut self,
        key: u8,
        world: &mut WorldRef,
        log: &mut Log,
        camera: &mut Camera,
    ) -> (FocusTarget, InterruptCommand) {
        // eprintln!("interface handling key:{}", key as i32);
        let mut flow = (FocusTarget::Interface, InterruptCommand::None);
        if self.is_inside && key != 27 {
            if self
                .current_interface_mut()
                .borrow_mut()
                .key_press(key, world, log, camera, &mut flow)
            {
                self.is_inside = false;
            };
            return flow;
        }
        match key {
            b'w' => self.selection_up(),
            b's' => self.selection_down(),
            b'e' => self.selection_enter(),
            27 => self.selection_back(), // ESC
            _ => (),
        }
        (FocusTarget::Interface, InterruptCommand::None)
    }
}

pub fn display_options(
    options: Iter<impl Display>,
    selection: usize,
    corner: impl Into<Vec2>,
    ui_buffer: &mut Buffer,
) {
    let corner: Vec2 = corner.into();
    for (k, v) in options.enumerate() {
        if k == selection {
            highlight_option(ui_buffer, corner + (0, k as i32), v);
        } else {
            ui_buffer.push_text(corner + (0, k as i32), &v.to_string());
        }
    }
}

#[inline]
pub fn highlight_option(
    ui_buffer: &mut Buffer,
    pos: impl Into<Vec2>,
    text: impl std::fmt::Display,
) {
    let pos = pos.into();
    ui_buffer.push_text_colour(
        pos,
        &format!(" {}", text),
        ColourDouble::from_bg(Colour::Green),
    );
}
