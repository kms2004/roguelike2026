mod tests;
use crate::prelude::*;
mod entries;
mod parsers;

use entries::*;
use parsers::*;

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
    #[inline(always)]
    pub fn set_mode(&mut self, line: &str) {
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
                self.set_mode(line);
                // println!("{line_nr} mode {:?}", mode);
            } else {
                let line: Vec<&str> = line.split_whitespace().collect();
                if let Some(param) = line.first() {
                    match *param {
                        "name" => Name::parse(self, &line, line_nr),
                        "skill" => Skill::parse(self, &line, line_nr),
                        "req.class_max" => ReqClassMax::parse(self, &line, line_nr),

                        _ => eprintln!("{line_nr} unknown parameter"),
                    }
                }
            }
        }
        true
    }
}
