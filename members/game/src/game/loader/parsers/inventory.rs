use std::ops::RemAssign;

use crate::{game::loader::parsers::LoaderLogPrint, prelude::*};

pub struct InvParam;

impl GameDataParsing for InvParam {
    fn parse(
        loader: &mut GameData,
        loading_state: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError> {
        if line.len() != 2 {
            return Err(LoadingError::WrongArgumentCount(
                "Inventory Preset",
                line_nr,
            ));
        }
        let req_name = line.get(1).unwrap();
        let (invp_id, registered) = if *req_name == ":empty" {
            (None, false)
        } else {
            let (a, b) = loader.inventory.register_name(req_name);
            (Some(a), b)
        };
        if registered {
            InventoryPreset::print_registered_name(line_nr, req_name);
        }
        match loading_state.1 {
            LoadingMode::Object => loader.environment.tmp.set_inv(invp_id),
            _ => {
                return Err(LoadingError::UnknownParameter(
                    "This type doesn't take an inventory".to_string(),
                    line_nr,
                ));
            }
        }
        Ok(())
    }
}
