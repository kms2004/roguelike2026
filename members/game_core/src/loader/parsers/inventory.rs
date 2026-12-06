use crate::{loader::parsers::LoaderLogPrint, prelude::*};

pub struct InvParam;

impl GameDataParsing for InventoryGenerator {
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
            "+" => LootEntry::parse(loader, loading_state, line, line_nr),
            _ => Err(LoadingError::UnknownParameter(param.to_string(), line_nr)),
        }
    }
}

impl GameDataParsing for InventoryStore {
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
            "+" => ItemStack::parse(loader, loading_state, line, line_nr),
            _ => Err(LoadingError::UnknownParameter(param.to_string(), line_nr)),
        }
    }
}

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
            (Some(0), false)
        } else {
            let (a, b) = loader.inventory.register_name(req_name);
            (Some(a), b)
        };
        if registered {
            InventoryPreset::print_registered_name(line_nr, req_name);
        }
        match loading_state.1 {
            LoadingMode::Object => loader.environment.tmp.set_inv(invp_id),
            LoadingMode::Entity => loader.entities.tmp.inv = invp_id,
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

impl GameDataParsing for LootEntry {
    fn parse(
        loader: &mut GameData,
        loading_state: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError> {
        if loading_state.1 != LoadingMode::InventoryRand {
            return Err(LoadingError::SequenceBreak(
                "ItemStack with InventoryRand",
                line_nr,
            ));
        }
        if line.len() < 4 {
            return Err(LoadingError::WrongArgumentCount("Inventory(rand)", line_nr));
        }
        // load chance
        let chance = if let Ok(value) = line.get(1).unwrap().parse::<f32>() {
            value
        } else {
            return Err(LoadingError::FailedParsing(
                "chance of item is not a floating point number (base 10)",
                line_nr,
            ));
        };
        // load item
        let item_name = line.get(2).unwrap();
        let (item_key, registered) = loader.items.register_name(item_name);
        if registered {
            Item::print_registered_name(line_nr, item_name)
        }
        // load amount
        let amount = if let Ok(value) = line.get(3).unwrap().parse::<usize>() {
            value
        } else {
            return Err(LoadingError::FailedParsing(
                "amount of an item(rand) is not a number (base 10)",
                line_nr,
            ));
        };
        if let InventoryPreset::Random(inventory_generator) = &mut loader.inventory.tmp {
            inventory_generator.push_entry(chance, item_key, amount);
        } else {
            panic!("assurance from the start of the function failed")
        }
        Ok(())
    }
}

impl GameDataParsing for ItemStack {
    fn parse(
        loader: &mut GameData,
        loading_state: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError> {
        if loading_state.1 != LoadingMode::Inventory {
            return Err(LoadingError::SequenceBreak(
                "ItemStack with InventoryRand",
                line_nr,
            ));
        }
        if line.len() < 3 {
            return Err(LoadingError::WrongArgumentCount("Inventory", line_nr));
        }
        // load item
        let item_name = line.get(1).unwrap();
        let (item_key, registered) = loader.items.register_name(item_name);
        if registered {
            Item::print_registered_name(line_nr, item_name)
        }
        // load amount
        let amount = if let Ok(value) = line.get(2).unwrap().parse::<usize>() {
            value
        } else {
            return Err(LoadingError::FailedParsing(
                "amount of an item is not a number (base 10)",
                line_nr,
            ));
        };
        if let InventoryPreset::Static(inventory_store) = &mut loader.inventory.tmp {
            inventory_store.push_amount(&item_key, amount);
        } else {
            panic!("assurance from above the function failed")
        }
        Ok(())
    }
}
