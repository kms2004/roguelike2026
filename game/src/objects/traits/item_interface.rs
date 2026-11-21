use std::{cell::RefCell, rc::Rc};

use crate::prelude::*;

pub trait ItemInterface {}

impl ItemInterface for WorldRef {}
