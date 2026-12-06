use crate::{loader::parsers::LoaderLogPrint as _, prelude::*};

pub struct ClassSkill;
pub struct ReqClassMax;
pub struct ReqLevel;
pub struct ReqClass;
pub struct ReqRace;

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
        loading_state: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError> {
        let param = if let Some(param) = line.first() {
            param
        } else {
            return Ok(());
        };
        match *param {
            "name" => Name::parse(loader, loading_state, line, line_nr),
            "health" => Health::parse(loader, loading_state, line, line_nr),
            "mana" => Mana::parse(loader, loading_state, line, line_nr),
            "strength" | "str" => Strength::parse(loader, loading_state, line, line_nr),
            "inteligence" | "int" => Inteligence::parse(loader, loading_state, line, line_nr),
            "dexterity" | "dex" => Dexterity::parse(loader, loading_state, line, line_nr),
            "constitution" | "con" => Constitution::parse(loader, loading_state, line, line_nr),
            "inventory" | "inv" => InvParam::parse(loader, loading_state, line, line_nr),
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

impl GameDataParsing for RaceKey {
    fn parse(
        loader: &mut GameData,
        loading_state: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError> {
        if line.len() != 2 {
            return Err(LoadingError::WrongArgumentCount("Race Key", line_nr));
        }
        let req_name = line.get(1).unwrap();
        let (race_key, registered) = loader.races.register_name(req_name);
        if registered {
            InventoryPreset::print_registered_name(line_nr, req_name);
        };
        match loading_state.1 {
            LoadingMode::Entity => loader.entities.tmp.race = race_key,
            _ => {
                return Err(LoadingError::UnknownParameter(
                    "This type doesn't take a race".to_string(),
                    line_nr,
                ));
            }
        }
        Ok(())
    }
}
