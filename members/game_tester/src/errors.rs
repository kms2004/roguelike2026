use game_core::prelude::*;

#[derive(Debug)]
pub enum TesterError {
    NotEnoughArguments,
    IoError(std::io::Error),
    LoadingError(LoadingError),
    SimErr(SimErr),
    KeyNotFound,
    WrongArgument,
    StarOperatorOnlyAtEnd,
    ConstraintError(String),
    NoConstraintsPath,
}

impl From<LoadingError> for TesterError {
    fn from(value: LoadingError) -> Self {
        TesterError::LoadingError(value)
    }
}

impl From<SimErr> for TesterError {
    fn from(value: SimErr) -> Self {
        TesterError::SimErr(value)
    }
}

impl From<std::io::Error> for TesterError {
    fn from(value: std::io::Error) -> Self {
        TesterError::IoError(value)
    }
}
