use crate::prelude::*;

pub struct ItemTag;
pub struct ItemCategoryName;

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
            "tags" => ItemTag::parse(loader, loading_state, line, line_nr),
            "weapon_type" => WeaponType::parse(loader, loading_state, line, line_nr),
            "dice" => DiceSet::parse(loader, loading_state, line, line_nr),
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
        if line.len() < 2 {
            return Err(LoadingError::WrongArgumentCount("Item's category", line_nr));
        }
        // subcategory name
        if line.len() > 2 {
            let data = line
                .iter()
                .skip(2)
                .copied()
                .collect::<Vec<&str>>()
                .join(" ");
            loader.items.tmp.category_name = Some(data);
        }
        if let Ok(kind) = line.get(1).unwrap().to_lowercase().try_into() {
            loader.items.tmp.set_category(kind);
            Ok(())
        } else {
            return Err(LoadingError::FailedParsing("Item's category", line_nr));
        }
    }
}

impl GameDataParsing for ItemTag {
    fn parse(
        loader: &mut GameData,
        _loading_state: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError> {
        if line.len() != 2 {
            return Err(LoadingError::WrongArgumentCount("Item's tags", line_nr));
        }
        // keep stuff as first_tag:second_tag:third_tag
        // if empty => (first_tag)
        // else => first_tag(:second_tag)
        let tag = line.get(1).unwrap();
        if loader.items.tmp.tag.is_empty() {
            loader.items.tmp.tag.push_str(tag);
        } else {
            loader.items.tmp.tag.push_str(":");
            loader.items.tmp.tag.push_str(tag);
        }
        Ok(())
    }
}

impl GameDataParsing for WeaponType {
    fn parse(
        loader: &mut GameData,
        _loading_state: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError> {
        if line.len() != 2 {
            return Err(LoadingError::WrongArgumentCount(
                "Item's weapon_type",
                line_nr,
            ));
        }
        let wtype = match *line.get(1).unwrap() {
            "simple" => WeaponType::Simple,
            "light" => WeaponType::Light,
            "ranged" => WeaponType::Ranged,
            "magic" => WeaponType::Magic,
            _ => {
                return Err(LoadingError::FailedParsing(
                    "weapon_type not recognized",
                    line_nr,
                ));
            }
        };
        if let ItemCategory::Tool(tool) = &mut loader.items.tmp.category {
            tool.weapon_type = wtype;
        } else {
            return Err(LoadingError::SequenceBreak(
                "trying to add a weapon_type to an item of category different than tool",
                line_nr,
            ));
        }
        Ok(())
    }
}

impl GameDataParsing for DiceSet {
    fn parse(
        loader: &mut GameData,
        loading_state: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError> {
        if line.len() != 2 {
            return Err(LoadingError::WrongArgumentCount("DiceSet", line_nr));
        }
        let dice = if let Ok(dice) = DiceSet::try_from(*line.get(1).unwrap()) {
            dice
        } else {
            return Err(LoadingError::FailedParsing(
                "failed to parse DiceSet",
                line_nr,
            ));
        };
        match loading_state.1 {
            // LoadingMode::Class => todo!(),
            // LoadingMode::Skill => todo!(),
            // LoadingMode::Race => todo!(),
            // LoadingMode::Object => todo!(),
            // LoadingMode::Entity => todo!(),
            LoadingMode::Item => match &mut loader.items.tmp.category {
                // ItemCategory::Consumable(stat_effects) => todo!(),
                // ItemCategory::Equip(equip_target) => todo!(),
                ItemCategory::Tool(weapon_stats) => {
                    weapon_stats.dice = dice;
                    Ok(())
                }
                _ => Err(LoadingError::UnknownParameter(
                    "DiceSet".to_string(),
                    line_nr,
                )),
            },
            _ => Err(LoadingError::UnknownParameter(
                "DiceSet".to_string(),
                line_nr,
            )),
        }
    }
}
