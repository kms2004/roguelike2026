use crate::prelude::*;

impl GameDataParsing for Item {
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
            "category" => ItemCategory::parse(loader, loading_state, line, line_nr),
            _ => Err(LoadingError::UnknownParameter(param.to_string(), line_nr)),
        }
    }
}

impl GameDataParsing for ItemCategory {
    fn parse(
        loader: &mut GameData,
        _loading_state: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError> {
        if line.len() != 2 {
            return Err(LoadingError::WrongArgumentCount("Item's category", line_nr));
        }
        if let Ok(kind) = line.get(1).unwrap().to_lowercase().try_into() {
            loader.items.tmp.set_category(kind);
            Ok(())
        } else {
            return Err(LoadingError::FailedParsing("Item's category", line_nr));
        }
    }
}
