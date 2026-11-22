mod entities;
mod env;
mod game;
mod inventory;
mod item;
#[cfg(test)]
mod tests;

// use crate::prelude::*;

pub use entities::*;
pub use env::*;
pub use game::*;
pub use inventory::*;
pub use item::*;

pub struct Name;

pub trait LoaderLogError: std::fmt::Display {
    #[inline(always)]
    fn print_error(&self, line_nr: usize) {
        eprintln!("{}", format!("{line_nr:03}\t{self}").colour(ERROR_COLOUR))
    }
}
impl LoaderLogError for &str {}

trait LoaderLogPrint: Reflection {
    #[inline(always)]
    fn print_registered_name(line_nr: usize, name: &str) {
        println!(
            "{}",
            format!(
                "{line_nr:03}\tfound  {0:<CAT_LEN$}\t {name}",
                Self::reflect()
            )
            .colour(NOTIF_COLOUR)
        )
    }
}

impl<T: Reflection> LoaderLogPrint for T {}

pub trait GameDataParsing {
    fn parse(
        loader: &mut GameData,
        loading_state: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError>;
}
impl GameDataParsing for Name {
    #[inline(always)]
    fn parse<'a>(
        loader: &mut GameData,
        mode: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError> {
        if line.len() < 3 {
            return Err(LoadingError::WrongArgumentCount("Name", line_nr));
        }
        if loader.language != line.get(1).unwrap() {
            return Ok(());
        }
        let data = line
            .iter()
            .skip(2)
            .copied()
            .collect::<Vec<&str>>()
            .join(" ");
        match mode.1 {
            LoadingMode::Class => loader.classes.tmp.name = data.to_string(),
            LoadingMode::Skill => loader.skills.tmp.name = data.to_string(),
            LoadingMode::Race => loader.races.tmp.name = data.to_string(),
            LoadingMode::Entity => loader.entities.tmp.name = data.to_string(),
            LoadingMode::Item => loader.items.tmp.name = data.to_string(),
            LoadingMode::None => eprintln!("{line_nr} orphan name"),
            _ => {
                return Err(LoadingError::UnknownParameter(
                    "This type doesn't take a name".to_string(),
                    line_nr,
                ));
            }
        }
        Ok(())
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
