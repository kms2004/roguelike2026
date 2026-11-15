use crate::prelude::*;

#[derive(Default)]
pub struct GameData {
    pub language: GameLanguage,
    pub classes: DataIndex<ClassKey, Class>,
    pub skills: DataIndex<SkillKey, Skill>,
    pub races: DataIndex<RaceKey, Race>,
    pub environment: DataIndex<EnvKey, EnvironmentPreset>,
}

impl GameData {
    /// load given file and either include all new data or none
    /// refusal results from any amount of mentioned objects not being loaded in the end
    pub fn load_file(&mut self, file: &str) -> Result<(), ()> {
        let mut language = self.language;

        Ok(())
    }
}
