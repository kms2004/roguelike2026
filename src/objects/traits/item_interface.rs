use std::{cell::RefCell, rc::Rc};

use crate::prelude::*;

pub trait ItemInterface {
    fn new_item(&mut self, item: Rc<RefCell<dyn Item>>) -> ItemRef;
}

impl ItemInterface for WorldRef {
    fn new_item(&mut self, item: Rc<RefCell<dyn Item>>) -> ItemRef {
        ItemRef::new(item, &mut self.borrow_mut())
    }
}
