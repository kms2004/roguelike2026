use std::{
    cell::Cell,
    sync::mpsc::{Receiver, SendError, Sender},
};

use crate::ui::FocusTarget;

// pub static COMMAND_QUEUE: CommandQueue = CommandQueue::empty();

pub struct CommandQueue {
    internal: Cell<CommandQueueInternal>,
    // internal_swp: CommandQueueInternal,
}

struct CommandQueueInternal {
    pub sender: Option<Sender<GameCommand>>,
    pub receiver: Option<Receiver<GameCommand>>,
}

unsafe impl Sync for CommandQueue {}

impl CommandQueueInternal {
    const fn empty_cell() -> Cell<CommandQueueInternal> {
        Cell::new(Self::empty())
    }
    const fn empty() -> CommandQueueInternal {
        Self {
            sender: None,
            receiver: None,
        }
    }
}

impl From<(Sender<GameCommand>, Receiver<GameCommand>)> for CommandQueueInternal {
    fn from(value: (Sender<GameCommand>, Receiver<GameCommand>)) -> Self {
        CommandQueueInternal {
            sender: Some(value.0),
            receiver: Some(value.1),
        }
    }
}

impl CommandQueue {
    pub fn init(&self) {
        let new = std::sync::mpsc::channel().into();
        self.internal.replace(new);
    }
    pub const fn empty() -> CommandQueue {
        Self {
            internal: CommandQueueInternal::empty_cell(),
            // internal_swp: CommandQueueInternal {
            //     sender: None,
            //     receiver: None,
            // },
        }
    }
    pub fn read(&self) -> Option<GameCommand> {
        let value = self.internal.replace(CommandQueueInternal::empty());
        let ret = if let Some(recv) = &value.receiver
            && let Ok(command) = recv.try_recv()
        {
            Some(command)
        } else {
            None
        };
        self.internal.replace(value);
        ret
    }
    pub fn write(&self, command: GameCommand) -> Result<(), CommandQueueError> {
        let value = self.internal.replace(CommandQueueInternal::empty());
        let ret = if let Some(sndr) = &value.sender {
            Ok(sndr.send(command)?)
        } else {
            Err(CommandQueueError::NoSender)
        };
        self.internal.replace(value);
        ret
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
    ChangeFocus(FocusTarget),
    InterfaceMenu(&'static str),
}
