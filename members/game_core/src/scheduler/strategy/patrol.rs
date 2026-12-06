use crate::prelude::*;

pub struct StragetyPatrol {
    path: Vec<Vec2>,
    path_step: usize,
    min_distance: i32,
    max_distance: i32,
    target: Option<EntityRef>,
}
