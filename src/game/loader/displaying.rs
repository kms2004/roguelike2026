use crate::game::{
    GameStats, Reflection,
    loader::{
        entries::{Entry, ObjectRegister},
        game_loader::GameLoader,
    },
};

impl std::fmt::Display for GameLoader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let a = write!(
            f,
            "lang:{}\ntmp_name:{}\nmode:{}\nfailure:{}\n",
            self.language, self.tmp_name, self.mode, self.failure
        );
        for (_, entry) in self.classes.get_map() {
            if let Some(class) = &entry.object {
                write!(f, "Class#{:03} {}\n", entry.index, class.name)?;
                for requirement in &class.requirements {
                    write!(f, "\treq.{:?}\n", requirement)?;
                }
                for (skill_tier, skill) in &class.skills {
                    write!(
                        f,
                        "\t{}->{}\n",
                        skill_tier,
                        match self.skills.get_by_index(*skill) {
                            Some(v) => &v.name,
                            None => "name not found",
                        }
                    )?;
                }
            }
        }
        for (_, entry) in self.skills.get_map() {
            if let Some(skill) = &entry.object {
                write!(f, "Skill#{:03} {}\n", entry.index, skill.name)?;
                for effect in &skill.skill_effects {
                    write!(f, "{:?}", effect)?
                }
            }
        }
        for (_, entry) in self.races.get_map() {
            if let Some(race) = &entry.object {
                write!(f, "Race#{:03} {}\n\ttree:", entry.index, race.name)?;
                if let Some(class_id) = race.tree {
                    write!(
                        f,
                        "#{:03}{}\n\t",
                        class_id,
                        match self.classes.get_by_index(class_id) {
                            Some(v) => &v.name,
                            None => "name not found",
                        }
                    )?;
                } else {
                    write!(f, "none\n\t")?;
                }
                write!(f, "{}\n", format!("{}", race.scaling).replace("\n", "\n\t"))?;
            }
        }

        a
    }
}

impl std::fmt::Display for GameStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "health: {}\nmana: {}\nstrength: {}\ninteligence: {}\nconstitution: {}",
            self.health, self.mana, self.strength, self.inteligence, self.constitution
        )
    }
}
