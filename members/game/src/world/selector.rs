use std::{cell::RefCell, rc::Rc};

use crate::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum AreaSelectorShape {
    #[default]
    Point,
}

#[derive(Clone, Debug, Default)]
pub struct AreaSelector {
    pub pos: Vec2,
    pub initial: Vec2,
    pub limit: Option<usize>,
    pub shape: AreaSelectorShape,
    callback: Option<SelectorCallbackRef>,
}

impl AreaSelector {
    /// reset to given position as both current and initial, limit to None, shape to Point
    pub fn reset(&mut self, pos: Vec2) -> &mut Self {
        self.pos = pos;
        self.initial = pos;
        self.limit = None;
        self.shape = AreaSelectorShape::Point;
        self.callback = None;
        self
    }
    pub fn set_limit(&mut self, limit: usize) -> &mut Self {
        self.limit = Some(limit);
        self
    }
    pub fn no_limit(&mut self) -> &mut Self {
        self.limit = None;
        self
    }
    pub fn set_shape(&mut self, shape: AreaSelectorShape) -> &mut Self {
        self.shape = shape;
        self
    }
    pub fn set_callback(&mut self, selector: SelectorCallbackRef) {
        self.callback = Some(selector);
    }
    pub fn no_callback(&mut self) {
        self.callback = None;
    }
    // pub fn callback(&mut self, world: &mut World, player: &PlayerRef) {
    //     if let Some(callback) = &self.callback {
    //         callback.borrow_mut().call(self, world, player);
    //     }
    // }
    pub fn callback(&self) -> Option<SelectorCallbackRef> {
        self.callback.clone()
    }
}

pub type SelectorCallbackRef = Rc<RefCell<dyn SelectorCallback>>;

pub trait SelectorCallback: std::fmt::Debug {
    fn call(&self, world: &mut WorldRef, player: &PlayerRef);
}

#[derive(Debug, Default)]
pub enum InvTabSelector {
    #[default]
    Player,
    Inventory(InvRef),
}

impl InvTabSelector {
    pub fn get_inventory<'a>(&self, world_ref: &WorldRef) -> Option<InvRef> {
        Some(match &self {
            InvTabSelector::Player => world_ref.get_player_inventory()?,
            InvTabSelector::Inventory(inv_ref) => inv_ref.clone(),
        })
    }
}
