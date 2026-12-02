use std::{cell::RefCell, fmt::Display, rc::Rc, slice::Iter};

use crate::prelude::*;

/// handles all the interface behaviour
pub trait InterfaceTab {
    fn get_name(&self) -> &'static str;
    // fn update(&mut self, world: &mut World);
    /// returns whether to return to the tab list
    fn key_press(&mut self, key: u8, world: &mut WorldRef, camera: &mut Camera) -> bool;
    fn write_buffer(&self, ui_buffer: &mut Buffer);
    fn update(&mut self) {}
}

pub type InterfaceTabRef = Rc<RefCell<dyn InterfaceTab>>;

#[derive(Clone)]
pub struct InterfaceScreen(pub InterfaceRef<InterfaceScreenInner>);

/// base for interfaces
struct InterfaceScreenInner {
    interfaces: Vec<(InterfaceTabRef, &'static str)>,
    selection: usize,
    /// false in main menu, true in a tab
    is_inside: bool,
}

impl InterfaceScreen {
    pub fn new(world_ref: Rc<RefCell<World>>) -> Self {
        #[cfg(feature = "interactive")]
        let data_ref = world_ref.borrow().data.clone();
        let interfaces: Vec<(InterfaceTabRef, &'static str)> = vec![
            #[cfg(feature = "interactive")]
            (TabDebug::new(data_ref).into_ref(), "debug"),
            (SkillsTab::new().into_ref(), "skills"),
            (InventoryTab::new(world_ref).into_ref(), "inventory"),
            (QuitTab::new().into_ref(), "quit"),
        ];
        InterfaceScreen(Rc::new(RefCell::new(InterfaceScreenInner {
            interfaces,
            selection: 0,
            is_inside: false,
        })))
    }
}

pub trait InterfaceScreenTrait {
    fn select_by_name(&mut self, name: &str);
    fn selection_up(&mut self);
    fn selection_down(&mut self);
    fn selection_enter(&mut self);
    fn selection_back(&mut self);
    fn current_interface(&self) -> InterfaceTabRef;
    fn update(&mut self);
    fn write_buffer(&self, ui_buffer: &mut Buffer);
    fn key_press(&mut self, key: u8, world: &mut WorldRef, camera: &mut Camera) -> FocusTarget;
}

impl InterfaceScreenTrait for InterfaceScreen {
    fn select_by_name(&mut self, name: &str) {
        let mut inner = self.0.borrow_mut();
        if let Some((number, (_, _))) = inner
            .interfaces
            .iter()
            .enumerate()
            .find(|(_, (_, nome))| *nome == name)
        {
            inner.selection = number;
        }
        inner.is_inside = true;
    }
    fn selection_up(&mut self) {
        let mut inner = self.0.borrow_mut();
        inner.selection = if inner.selection == 0 {
            0
        } else {
            inner.selection - 1
        };
    }
    fn selection_down(&mut self) {
        let mut inner = self.0.borrow_mut();
        inner.selection = (inner.interfaces.len() - 1).min(inner.selection + 1);
    }
    fn selection_enter(&mut self) {
        self.0.borrow_mut().is_inside = true;
    }
    fn selection_back(&mut self) {
        self.0.borrow_mut().is_inside = false;
    }
    fn current_interface(&self) -> InterfaceTabRef {
        let inner = self.0.borrow();
        inner
            .interfaces
            .get(inner.selection)
            .expect("Guardrails were exceeded")
            .0
            .clone()
    }
    // fn current_interface_mut(&mut self) -> &mut InterfaceTabRef {
    //     &mut self
    //         .interfaces
    //         .get_mut(self.selection)
    //         .expect("Guardrails were exceeded")
    //         .0
    // }
    // /// getting game data into the tab...
    // pub fn update(&mut self, world: &mut Window) {
    //     if let Some(selected) = self.interfaces.get_mut(self.selection) {
    //         selected.borrow_mut().update(world);
    //     }
    // }
    fn update(&mut self) {
        self.current_interface().borrow_mut().update();
    }
    fn write_buffer(&self, ui_buffer: &mut Buffer) {
        let inner = self.0.borrow();
        if inner.is_inside {
            self.current_interface()
                .borrow_mut()
                .write_buffer(ui_buffer);
            return;
        }
        display_options(
            inner
                .interfaces
                .iter()
                .map(|x| x.0.borrow().get_name())
                .collect::<Vec<&str>>()
                .iter(),
            inner.selection,
            (0, 0),
            ui_buffer,
        );
    }
    fn key_press(&mut self, key: u8, world_ref: &mut WorldRef, camera: &mut Camera) -> FocusTarget {
        // eprintln!("interface handling key:{}", key as i32);
        // let mut inner = self.borrow_mut();
        let mut flow = FocusTarget::Interface;
        if self.0.borrow().is_inside && key != 27 {
            if self
                .current_interface()
                .borrow_mut()
                .key_press(key, world_ref, camera)
            {
                self.0.borrow_mut().is_inside = false;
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
        FocusTarget::Interface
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

impl game_core::prelude::InterfaceTrait for InterfaceScreen {
    fn handle_key_press(
        &mut self,
        key: u8,
        mut world_ref: WorldRef,
        camera: &mut Camera,
    ) -> FocusTarget {
        self.key_press(key, &mut world_ref, camera)
    }
}
#[inline]
pub fn highlight_option(
    ui_buffer: &mut Buffer,
    pos: impl Into<Vec2>,
    text: impl std::fmt::Display,
) {
    let pos = pos.into();
    ui_buffer.push_text_colour(pos, &format!(" {}", text), HIGHLIGHT_BG);
}
