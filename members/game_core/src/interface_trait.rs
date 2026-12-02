#![allow(type_alias_bounds)]

use std::{cell::RefCell, rc::Rc};

use crate::prelude::*;

pub type InterfaceRef<I: InterfaceTrait> = Rc<RefCell<I>>;

pub trait InterfaceTrait {
    fn handle_key_press(
        &mut self,
        key: u8,
        world_ref: WorldRef,
        camera: &mut Camera,
    ) -> FocusTarget;
}
