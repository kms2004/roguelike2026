/// struct responsible for holding and providing messages
pub struct Log {
    messages: Vec<String>,
    offset: usize,
    length: usize,
}

use std::iter::{Enumerate, Rev, Skip, Take};
use std::slice::Iter;

use crate::prelude::*;

/// We want an iterator over messages (Iter)
/// Skipping N elements from the end (Rev->Skip)
/// Enumerating as such (last element as first (0)) (Enumerate)
/// We take M elements (Take)
/// And then reverse it so we get the list from the top (oldest) to the bottom (latest)
pub type LogIter<'a> = Rev<Take<Skip<Enumerate<Rev<Iter<'a, String>>>>>>;

impl Log {
    pub fn new() -> Self {
        Log {
            messages: Vec::new(),
            offset: 0,
            length: LOG_HEIGHT,
        }
    }
    pub fn get_messages<'a>(&'a self) -> LogIter<'a> {
        self.messages
            .iter()
            .rev()
            .enumerate()
            .skip(self.offset)
            .take(self.length)
            .rev()
    }
    pub fn push_message(&mut self, message: impl ToString) {
        self.messages.push(message.to_string());
    }
    pub fn push_messages<const N: usize>(&mut self, messages: [impl ToString; N]) {
        for message in messages {
            self.messages.push(message.to_string());
        }
    }
    pub fn set_offset(&mut self, offset: usize) {
        self.offset = offset;
    }
    pub fn dec_offset(&mut self, step: usize) {
        if self.offset > step - 1 {
            self.offset -= step
        } else {
            self.offset = 0;
        }
    }
    pub fn inc_offset(&mut self, step: usize) {
        if self.messages.len() <= self.length {
            return;
        }
        self.offset = (self.offset + step).min(self.messages.len() - self.length)
        // .max(0)
    }
    pub fn set_length(&mut self, length: usize) {
        self.length = length;
    }
    pub fn length(&self) -> usize {
        self.length
    }
}
