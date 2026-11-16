use crate::prelude::*;

pub struct EnvChar;
pub struct EnvChars;
pub struct EnvColour;
pub struct EnvKind;

impl GameDataParsing for EnvironmentPreset {
    fn parse(loader: &mut GameData, mode: &mut LoadingState, line: &[&str], line_nr: usize) {
        let param = if let Some(param) = line.first() {
            param
        } else {
            return;
        };
        match *param {
            "char" => EnvChar::parse(loader, mode, line, line_nr),
            "chars" => EnvChars::parse(loader, mode, line, line_nr),
            "kind" => EnvKind::parse(loader, mode, line, line_nr),
            "colour" => EnvColour::parse(loader, mode, line, line_nr),
            _ => "unknown parameter".print_error(line_nr),
        }
    }
}

impl GameDataParsing for EnvChar {
    fn parse(loader: &mut GameData, mode: &mut LoadingState, line: &[&str], line_nr: usize) {
        if line.len() != 2 {
            "wrong amount of parameters for Object's char".print_error(line_nr);
            return;
        }
        loader
            .environment
            .tmp
            .set_chars(&[line.get(1).unwrap().chars().next().unwrap()]);
    }
}
impl GameDataParsing for EnvChars {
    fn parse(loader: &mut GameData, mode: &mut LoadingState, line: &[&str], line_nr: usize) {
        if line.len() != 3 {
            "wrong amount of parameters for Object's chars".print_error(line_nr);
            return;
        }
        loader.environment.tmp.set_chars(&[
            line.get(1).unwrap().chars().next().unwrap(),
            line.get(2).unwrap().chars().next().unwrap(),
        ]);
    }
}
impl GameDataParsing for EnvColour {
    fn parse(loader: &mut GameData, mode: &mut LoadingState, line: &[&str], line_nr: usize) {
        if line.len() != 3 {
            "wrong amount of parameters for Object's chars".print_error(line_nr);
            return;
        }
        if let Ok(colour_fg) = line.get(0).unwrap().to_lowercase().try_into()
            && let Ok(colour_bg) = line.get(1).unwrap().to_lowercase().try_into()
        {
            loader
                .environment
                .tmp
                .set_colour(ColourDouble::new(colour_bg, colour_fg));
        } else {
            "colours couldn't be parsed".print_error(line_nr);
        }
    }
}

impl GameDataParsing for EnvKind {
    fn parse(loader: &mut GameData, mode: &mut LoadingState, line: &[&str], line_nr: usize) {
        if line.len() != 2 {
            "wrong amount of parameters for Object's kind".print_error(line_nr);
            return;
        }
        if let Ok(kind) = line.get(1).unwrap().to_lowercase().try_into() {
            loader.environment.tmp.set_kind(kind);
        } else {
            "kinds couldn't be parsed".print_error(line_nr);
        }
    }
}
