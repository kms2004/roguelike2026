/// struct responsible for holding and providing messages
pub struct LogInternal {
    pub messages: Vec<String>,
    pub offset: usize,
    pub length: usize,
    pub log_loading: bool,
}

unsafe impl Sync for Log {}

pub struct Log {
    internal: Cell<LogInternal>,
}

impl Log {
    pub const fn empty() -> Self {
        Self {
            internal: Cell::new(LogInternal::new()),
        }
    }

    pub fn set_log_loading(&self, state: bool) {
        let value = self.internal.as_ptr();
        unsafe {
            if let Some(mut_ref) = value.as_mut() {
                mut_ref.log_loading = state;
            }
        }
    }

    pub fn push_message(&self, message: impl ToString) {
        let value = self.internal.as_ptr();
        unsafe {
            if let Some(mut_ref) = value.as_mut() {
                mut_ref.push_message(message);
            }
        }
    }

    pub fn loading_log(&self, message: impl ToString) {
        let value = self.internal.as_ptr();
        unsafe {
            if let Some(mut_ref) = value.as_mut() {
                if mut_ref.log_loading {
                    mut_ref.push_message(message);
                }
            }
        }
    }

    pub fn push_messages<const N: usize>(&self, messages: [impl ToString; N]) {
        let value = self.internal.as_ptr();
        unsafe {
            if let Some(mut_ref) = value.as_mut() {
                mut_ref.push_messages(messages);
            }
        }
    }

    pub fn get_messages<'a>(&'a self) -> Option<LogIter<'a>> {
        unsafe {
            if let Some(obj_ref) = self.internal.as_ptr().as_ref() {
                Some(obj_ref.get_messages())
            } else {
                None
            }
        }
    }
    pub fn get_all_messages<'a>(&'a self) -> Option<&'a Vec<String>> {
        unsafe {
            if let Some(obj_ref) = self.internal.as_ptr().as_ref() {
                Some(&obj_ref.messages)
            } else {
                None
            }
        }
    }
    pub fn inc_offset(&self) {
        unsafe {
            if let Some(obj_ref) = self.internal.as_ptr().as_mut() {
                obj_ref.inc_offset(obj_ref.length);
            }
        }
    }
    pub fn dec_offset(&self) {
        unsafe {
            if let Some(obj_ref) = self.internal.as_ptr().as_mut() {
                obj_ref.dec_offset(obj_ref.length);
            }
        }
    }
}

use std::cell::Cell;
use std::iter::{Enumerate, Rev, Skip, Take};
use std::slice::Iter;

use crate::prelude::*;

/// We want an iterator over messages (Iter)
/// Skipping N elements from the end (Rev->Skip)
/// Enumerating as such (last element as first (0)) (Enumerate)
/// We take M elements (Take)
/// And then reverse it so we get the list from the top (oldest) to the bottom (latest)
pub type LogIter<'a> = Rev<Take<Skip<Enumerate<Rev<Iter<'a, String>>>>>>;

impl LogInternal {
    pub const fn new() -> Self {
        LogInternal {
            messages: Vec::new(),
            offset: 0,
            length: LOG_HEIGHT,
            log_loading: false,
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
