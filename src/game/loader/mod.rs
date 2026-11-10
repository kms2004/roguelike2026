#[allow(unused_imports)]
use crate::prelude::*;

mod displaying;
mod entries;
mod game_loader;
mod parsers;
#[cfg(test)]
mod tests;

pub type SkillIndex = usize;
pub type ClassIndex = usize;
pub type RaceIndex = usize;

#[derive(Debug, PartialEq)]
pub enum LoadingMode {
    Class,
    Skill,
    Race,
    None,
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
                LoadingMode::None => "None",
            }
        )
    }
}

#[derive(Debug)]
pub enum GameLanguage {
    Polish,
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
