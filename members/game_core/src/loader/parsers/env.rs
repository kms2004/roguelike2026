use crate::prelude::*;

pub struct Char;
pub struct EnvChars;
pub struct EnvKind;

impl GameDataParsing for EnvironmentPreset {
    fn parse(
        loader: &mut GameData,
        mode: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError> {
        let param = if let Some(param) = line.first() {
            param
        } else {
            return Ok(());
        };
        match *param {
            "char" => Char::parse(loader, mode, line, line_nr),
            "chars" => EnvChars::parse(loader, mode, line, line_nr),
            "kind" => EnvKind::parse(loader, mode, line, line_nr),
            "colour" => Colour::parse(loader, mode, line, line_nr),
            "inventory" | "inv" => InvParam::parse(loader, mode, line, line_nr),
            _ => Err(LoadingError::UnknownParameter(param.to_string(), line_nr)),
        }
    }
}

impl GameDataParsing for EnvKind {
    fn parse(
        loader: &mut GameData,
        _mode: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError> {
        if line.len() != 2 {
            return Err(LoadingError::WrongArgumentCount("Object's kind", line_nr));
        }
        if let Ok(kind) = line.get(1).unwrap().to_lowercase().try_into() {
            loader.environment.tmp.set_kind(kind);
            Ok(())
        } else {
            return Err(LoadingError::FailedParsing("Object's kind", line_nr));
        }
    }
}
