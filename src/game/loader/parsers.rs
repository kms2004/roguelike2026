use crate::prelude::*;

pub struct ReqClassMax;
pub struct Name;

pub trait GameDataParsing {
    fn parse<'a>(loader: &mut GameLoader, line: &[&str], line_nr: usize);
}

impl GameDataParsing for ReqClassMax {
    #[inline(always)]
    fn parse<'a>(loader: &mut GameLoader, line: &[&str], line_nr: usize) {
        if line.len() != 2 {
            eprintln!("{line_nr} wrong amount of parameters for class's req.class_max");
            return;
        }
        let req_name = line.get(1).unwrap();
        let (class_id, registered) = loader.classes.register_name(req_name);
        if registered {
            println!("{line_nr} registered Class {} by name", req_name)
        }
        loader
            .classes
            .tmp
            .requirements
            .push(ClassRequirements::MaxClass(class_id))
    }
}

impl GameDataParsing for Skill {
    #[inline(always)]
    fn parse<'a>(loader: &mut GameLoader, line: &[&str], line_nr: usize) {
        if line.len() != 3 {
            eprintln!("{line_nr} wrong amount of parameters for class's skill");
            return;
        }
        if loader.mode != LoadingMode::Class {
            eprintln!("{line_nr} tried to load a skill for non-class object");
            return;
        }
        let skill_name = line.get(2).unwrap();
        if let Ok(tier) = line.get(1).unwrap().parse::<usize>() {
            let (skill_id, registered) = loader.skills.register_name(skill_name);
            if registered {
                println!("{line_nr} registered Skill {} by name", skill_name)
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
        }
    }
}
