use std::{
    cell::UnsafeCell,
    sync::mpsc::{Receiver, SendError, Sender},
};

pub static mut COMMAND_QUEUE: CommandQueue = CommandQueue::empty();

pub struct CommandQueue {
    internal: UnsafeCell<CommandQueueInternal>,
}

struct CommandQueueInternal {
    pub sender: Option<Sender<GameCommand>>,
    pub receiver: Option<Receiver<GameCommand>>,
}

unsafe impl Sync for CommandQueue {}

impl CommandQueueInternal {
    const fn empty() -> UnsafeCell<CommandQueueInternal> {
        UnsafeCell::new(Self {
            sender: None,
            receiver: None,
        })
    }
}

impl CommandQueue {
    pub fn init(&self) {
        let (sender, receiver) = std::sync::mpsc::channel();
        unsafe {
            let mut internal = self.internal.get().read();
            internal.sender = Some(sender);
            internal.receiver = Some(receiver)
        }
    }
    pub const fn empty() -> CommandQueue {
        Self {
            internal: CommandQueueInternal::empty(),
        }
    }
    pub fn read(&self) -> Option<GameCommand> {
        unsafe {
            let internal = self.internal.get().read();
            if let Some(recv) = internal.receiver
                && let Ok(command) = recv.try_recv()
            {
                Some(command)
            } else {
                None
            }
        }
    }
    pub fn write(&self, command: GameCommand) -> Result<(), CommandQueueError> {
        unsafe {
            let internal = self.internal.get().read();
            if let Some(sndr) = internal.sender {
                Ok(sndr.send(command)?)
            } else {
                Err(CommandQueueError::NoSender)
            }
        }
    }
}

#[derive(Debug)]
pub enum CommandQueueError {
    NoSender,
    SendError(SendError<GameCommand>),
}

impl From<SendError<GameCommand>> for CommandQueueError {
    fn from(value: SendError<GameCommand>) -> Self {
        CommandQueueError::SendError(value)
    }
}

/// escalated from deeper code to the Window layer
/// only for major, one-off actions
pub enum GameCommand {
    // drop **all** the game data, entities, classes, presets and more :)
    DropData,
    QuitGame,
    None,
}
