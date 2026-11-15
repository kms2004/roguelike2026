use crate::{game::loader::game_loader::GameLoader, prelude::*};

pub struct ClassSkill;
pub struct ReqClassMax;
pub struct ReqLevel;
pub struct ReqClass;
pub struct ReqRace;
pub struct Name;

pub trait GameDataParsing {
    fn parse(loader: &mut GameLoader, line: &[&str], line_nr: usize);
}

pub const ERROR_COLOUR: ColourDouble = ColourDouble::new(Colour::Red, Colour::Black);
pub const NOTIF_COLOUR: ColourDouble = ColourDouble::new(Colour::BrightYellow, Colour::Black);
pub const SUCCESS_COLOUR: ColourDouble = ColourDouble::new(Colour::BrightGreen, Colour::Black);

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
            format!("{line_nr:03}\tfound  {0}\t {name}", Self::reflect()).colour(NOTIF_COLOUR)
        )
    }
}

impl<T: Reflection> LoaderLogPrint for T {}

impl GameDataParsing for ReqClassMax {
    #[inline(always)]
    fn parse<'a>(loader: &mut GameLoader, line: &[&str], line_nr: usize) {
        if line.len() != 2 {
            "wrong amount of parameters for class's req.class_max".print_error(line_nr);
            return;
        }
        let req_name = line.get(1).unwrap();
        let (class_id, registered) = loader.classes.register_name(req_name);
        if registered {
            Class::print_registered_name(line_nr, req_name)
        }
        loader
            .classes
            .tmp
            .requirements
            .push(ClassRequirements::MaxClass(class_id))
    }
}

impl GameDataParsing for ClassSkill {
    #[inline(always)]
    fn parse<'a>(loader: &mut GameLoader, line: &[&str], line_nr: usize) {
        if line.len() != 3 {
            eprintln!("{line_nr} wrong amount of parameters for class's skill");
            return;
        }
        let skill_name = line.get(2).unwrap();
        if let Ok(tier) = line.get(1).unwrap().parse::<usize>() {
            let (skill_id, registered) = loader.skills.register_name(skill_name);
            if registered {
                Skill::print_registered_name(line_nr, skill_name)
            }
            loader.classes.tmp.skills.push((tier, skill_id))
        } else {
            eprintln!("{line_nr} tier of a skill is not a number (base 10)");
        }
    }
}

impl GameDataParsing for Name {
    #[inline(always)]
    fn parse<'a>(loader: &mut GameLoader, line: &[&str], line_nr: usize) {
        if line.len() < 3 {
            eprintln!("{line_nr} wrong amount of parameters for name");
            return;
        }
        if loader.language != line.get(1).unwrap() {
            return;
        }
        let data = line
            .iter()
            .skip(2)
            .copied()
            .collect::<Vec<&str>>()
            .join(" ");
        match loader.mode {
            LoadingMode::Class => loader.classes.tmp.name = data.to_string(),
            LoadingMode::Skill => loader.skills.tmp.name = data.to_string(),
            LoadingMode::Race => loader.races.tmp.name = data.to_string(),
            LoadingMode::None => eprintln!("{line_nr} orphan name"),
            _ => eprintln!("{line_nr} for now {} don't take names", loader.mode),
        }
    }
}

impl GameDataParsing for ReqLevel {
    #[inline(always)]
    fn parse<'a>(loader: &mut GameLoader, line: &[&str], line_nr: usize) {
        if line.len() != 2 {
            "wrong amount of parameters for class's req.level".print_error(line_nr);
            return;
        }
        match line.get(1).unwrap().parse() {
            Ok(level) => loader
                .classes
                .tmp
                .requirements
                .push(ClassRequirements::Level(level)),
            Err(_) => {
                "failed to parse level value as a number".print_error(line_nr);
                loader.failure = true;
            }
        }
    }
}

impl GameDataParsing for ReqClass {
    #[inline(always)]
    fn parse<'a>(loader: &mut GameLoader, line: &[&str], line_nr: usize) {
        if line.len() != 2 {
            "wrong amount of parameters for class's req.class".print_error(line_nr);
            return;
        }
        let req_name = line.get(1).unwrap();
        let (class_id, registered) = loader.classes.register_name(req_name);
        if registered {
            Class::print_registered_name(line_nr, req_name)
        }
        loader
            .classes
            .tmp
            .requirements
            .push(ClassRequirements::Class(class_id))
    }
}

impl GameDataParsing for ReqRace {
    #[inline(always)]
    fn parse<'a>(loader: &mut GameLoader, line: &[&str], line_nr: usize) {
        if line.len() != 2 {
            "wrong amount of parameters for class's req.race".print_error(line_nr);
            return;
        }
        let req_name = line.get(1).unwrap();
        let (race_id, registered) = loader.races.register_name(req_name);
        if registered {
            Race::print_registered_name(line_nr, req_name);
        }
        loader
            .classes
            .tmp
            .requirements
            .push(ClassRequirements::Race(race_id))
    }
}

impl GameDataParsing for Class {
    #[inline(always)]
    fn parse<'a>(loader: &mut GameLoader, line: &[&str], line_nr: usize) {
        let param = if let Some(param) = line.first() {
            param
        } else {
            return;
        };
        match *param {
            "name" => Name::parse(loader, line, line_nr),
            "skill" => ClassSkill::parse(loader, line, line_nr),
            "req.class_max" => ReqClassMax::parse(loader, line, line_nr),
            "req.class" => ReqClass::parse(loader, line, line_nr),
            "req.race" => ReqRace::parse(loader, line, line_nr),
            "req.level" => ReqLevel::parse(loader, line, line_nr),
            _ => "unknown parameter".print_error(line_nr),
        }
    }
}

impl GameDataParsing for Race {
    #[inline(always)]
    fn parse<'a>(loader: &mut GameLoader, line: &[&str], line_nr: usize) {
        let param = if let Some(param) = line.first() {
            param
        } else {
            return;
        };
        match *param {
            "name" => Name::parse(loader, line, line_nr),
            _ => "unknown parameter".print_error(line_nr),
        }
    }
}

impl GameDataParsing for Skill {
    #[inline(always)]
    fn parse<'a>(loader: &mut GameLoader, line: &[&str], line_nr: usize) {
        let param = if let Some(param) = line.first() {
            param
        } else {
            return;
        };
        match *param {
            "name" => Name::parse(loader, line, line_nr),
            _ => "unknown parameter".print_error(line_nr),
        }
    }
}
