use crate::prelude::*;

pub struct EnvChar;
pub struct EnvChars;
pub struct EnvColour;

#[derive(Clone, PartialEq)]
pub struct EnvWall(char, ColourDouble);

impl Reflection for EnvWall {
    fn reflect() -> &'static str {
        "EnvWall"
    }
}

impl std::default::Default for EnvWall {
    fn default() -> Self {
        EnvWall('#', Colour::White.into())
    }
}

impl std::fmt::Display for EnvWall {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "EnvWall {} {}", self.0, self.1)
    }
}

impl GameDataParsing for EnvWall {
    fn parse(loader: &mut GameLoader, line: &[&str], line_nr: usize) {
        let param = if let Some(param) = line.first() {
            param
        } else {
            return;
        };
        match *param {
            "char" => EnvChar::parse(loader, line, line_nr),

            "colour" => EnvColour::parse(loader, line, line_nr),
            _ => "unknown parameter".print_error(line_nr),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct EnvDoor(char, char, ColourDouble);

impl std::default::Default for EnvDoor {
    fn default() -> Self {
        EnvDoor('_', 'D', Colour::White.into())
    }
}

impl Reflection for EnvDoor {
    fn reflect() -> &'static str {
        "EnvDoor"
    }
}

impl std::fmt::Display for EnvDoor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "EnvDoor o{} c{} {}", self.0, self.1, self.2)
    }
}

impl GameDataParsing for EnvDoor {
    fn parse(loader: &mut GameLoader, line: &[&str], line_nr: usize) {
        let param = if let Some(param) = line.first() {
            param
        } else {
            return;
        };
        match *param {
            "chars" => EnvChars::parse(loader, line, line_nr),
            "colour" => EnvColour::parse(loader, line, line_nr),
            _ => "unknown parameter".print_error(line_nr),
        }
    }
}

impl GameDataParsing for EnvChar {
    fn parse(loader: &mut GameLoader, line: &[&str], line_nr: usize) {
        if line.len() != 1 {
            "wrong amount of parameters for Object's char".print_error(line_nr);
            return;
        }
        loader.envwalls.tmp.0 = line.get(1).unwrap().chars().next().unwrap();
    }
}
impl GameDataParsing for EnvChars {
    fn parse(loader: &mut GameLoader, line: &[&str], line_nr: usize) {
        if line.len() != 2 {
            "wrong amount of parameters for Object's chars".print_error(line_nr);
            return;
        }
        (loader.envdoors.tmp.0, loader.envdoors.tmp.1) = (
            line.get(1).unwrap().chars().next().unwrap(),
            line.get(1).unwrap().chars().next().unwrap(),
        );
    }
}
impl GameDataParsing for EnvColour {
    fn parse(loader: &mut GameLoader, line: &[&str], line_nr: usize) {
        if line.len() != 1 {
            "wrong amount of parameters for Object's chars".print_error(line_nr);
            return;
        }
        if let Ok(colour_fg) = line.get(0).unwrap().to_lowercase().try_into()
            && let Ok(colour_bg) = line.get(0).unwrap().to_lowercase().try_into()
        {
            match loader.mode {
                LoadingMode::Object => {
                    loader.envwalls.tmp.1 = ColourDouble::new(colour_bg, colour_fg)
                }
                LoadingMode::Object_Door => {
                    loader.envdoors.tmp.2 = ColourDouble::new(colour_bg, colour_fg)
                }
                _ => "Not a valid argument for this data type".print_error(line_nr),
            }
        }
    }
}
