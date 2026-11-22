#[allow(unused_imports)]
use crate::prelude::*;

mod data_index;
mod data_interface;
mod entries;
mod game_data;
mod inventory_preset;
// mod game_loader;
mod parsers;
#[cfg(test)]
mod tests;

pub use data_index::*;
pub use game_data::*;
// pub use game_loader::*;
pub use data_interface::*;
pub use inventory_preset::*;
pub use parsers::*;

pub type SkillKey = usize;
pub type ClassKey = usize;
pub type RaceKey = usize;
pub type ObjectKey = usize;
pub type EnvKey = usize;
pub type ItemKey = usize;

#[derive(Debug, PartialEq)]
pub enum LoadingMode {
    Class,
    Skill,
    Race,
    Object,
    Entity,
    Item,
    Inventory,
    InventoryRand,
    None,
}

impl LoadingMode {
    pub fn set_mode(line: &str, tmp_name: &mut String) -> LoadingMode {
        if line.starts_with(".class") {
            *tmp_name = line.strip_prefix(".class").unwrap().trim().to_string();
            return LoadingMode::Class;
        }
        if line.starts_with(".skill") {
            *tmp_name = line.strip_prefix(".skill").unwrap().trim().to_string();
            return LoadingMode::Skill;
        }
        if line.starts_with(".race") {
            *tmp_name = line.strip_prefix(".race").unwrap().trim().to_string();
            return LoadingMode::Race;
        }
        if line.starts_with(".object") {
            *tmp_name = line.strip_prefix(".object").unwrap().trim().to_string();
            return LoadingMode::Object;
        }
        if line.starts_with(".entity") {
            *tmp_name = line.strip_prefix(".entity").unwrap().trim().to_string();
            return LoadingMode::Entity;
        }
        if line.starts_with(".item") {
            *tmp_name = line.strip_prefix(".item").unwrap().trim().to_string();
            return LoadingMode::Item;
        }
        // space so it doesn't mismatch with .inventory-rand
        if line.starts_with(".inventory ") {
            *tmp_name = line.strip_prefix(".inventory").unwrap().trim().to_string();
            return LoadingMode::Inventory;
        }
        if line.starts_with(".inventory-rand") {
            *tmp_name = line
                .strip_prefix(".inventory-rand")
                .unwrap()
                .trim()
                .to_string();
            return LoadingMode::InventoryRand;
        }
        return LoadingMode::None;
    }
}

impl std::fmt::Display for LoadingMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                LoadingMode::Class => "Class",
                LoadingMode::Skill => "Skill",
                LoadingMode::Race => "Race",
                LoadingMode::Object => "Object",
                LoadingMode::Entity => "Entity",
                LoadingMode::Item => "Item",
                LoadingMode::Inventory => "Inventory",
                LoadingMode::InventoryRand => "Inventory(rand)",
                LoadingMode::None => "None",
            }
        )
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub enum GameLanguage {
    Polish,
    #[default]
    English,
}

impl std::fmt::Display for GameLanguage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                GameLanguage::Polish => "pl",
                GameLanguage::English => "eng",
            }
        )
    }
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
