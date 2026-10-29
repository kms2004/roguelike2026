/// struct responsible for holding and providing messages
pub struct Log {
    messages: Vec<String>,
    offset: usize,
    length: usize,
}

use std::iter::{Enumerate, Rev, Skip, Take};
use std::slice::Iter;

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
            length: 5,
        }
    }
    pub fn get_messages<'a>(&'a self) -> LogIter<'a> {
        self.messages
            .iter()
            .into_iter()
            .rev()
            .enumerate()
            .skip(self.offset)
            .take(self.length)
            .rev()
    }
    pub fn push_message(&mut self, message: impl ToString) {
        self.messages.push(message.to_string());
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
        self.offset = (self.offset + step)
            .min(self.messages.len() - self.length)
            .max(0)
    }
    pub fn set_length(&mut self, length: usize) {
        self.length = length;
    }
    pub fn length(&self) -> usize {
        self.length
    }
}

#[test]
/// check if offsetting works properly
fn test_log() -> Result<(), String> {
    let mut log: Log = Log::new();
    const MSG: [&str; 5] = [
        "5.Player decided to purse violin classes",
        "4.Enemy took the flag",
        "3.Never gonna give u up",
        "2.Enter passphrase for key...",
        "1.libva error: vaGetDriverNames()",
    ];
    let offset = 3;
    log.set_length(5);
    log.set_offset(offset);
    for msg in MSG {
        println!("{}", msg);
        log.push_message(msg);
    }
    let mut bmsg;
    for (n, msg) in log.get_messages() {
        println!("{}", msg);
        bmsg = MSG.get(4 - (offset + n)).unwrap();
        if bmsg != msg {
            return Err(format!("{}!={}", bmsg, msg));
        }
    }
    Ok(())
}
