use std::{collections::HashMap, hash::Hash};
mod tests;
use crate::prelude::*;

#[derive(PartialEq, Clone)]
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

/// this struct turns text definition into a game-stable file
pub struct GameLoader {
    language: GameLanguage,
    classes: ObjectRegister<Class>,
    skills: ObjectRegister<Skill>,
    races: ObjectRegister<Race>,
}

pub enum LoadingMode {
    Class,
    Skill,
    Race,
    None,
}

pub enum GameLanguage {
    Polish,
    English,
}

#[derive(Debug)]
pub enum ObjectRegisterError {
    DuplicateRegistration,
}

pub struct ObjectRegister<V: Clone>(HashMap<String, Register<V>>);

impl<V: Clone> ObjectRegister<V>
where
    // K: Hash + Eq + From<usize>,
    V: PartialEq,
{
    pub fn new() -> Self {
        ObjectRegister(HashMap::new())
    }
    pub fn register(&mut self, name: &str, object: V) -> Result<(), ObjectRegisterError> {
        match self.0.get_mut(name) {
            Some(value) => {
                if value.object.is_some() {
                    return Err(ObjectRegisterError::DuplicateRegistration);
                } else {
                    value.object = Some(object);
                    Ok(())
                }
            }
            None => {
                // be it that entry is removed from the hashmap, indexing will brake
                // removal of entries is not considered to be reasonable during the process
                // additional guardlines can be added here but are not required least loading changes substantially
                self.0.insert(
                    name.to_string(),
                    Register::new(self.0.len()).with_object(object),
                );
                Ok(())
            }
        }
    }
    pub fn register_name(&mut self, name: &str) {
        match self.0.get(name) {
            // doesn't matter if name is already registered
            Some(_) => (),
            None => {
                // same issue as in .register
                self.0.insert(name.to_string(), Register::new(self.0.len()));
            }
        }
    }
}

impl GameLoader {
    pub fn new() -> Self {
        GameLoader {
            language: GameLanguage::English,
            classes: ObjectRegister::new(),
            skills: ObjectRegister::new(),
            races: ObjectRegister::new(),
        }
    }
    /// errors are printed with eprintln
    /// return of false means error
    pub fn load(&mut self, text: &str) -> bool {
        let mut tmp_class: Class = Class::default();
        let mut tmp_skill: Skill = Skill::default();
        let mut tmp_race: Race = Race::default();
        let mut name: String = String::new();
        let mut mode = LoadingMode::None;
        for line in text.lines() {
            if line.starts_with(".") {
                match mode {
                    LoadingMode::Class => {
                        if let Err(err) = self.classes.register(&name, tmp_class) {
                            eprintln!("{:?}", err);
                        };
                        tmp_class = Class::default();
                    }
                    LoadingMode::Skill => {
                        if let Err(err) = self.skills.register(&name, tmp_skill) {
                            eprintln!("{:?}", err);
                        };
                        tmp_skill = Skill::default();
                    }
                    LoadingMode::Race => {
                        if let Err(err) = self.races.register(&name, tmp_race) {
                            eprintln!("{:?}", err);
                        };
                        tmp_race = Race::default();
                    }
                    LoadingMode::None => (),
                }
            }
            if line.starts_with(".lang") {
                self.language = match line.strip_prefix(".lang").unwrap() {
                    "pl" => GameLanguage::Polish,
                    _ => GameLanguage::English,
                }
            }
            if line.starts_with(".class") {
                name = line.strip_prefix(".class").unwrap().to_string();
                mode = LoadingMode::Class;
            }
            if line.starts_with(".skill") {
                name = line.strip_prefix(".skill").unwrap().to_string();
                mode = LoadingMode::Skill;
            }
            if line.starts_with(".race") {
                name = line.strip_prefix(".race").unwrap().to_string();
                mode = LoadingMode::Race;
            }
        }
        true
    }
}

trait IntoNull {
    fn into_null(&self) -> () {
        ()
    }
}

impl IntoNull for Result<(), ObjectRegisterError> {}
