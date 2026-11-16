use std::path::{self, Path};

use crate::prelude::*;

#[derive(Default, Debug)]
pub struct GameData {
    pub language: GameLanguage,
    pub classes: DataIndex<ClassKey, Class>,
    pub skills: DataIndex<SkillKey, Skill>,
    pub races: DataIndex<RaceKey, Race>,
    pub environment: DataIndex<EnvKey, EnvironmentPreset>,
}

#[derive(Debug)]
pub enum LoadingError {
    IO(std::io::Error),
    /// one or more mentions were not loaded in the end
    BrokenPromises,
}

impl From<std::io::Error> for LoadingError {
    fn from(value: std::io::Error) -> Self {
        LoadingError::IO(value)
    }
}

impl GameData {
    /// load given file and either include all new data or none
    /// refusal results from any amount of mentioned objects not being loaded in the end
    pub fn load_file(&mut self, file: &str) -> Result<(), LoadingError> {
        let path = Path::new(file);
        // load modules from given file
        let modules = std::fs::read_to_string(path)?;
        for module in modules.lines() {
            println!("loading {}", module);
            self.load(&std::fs::read_to_string(
                path.with_file_name(format!("{}.txt", module)),
            )?);
        }
        self.consume()
    }

    pub fn consume(&mut self) -> Result<(), LoadingError> {
        self.validate_loading()?;
        self.classes.unify()?;
        self.skills.unify()?;
        self.races.unify()?;
        self.environment.unify()
    }
    pub fn load(&mut self, text: &str) -> bool {
        let mut mode = (false, LoadingMode::None);
        let mut tmp_name = String::new();
        for (line_nr, mut line) in text.lines().enumerate() {
            line = line.trim();
            if line.trim() == "" {
                continue;
            }
            if line.starts_with("//") {
                continue;
            }
            if line.starts_with(".") {
                self.register(line_nr, mode.1, &tmp_name);
                if line.starts_with(".lang") {
                    self.language = match line.strip_prefix(".lang").unwrap() {
                        "pl" => GameLanguage::Polish,
                        _ => GameLanguage::English,
                    }
                }
                mode.1 = LoadingMode::set_mode(line, &mut tmp_name);
                continue;
                // println!("{line_nr} mode {:?}", mode);
            }
            let line: Vec<&str> = line.split_whitespace().collect();
            match mode.1 {
                LoadingMode::Class => Class::parse(self, &mut mode, &line, line_nr),
                LoadingMode::Skill => Skill::parse(self, &mut mode, &line, line_nr),
                LoadingMode::Race => Race::parse(self, &mut mode, &line, line_nr),
                LoadingMode::Object => EnvironmentPreset::parse(self, &mut mode, &line, line_nr),
                LoadingMode::None => (),
            }
        }
        self.register(text.lines().count(), mode.1, &tmp_name);
        !mode.0
    }
    pub fn validate_loading(&mut self) -> Result<(), LoadingError> {
        self.classes.validate()?;
        self.skills.validate()?;
        self.races.validate()?;
        self.environment.validate()
    }
    pub fn register(&mut self, line_nr: usize, mode: LoadingMode, tmp_name: &str) {
        match mode {
            LoadingMode::Class => self.classes.register(tmp_name, line_nr),
            LoadingMode::Skill => self.skills.register(tmp_name, line_nr),
            LoadingMode::Race => self.races.register(tmp_name, line_nr),
            LoadingMode::Object => self.environment.register(tmp_name, line_nr),
            LoadingMode::None => (),
        }
        // self.mode = LoadingMode::None;
    }
}

pub type LoadingState = (bool, LoadingMode);
