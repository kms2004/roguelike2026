use std::path::Path;

use crate::{
    game::loader::{
        entries::*,
        parsers::{EnvDoor, EnvWall, GameDataParsing as _},
    },
    prelude::*,
};

/// this struct turns text definition into a game-stable file
pub struct GameLoader {
    pub(crate) language: GameLanguage,
    pub(crate) classes: ObjectRegister<Class>,
    pub(crate) skills: ObjectRegister<Skill>,
    pub(crate) races: ObjectRegister<Race>,
    pub(crate) envwalls: ObjectRegister<EnvWall>,
    pub(crate) envdoors: ObjectRegister<EnvDoor>,
    pub(crate) tmp_name: String,
    pub(crate) mode: LoadingMode,
    pub(crate) failure: bool,
}

impl std::fmt::Debug for GameLoader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "lang:{} classes:{:?} skills:{:?} races:{:?} walls:{:?} doors:{:?} tmp_name:{} mode:{} failure:{}",
            self.language,
            self.classes.len_kinds(),
            self.skills.len_kinds(),
            self.races.len_kinds(),
            self.envwalls.len_kinds(),
            self.envdoors.len_kinds(),
            self.tmp_name,
            self.mode,
            self.failure
        )
    }
}

impl GameLoader {
    pub fn new() -> Self {
        GameLoader {
            language: GameLanguage::English,
            classes: ObjectRegister::new(),
            skills: ObjectRegister::new(),
            races: ObjectRegister::new(),
            envwalls: ObjectRegister::new(),
            envdoors: ObjectRegister::new(),
            tmp_name: String::new(),
            mode: LoadingMode::None,
            failure: false,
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
        if line.starts_with(".object") {
            self.tmp_name = line.strip_prefix(".object").unwrap().trim().to_string();
            self.mode = LoadingMode::Object;
        }

        if line.starts_with(".object/door") {
            self.tmp_name = line
                .strip_prefix(".object/door")
                .unwrap()
                .trim()
                .to_string();
            self.mode = LoadingMode::Object;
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
            if line.starts_with("//") {
                continue;
            }
            if line.starts_with(".") {
                self.register(line_nr);
                if line.starts_with(".lang") {
                    self.language = match line.strip_prefix(".lang").unwrap() {
                        "pl" => GameLanguage::Polish,
                        _ => GameLanguage::English,
                    }
                }
                self.set_mode(line);
                continue;
                // println!("{line_nr} mode {:?}", mode);
            }
            let line: Vec<&str> = line.split_whitespace().collect();
            match self.mode {
                LoadingMode::Class => Class::parse(self, &line, line_nr),
                LoadingMode::Skill => Skill::parse(self, &line, line_nr),
                LoadingMode::Race => Race::parse(self, &line, line_nr),
                LoadingMode::Object => EnvWall::parse(self, &line, line_nr),
                LoadingMode::Object_Door => EnvDoor::parse(self, &line, line_nr),
                LoadingMode::None => (),
            }
        }
        self.register(text.lines().count());
        true
    }
    pub fn register(&mut self, line_nr: usize) {
        match self.mode {
            LoadingMode::Class => self.classes.register(&self.tmp_name, line_nr),
            LoadingMode::Skill => self.skills.register(&self.tmp_name, line_nr),
            LoadingMode::Race => self.races.register(&self.tmp_name, line_nr),
            LoadingMode::Object => self.envwalls.register(&self.tmp_name, line_nr),
            LoadingMode::Object_Door => self.envdoors.register(&self.tmp_name, line_nr),
            LoadingMode::None => (),
        }
        self.mode = LoadingMode::None;
    }
    pub fn load_files(&mut self, path: &Path) -> Result<(), std::io::Error> {
        // load modules from given file
        let modules = std::fs::read_to_string(path)?;
        for module in modules.lines() {
            println!("loading {}", module);
            self.load(&std::fs::read_to_string(
                path.with_file_name(format!("{}.txt", module)),
            )?);
        }
        Ok(())
    }
}
