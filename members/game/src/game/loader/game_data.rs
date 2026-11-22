use std::{cell::RefCell, path::Path, rc::Rc};

use crate::prelude::*;

#[derive(Debug)]
pub struct GameData {
    pub language: GameLanguage,
    pub classes: DataIndex<ClassKey, Class>,
    pub skills: DataIndex<SkillKey, Skill>,
    pub races: DataIndex<RaceKey, Race>,
    pub items: DataIndex<ItemKey, Item>,
    pub environment: DataIndex<EnvKey, EnvironmentPreset>,
    pub entities: DataIndex<EntPKey, EntityPreset>,
    pub inventory: DataIndex<InvPKey, InventoryPreset>,
}

impl std::default::Default for GameData {
    fn default() -> Self {
        let mut inventory: DataIndex<InvPKey, InventoryPreset> = DataIndex::default();
        // insert the empty inventory
        // can be used with 'base/empty' or ':empty'
        inventory.tmp = InventoryPreset::Empty;
        inventory.register("base/empty", 0);
        Self {
            language: Default::default(),
            classes: Default::default(),
            skills: Default::default(),
            races: Default::default(),
            items: Default::default(),
            environment: Default::default(),
            entities: Default::default(),
            inventory,
        }
    }
}

pub type GameDataRef = Rc<RefCell<GameData>>;

#[derive(Debug)]
pub enum LoadingError {
    IO(std::io::Error),
    /// one or more mentions were not loaded in the end
    BrokenPromises,
    UnknownParameter(String, usize),
    WrongArgumentCount(&'static str, usize),
    FailedParsing(&'static str, usize),
    /// somehow, item was attempted to be added with prior assumption broken
    /// ex. ItemStack being added to inventory.tmp while it's set to InventoryRand
    SequenceBreak(&'static str, usize),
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
            if let Err(err) = self.load(&std::fs::read_to_string(
                path.with_file_name(format!("{}.txt", module)),
            )?) {
                self.classes.reset_loading();
                self.skills.reset_loading();
                self.races.reset_loading();
                self.environment.reset_loading();
                self.entities.reset_loading();
                self.items.reset_loading();
                self.inventory.reset_loading();
                return Err(err);
            };
        }
        self.consume()
    }

    pub fn consume(&mut self) -> Result<(), LoadingError> {
        self.validate_loading()?;
        self.classes.unify()?;
        self.skills.unify()?;
        self.races.unify()?;
        self.environment.unify()?;
        self.entities.unify()?;
        self.items.unify()?;
        self.inventory.unify()
    }
    pub fn load(&mut self, text: &str) -> Result<(), LoadingError> {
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
                self.register(line_nr, &mode.1, &tmp_name);
                if line.starts_with(".lang") {
                    self.language = match line.strip_prefix(".lang").unwrap() {
                        "pl" => GameLanguage::Polish,
                        _ => GameLanguage::English,
                    }
                }
                mode.1 = LoadingMode::set_mode(line, &mut tmp_name);
                // println!("SET MODE={}", mode.1);
                // reset tmp
                self.set_default(&mode.1);
                continue;
                // println!("{line_nr} mode {:?}", mode);
            }
            let line: Vec<&str> = line.split_whitespace().collect();
            match mode.1 {
                LoadingMode::Class => Class::parse(self, &mut mode, &line, line_nr)?,
                LoadingMode::Skill => Skill::parse(self, &mut mode, &line, line_nr)?,
                LoadingMode::Race => Race::parse(self, &mut mode, &line, line_nr)?,
                LoadingMode::Object => EnvironmentPreset::parse(self, &mut mode, &line, line_nr)?,
                LoadingMode::Entity => EntityPreset::parse(self, &mut mode, &line, line_nr)?,
                LoadingMode::Item => Item::parse(self, &mut mode, &line, line_nr)?,
                LoadingMode::Inventory => InventoryStore::parse(self, &mut mode, &line, line_nr)?,
                LoadingMode::InventoryRand => {
                    InventoryGenerator::parse(self, &mut mode, &line, line_nr)?
                }
                LoadingMode::None => (),
            }
        }
        self.register(text.lines().count(), &mode.1, &tmp_name);
        self.set_default(&mode.1);
        Ok(())
    }
    pub fn validate_loading(&mut self) -> Result<(), LoadingError> {
        self.classes.validate()?;
        self.skills.validate()?;
        self.races.validate()?;
        self.environment.validate()?;
        self.items.validate()?;
        self.inventory.validate()
    }
    pub fn register(&mut self, line_nr: usize, mode: &LoadingMode, tmp_name: &str) {
        match mode {
            LoadingMode::Class => self.classes.register(tmp_name, line_nr),
            LoadingMode::Skill => self.skills.register(tmp_name, line_nr),
            LoadingMode::Race => self.races.register(tmp_name, line_nr),
            LoadingMode::Object => self.environment.register(tmp_name, line_nr),
            LoadingMode::Entity => self.entities.register(tmp_name, line_nr),
            LoadingMode::Item => self.items.register(tmp_name, line_nr),
            LoadingMode::Inventory | LoadingMode::InventoryRand => {
                self.inventory.register(tmp_name, line_nr)
            }
            LoadingMode::None => (),
        }
    }
    pub fn set_default(&mut self, loading_mode: &LoadingMode) {
        match loading_mode {
            LoadingMode::Class => self.classes.tmp = Class::default(),
            LoadingMode::Skill => self.skills.tmp = Skill::default(),
            LoadingMode::Race => self.races.tmp = Race::default(),
            LoadingMode::Object => self.environment.tmp = EnvironmentPreset::default(),
            LoadingMode::Entity => self.entities.tmp = EntityPreset::default(),
            LoadingMode::Item => self.items.tmp = Item::default(),
            LoadingMode::Inventory => {
                self.inventory.tmp = InventoryPreset::Static(InventoryStore::new())
            }
            LoadingMode::InventoryRand => {
                self.inventory.tmp = InventoryPreset::Random(InventoryGenerator::default())
            }
            LoadingMode::None => (),
        }
    }
}

pub type LoadingState = (bool, LoadingMode);
