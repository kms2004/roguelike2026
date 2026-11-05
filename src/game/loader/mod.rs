use std::collections::HashMap;
mod tests;
use crate::prelude::*;

#[derive(PartialEq, Clone, Debug)]
struct Register<T: Clone> {
    pub index: usize,
    pub object: Option<T>,
}

impl<T: Clone> Register<T> {
    pub fn new(index: usize) -> Self {
        Register {
            index,
            object: None,
        }
    }
    pub fn with_object(mut self, object: T) -> Self {
        self.object = Some(object);
        self
    }
}

pub type SkillIndex = usize;
pub type ClassIndex = usize;
pub type RaceIndex = usize;

#[derive(Debug)]
/// this struct turns text definition into a game-stable file
pub struct GameLoader {
    language: GameLanguage,
    classes: ObjectRegister<Class>,
    skills: ObjectRegister<Skill>,
    races: ObjectRegister<Race>,
    tmp_name: String,
    mode: LoadingMode,
}

#[derive(Debug, PartialEq)]
pub enum LoadingMode {
    Class,
    Skill,
    Race,
    None,
}

#[derive(Debug)]
pub enum GameLanguage {
    Polish,
    English,
}

impl PartialEq<&str> for GameLanguage {
    fn eq(&self, other: &&str) -> bool {
        *match self {
            GameLanguage::Polish => "pl",
            GameLanguage::English => "eng",
        } == **other
    }
}

#[derive(Debug)]
pub enum ObjectRegisterError {
    DuplicateRegistration,
}

#[derive(Debug)]
pub struct ObjectRegister<V: Clone + Default> {
    map: HashMap<String, Register<V>>,
    tmp: V,
}

impl<V: Clone + Default> ObjectRegister<V>
where
    // K: Hash + Eq + From<usize>,
    V: PartialEq + Reflection,
{
    pub fn new() -> Self {
        ObjectRegister {
            map: HashMap::new(),
            tmp: V::default(),
        }
    }
    pub fn release_tmp(&mut self) -> V {
        let a = self.tmp.clone();
        self.tmp = V::default();
        a
    }
    /// registers the inner object with given name
    pub fn register(&mut self, name: &str, line_nr: usize) {
        match self.map.get_mut(name) {
            Some(value) => {
                if value.object.is_some() {
                    self.tmp = V::default();
                    eprintln!(
                        "{line_nr}. {:?}",
                        ObjectRegisterError::DuplicateRegistration
                    )
                } else {
                    value.object = Some(self.tmp.clone());
                }
            }
            None => {
                // be it that entry is removed from the hashmap, indexing will brake
                // removal of entries is not considered to be reasonable during the process
                // additional guardlines can be added here but are not required least loading changes substantially
                self.map.insert(
                    name.to_string(),
                    Register::new(self.map.len()).with_object(self.tmp.clone()),
                );
            }
        }
        println!("{line_nr} registered {} {}", V::reflect(), name);
        self.tmp = V::default();
    }

    /// (id, whether registration occured)
    pub fn register_name(&mut self, name: &str) -> (usize, bool) {
        match self.map.get(name) {
            // doesn't matter if name is already registered
            Some(v) => (v.index, false),
            None => {
                let object_id = self.map.len();
                // same issue as in .register
                self.map.insert(name.to_string(), Register::new(object_id));
                (object_id, true)
                // }
            }
        }
    }
}

pub trait Reflection {
    fn reflect() -> &'static str;
}

impl GameLoader {
    pub fn new() -> Self {
        GameLoader {
            language: GameLanguage::English,
            classes: ObjectRegister::new(),
            skills: ObjectRegister::new(),
            races: ObjectRegister::new(),
            tmp_name: String::new(),
            mode: LoadingMode::None,
        }
    }
    /// errors are printed with eprintln macro
    /// info is printed with println macro
    /// return of false means error
    pub fn load(&mut self, text: &str) -> bool {
        for (line_nr, mut line) in text.lines().enumerate() {
            line = line.trim();
            if line.trim() == "" {
                continue;
            }
            if line.starts_with(".") {
                match self.mode {
                    LoadingMode::Class => self.classes.register(&self.tmp_name, line_nr),
                    LoadingMode::Skill => self.skills.register(&self.tmp_name, line_nr),
                    LoadingMode::Race => self.races.register(&self.tmp_name, line_nr),
                    LoadingMode::None => (),
                }
                if line.starts_with(".lang") {
                    self.language = match line.strip_prefix(".lang").unwrap() {
                        "pl" => GameLanguage::Polish,
                        _ => GameLanguage::English,
                    }
                }
                if line.starts_with(".class") {
                    self.tmp_name = line.strip_prefix(".class").unwrap().trim().to_string();
                    self.mode = LoadingMode::Class;
                }
                if line.starts_with(".skill") {
                    self.tmp_name = line.strip_prefix(".skill").unwrap().trim().to_string();
                    self.mode = LoadingMode::Skill;
                }
                if line.starts_with(".race") {
                    self.tmp_name = line.strip_prefix(".race").unwrap().trim().to_string();
                    self.mode = LoadingMode::Race;
                }
                // println!("{line_nr} mode {:?}", mode);
            } else {
                let line: Vec<&str> = line.split_whitespace().collect();
                if let Some(param) = line.get(0) {
                    match *param {
                        "name" => {
                            if line.len() < 3 {
                                eprintln!("{line_nr} wrong amount of parameters for name");
                                continue;
                            }
                            if self.language != line.get(1).unwrap() {
                                continue;
                            }
                            let data = line
                                .iter()
                                .skip(2)
                                .map(|x| *x)
                                .collect::<Vec<&str>>()
                                .join(" ");
                            match self.mode {
                                LoadingMode::Class => self.classes.tmp.name = data.to_string(),
                                LoadingMode::Skill => self.skills.tmp.name = data.to_string(),
                                LoadingMode::Race => self.races.tmp.name = data.to_string(),
                                LoadingMode::None => eprintln!("{line_nr} orphan name"),
                            }
                        }
                        "skill" => {
                            if line.len() != 3 {
                                eprintln!("{line_nr} wrong amount of parameters for class's skill");
                                continue;
                            }
                            if self.mode != LoadingMode::Class {
                                eprintln!("{line_nr} tried to load a skill for non-class object");
                                continue;
                            }
                            let skill_name = line.get(2).unwrap();
                            if let Ok(tier) = usize::from_str_radix(line.get(1).unwrap(), 10) {
                                let (skill_id, registered) = self.skills.register_name(skill_name);
                                if registered {
                                    println!("{line_nr} registered Skill {} by name", skill_name)
                                }
                                self.classes.tmp.skills.push((tier, skill_id))
                            } else {
                                eprintln!("{line_nr} tier of a skill is not a number (base 10)");
                            }
                        }
                        "req.class_max" => {
                            if line.len() != 2 {
                                eprintln!(
                                    "{line_nr} wrong amount of parameters for class's req.class_max"
                                );
                                continue;
                            }
                            let req_name = line.get(1).unwrap();
                            let (class_id, registered) = self.classes.register_name(req_name);
                            if registered {
                                println!("{line_nr} registered Class {} by name", req_name)
                            }
                            self.classes
                                .tmp
                                .requirements
                                .push(super::classes::ClassRequirements::MaxClass(class_id))
                        }
                        _ => eprintln!("{line_nr} unknown parameter"),
                    }
                }
            }
        }
        true
    }
}
