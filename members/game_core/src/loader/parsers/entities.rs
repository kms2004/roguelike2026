pub use crate::prelude::*;

impl GameDataParsing for EntityPreset {
    fn parse(
        loader: &mut GameData,
        loading_state: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError> {
        let param = if let Some(param) = line.first() {
            param
        } else {
            return Ok(());
        };
        match *param {
            "name" => Name::parse(loader, loading_state, line, line_nr),
            "char" => Char::parse(loader, loading_state, line, line_nr),
            "race" => RaceKey::parse(loader, loading_state, line, line_nr),
            "colour" => Colour::parse(loader, loading_state, line, line_nr),
            "inventory" | "inv" => InvParam::parse(loader, loading_state, line, line_nr),
            _ => Err(LoadingError::UnknownParameter(param.to_string(), line_nr)),
        }
    }
}
