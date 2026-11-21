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
            _ => Err(LoadingError::UnknownParameter(param.to_string(), line_nr)),
        }
    }
}

impl GameDataParsing for Char {
    fn parse(
        loader: &mut GameData,
        mode: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError> {
        if line.len() != 2 {
            return Err(LoadingError::WrongArgumentCount("Object's char", line_nr));
        }
        match mode.1 {
            LoadingMode::Entity => {
                loader.entities.tmp.char = line.get(1).unwrap().chars().next().unwrap()
            }
            LoadingMode::Object => {
                loader
                    .environment
                    .tmp
                    .set_chars(&[line.get(1).unwrap().chars().next().unwrap()])
            }
            _ => {
                return Err(LoadingError::UnknownParameter(
                    "This type doesn't take a char".to_string(),
                    line_nr,
                ));
            }
        };
        Ok(())
    }
}
impl GameDataParsing for EnvChars {
    fn parse(
        loader: &mut GameData,
        _mode: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError> {
        if line.len() != 3 {
            return Err(LoadingError::WrongArgumentCount("Object's chars", line_nr));
        }
        loader.environment.tmp.set_chars(&[
            line.get(1).unwrap().chars().next().unwrap(),
            line.get(2).unwrap().chars().next().unwrap(),
        ]);
        Ok(())
    }
}
impl GameDataParsing for Colour {
    fn parse(
        loader: &mut GameData,
        mode: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError> {
        if line.len() != 3 {
            return Err(LoadingError::WrongArgumentCount("Object's colour", line_nr));
        }
        let to_parse = [
            line.get(1).unwrap().to_lowercase(),
            line.get(2).unwrap().to_lowercase(),
        ];
        if let Ok(colour) = ColourDouble::try_from(to_parse) {
            match mode.1 {
                LoadingMode::Object => loader.environment.tmp.set_colour(colour),
                LoadingMode::Entity => loader.entities.tmp.colour = colour,
                _ => {
                    return Err(LoadingError::UnknownParameter(
                        "This type doesn't take colour".to_string(),
                        line_nr,
                    ));
                }
            };
            Ok(())
        } else {
            Err(LoadingError::FailedParsing("Object's colour", line_nr))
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
