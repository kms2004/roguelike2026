use crate::prelude::*;

impl GameDataParsing for Health {
    fn parse(
        loader: &mut GameData,
        loading_state: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError> {
        if line.len() != 2 {
            return Err(LoadingError::WrongArgumentCount("Race's health", line_nr));
        }
        if let Ok(value) = line.get(1).unwrap().parse::<StatValue>() {
            match loading_state.1 {
                LoadingMode::Race => {
                    loader.races.tmp.base_stats.health = Health(value);
                    loader.races.tmp.base_stats.max_health = Health(value);
                }
                _ => {
                    return Err(LoadingError::UnknownParameter(
                        "Health".to_string(),
                        line_nr,
                    ));
                }
            }
        } else {
            return Err(LoadingError::FailedParsing(
                "value of health is not a number (base 10)",
                line_nr,
            ));
        };
        Ok(())
    }
}

impl GameDataParsing for Mana {
    fn parse(
        loader: &mut GameData,
        loading_state: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError> {
        if line.len() != 2 {
            return Err(LoadingError::WrongArgumentCount("Race's mana", line_nr));
        }
        if let Ok(value) = line.get(1).unwrap().parse::<StatValue>() {
            match loading_state.1 {
                LoadingMode::Race => {
                    loader.races.tmp.base_stats.mana = Mana(value);
                    loader.races.tmp.base_stats.max_mana = Mana(value);
                }
                _ => {
                    return Err(LoadingError::UnknownParameter("Mana".to_string(), line_nr));
                }
            }
        } else {
            return Err(LoadingError::FailedParsing(
                "value of mana is not a number (base 10)",
                line_nr,
            ));
        };
        Ok(())
    }
}

impl GameDataParsing for Strength {
    fn parse(
        loader: &mut GameData,
        loading_state: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError> {
        if line.len() != 2 {
            return Err(LoadingError::WrongArgumentCount("Race's strength", line_nr));
        }
        if let Ok(value) = line.get(1).unwrap().parse::<StatValue>() {
            match loading_state.1 {
                LoadingMode::Race => {
                    loader.races.tmp.base_stats.strength = Strength(value);
                }
                _ => {
                    return Err(LoadingError::UnknownParameter(
                        "Strength".to_string(),
                        line_nr,
                    ));
                }
            }
        } else {
            return Err(LoadingError::FailedParsing(
                "value of strength is not a number (base 10)",
                line_nr,
            ));
        };
        Ok(())
    }
}

impl GameDataParsing for Inteligence {
    fn parse(
        loader: &mut GameData,
        loading_state: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError> {
        if line.len() != 2 {
            return Err(LoadingError::WrongArgumentCount(
                "Race's inteligence",
                line_nr,
            ));
        }
        if let Ok(value) = line.get(1).unwrap().parse::<StatValue>() {
            match loading_state.1 {
                LoadingMode::Race => {
                    loader.races.tmp.base_stats.inteligence = Inteligence(value);
                }
                _ => {
                    return Err(LoadingError::UnknownParameter(
                        "Inteligence".to_string(),
                        line_nr,
                    ));
                }
            }
        } else {
            return Err(LoadingError::FailedParsing(
                "value of inteligence is not a number (base 10)",
                line_nr,
            ));
        };
        Ok(())
    }
}

impl GameDataParsing for Dexterity {
    fn parse(
        loader: &mut GameData,
        loading_state: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError> {
        if line.len() != 2 {
            return Err(LoadingError::WrongArgumentCount(
                "Race's dexterity",
                line_nr,
            ));
        }
        if let Ok(value) = line.get(1).unwrap().parse::<StatValue>() {
            match loading_state.1 {
                LoadingMode::Race => {
                    loader.races.tmp.base_stats.dexterity = Dexterity(value);
                }
                _ => {
                    return Err(LoadingError::UnknownParameter(
                        "Dexterity".to_string(),
                        line_nr,
                    ));
                }
            }
        } else {
            return Err(LoadingError::FailedParsing(
                "value of dexterity is not a number (base 10)",
                line_nr,
            ));
        };
        Ok(())
    }
}

impl GameDataParsing for Constitution {
    fn parse(
        loader: &mut GameData,
        loading_state: &mut LoadingState,
        line: &[&str],
        line_nr: usize,
    ) -> Result<(), LoadingError> {
        if line.len() != 2 {
            return Err(LoadingError::WrongArgumentCount(
                "Race's constitution",
                line_nr,
            ));
        }
        if let Ok(value) = line.get(1).unwrap().parse::<StatValue>() {
            match loading_state.1 {
                LoadingMode::Race => {
                    loader.races.tmp.base_stats.constitution = Constitution(value);
                }
                _ => {
                    return Err(LoadingError::UnknownParameter(
                        "Constitution".to_string(),
                        line_nr,
                    ));
                }
            }
        } else {
            return Err(LoadingError::FailedParsing(
                "value of constitution is not a number (base 10)",
                line_nr,
            ));
        };
        Ok(())
    }
}
