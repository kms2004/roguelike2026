mod entities;
mod env;
mod game;
mod item;

pub use entities::*;
pub use env::*;
pub use game::*;
pub use item::*;

use crate::prelude::*;

pub trait LoaderLogError: std::fmt::Display {
    #[inline(always)]
    fn print_error(&self, line_nr: usize) {
        eprintln!("{}", format!("{line_nr:03}\t{self}").colour(ERROR_COLOUR))
    }
}
impl LoaderLogError for &str {}

trait LoaderLogPrint: Reflection {
    #[inline(always)]
    fn print_registered_name(line_nr: usize, name: &str) {
        println!(
            "{}",
            format!("{line_nr:03}\tfound  {0}\t {name}", Self::reflect()).colour(NOTIF_COLOUR)
        )
    }
}

impl<T: Reflection> LoaderLogPrint for T {}

pub trait GameDataParsing {
    fn parse(
        loader: &mut GameData,
        loading_state: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError>;
}
