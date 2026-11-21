use crate::{game::loader::parsers::LoaderLogPrint as _, prelude::*};

pub struct ClassSkill;
pub struct ReqClassMax;
pub struct ReqLevel;
pub struct ReqClass;
pub struct ReqRace;
pub struct Name;

impl GameDataParsing for ReqClassMax {
    #[inline(always)]
    fn parse<'a>(
        loader: &mut GameData,
        _mode: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError> {
        if line.len() != 2 {
            return Err(LoadingError::WrongArgumentCount(
                "Class's req.max_class",
                line_nr,
            ));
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
            .push(ClassRequirements::MaxClass(class_id));
        Ok(())
    }
}

impl GameDataParsing for ClassSkill {
    #[inline(always)]
    fn parse<'a>(
        loader: &mut GameData,
        _mode: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError> {
        if line.len() != 3 {
            return Err(LoadingError::WrongArgumentCount("Class's skill", line_nr));
        }
        let skill_name = line.get(2).unwrap();
        if let Ok(tier) = line.get(1).unwrap().parse::<usize>() {
            let (skill_id, registered) = loader.skills.register_name(skill_name);
            if registered {
                Skill::print_registered_name(line_nr, skill_name)
            }
            loader.classes.tmp.skills.push((tier, skill_id));
            Ok(())
        } else {
            return Err(LoadingError::FailedParsing(
                "tier of a skill is not a number (base 10)",
                line_nr,
            ));
        }
    }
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

impl GameDataParsing for ReqLevel {
    #[inline(always)]
    fn parse<'a>(
        loader: &mut GameData,
        _mode: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError> {
        if line.len() != 2 {
            return Err(LoadingError::WrongArgumentCount(
                "Class's req.level",
                line_nr,
            ));
        }
        match line.get(1).unwrap().parse() {
            Ok(level) => loader
                .classes
                .tmp
                .requirements
                .push(ClassRequirements::Level(level)),
            Err(_) => {
                return Err(LoadingError::FailedParsing(
                    "failed to parse level value as a number",
                    line_nr,
                ));
            }
        }
        Ok(())
    }
}

impl GameDataParsing for ReqClass {
    #[inline(always)]
    fn parse<'a>(
        loader: &mut GameData,
        _mode: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError> {
        if line.len() != 2 {
            return Err(LoadingError::WrongArgumentCount(
                "Class's req.class",
                line_nr,
            ));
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
            .push(ClassRequirements::Class(class_id));
        Ok(())
    }
}

impl GameDataParsing for ReqRace {
    #[inline(always)]
    fn parse<'a>(
        loader: &mut GameData,
        _mode: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError> {
        if line.len() != 2 {
            return Err(LoadingError::WrongArgumentCount(
                "Class's req.race",
                line_nr,
            ));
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
            .push(ClassRequirements::Race(race_id));
        Ok(())
    }
}

impl GameDataParsing for Class {
    #[inline(always)]
    fn parse<'a>(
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
            "name" => Name::parse(loader, mode, line, line_nr),
            "skill" => ClassSkill::parse(loader, mode, line, line_nr),
            "req.class_max" => ReqClassMax::parse(loader, mode, line, line_nr),
            "req.class" => ReqClass::parse(loader, mode, line, line_nr),
            "req.race" => ReqRace::parse(loader, mode, line, line_nr),
            "req.level" => ReqLevel::parse(loader, mode, line, line_nr),
            _ => Err(LoadingError::UnknownParameter(param.to_string(), line_nr)),
        }
    }
}

impl GameDataParsing for Race {
    #[inline(always)]
    fn parse<'a>(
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
            "name" => Name::parse(loader, mode, line, line_nr),
            _ => Err(LoadingError::UnknownParameter(param.to_string(), line_nr)),
        }
    }
}

impl GameDataParsing for Skill {
    #[inline(always)]
    fn parse<'a>(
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
            "name" => Name::parse(loader, mode, line, line_nr),
            _ => Err(LoadingError::UnknownParameter(param.to_string(), line_nr)),
        }
    }
}
