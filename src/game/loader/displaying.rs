use crate::game::GameStats;

// impl std::fmt::Display for GameLoader {
//     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//         let a = writeln!(
//             f,
//             "lang:{}\ntmp_name:{}\nmode:{}\nfailure:{}",
//             self.language, self.tmp_name, self.mode, self.failure
//         );
//         for entry in self.classes.get_map().values() {
//             if let Some(class) = &entry.object {
//                 writeln!(f, "Class#{:03} {}", entry.index, class.name)?;
//                 for requirement in &class.requirements {
//                     writeln!(f, "\treq.{:?}", requirement)?;
//                 }
//                 for (skill_tier, skill) in &class.skills {
//                     writeln!(
//                         f,
//                         "\t{}->{}",
//                         skill_tier,
//                         match self.skills.get_by_index(*skill) {
//                             Some(v) => &v.name,
//                             None => "name not found",
//                         }
//                     )?;
//                 }
//             }
//         }
//         for entry in self.skills.get_map().values() {
//             if let Some(skill) = &entry.object {
//                 writeln!(f, "Skill#{:03} {}", entry.index, skill.name)?;
//                 for effect in &skill.skill_effects {
//                     write!(f, "{:?}", effect)?
//                 }
//             }
//         }
//         for entry in self.races.get_map().values() {
//             if let Some(race) = &entry.object {
//                 write!(f, "Race#{:03} {}\n\ttree:", entry.index, race.name)?;
//                 if let Some(class_id) = race.tree {
//                     write!(
//                         f,
//                         "#{:03}{}\n\t",
//                         class_id,
//                         match self.classes.get_by_index(class_id) {
//                             Some(v) => &v.name,
//                             None => "name not found",
//                         }
//                     )?;
//                 } else {
//                     write!(f, "none\n\t")?;
//                 }
//                 writeln!(f, "{}", format!("{}", race.scaling).replace("\n", "\n\t"))?;
//             }
//         }

//         a
//     }
// }

impl std::fmt::Display for GameStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "health: {}\nmana: {}\nstrength: {}\ninteligence: {}\nconstitution: {}",
            self.health, self.mana, self.strength, self.inteligence, self.constitution
        )
    }
}
