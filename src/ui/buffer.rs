use std::{
    fmt::Display,
    sync::{Arc, LockResult, Mutex, MutexGuard},
};

use crate::prelude::*;

pub struct Buffer {
    data: Arc<Mutex<[(char, ColourDouble)]>>,
    update: bool,
}

impl Buffer {
    pub fn new_buffer<const N: usize>() -> Buffer {
        Buffer {
            data: Arc::new(Mutex::new([(' ', ColourDouble::default()); N])),
            update: true,
        }
    }
    pub fn game_buffer() -> Buffer {
        const N: usize = (WIDTH * HEIGHT) as usize;
        Self::new_buffer::<N>()
    }
    pub fn ui_buffer() -> Buffer {
        const N: usize = (WIDTH / 2 * HEIGHT) as usize;
        Self::new_buffer::<N>()
    }
    pub fn update(&mut self) {
        self.update = true
    }
    pub fn lock(&mut self) -> LockResult<MutexGuard<'_, [(char, ColourDouble)]>> {
        self.data.lock()
    }
    pub fn clear(&mut self) {
        if let Ok(mut buffer) = self.data.lock() {
            buffer
                .iter_mut()
                .for_each(|a| *a = (' ', ColourDouble::default()));
        }
    }
    pub fn push_text(&mut self, pos: impl Into<Vec2>, text: &str) {
        let pos: Vec2 = pos.into();
        if pos.0 + pos.1 * WIDTH / 2 > WIDTH / 2 * HEIGHT {
            return;
        }
        if let Ok(mut buffer) = self.data.lock() {
            let base = ColourDouble::default();
            for (i, c) in text.chars().enumerate() {
                if let Some(spot) = buffer.get_mut((pos.0 + pos.1 * WIDTH / 2) as usize + i) {
                    *spot = (c, base)
                }
            }
        }
    }
    pub fn push_text_colour(&mut self, pos: impl Into<Vec2>, text: &str, colour: ColourDouble) {
        let pos: Vec2 = pos.into();
        if pos.0 + pos.1 * WIDTH / 2 > WIDTH / 2 * HEIGHT {
            return;
        }
        if let Ok(mut buffer) = self.data.lock() {
            for (i, c) in text.chars().enumerate() {
                if let Some(spot) = buffer.get_mut((pos.0 + pos.1 * WIDTH / 2) as usize + i) {
                    *spot = (c, colour)
                }
            }
        }
    }
}
