use crate::prelude::*;

#[derive(Clone, Debug, Default)]
pub struct Skill {
    pub name: String,
    pub skill_effects: Vec<SkillEffect>,
}

impl std::fmt::Display for Skill {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Class {}\nEffects\n{:#?}\n",
            self.name, self.skill_effects
        )
    }
}

#[derive(Clone, Debug)]
pub enum SkillEffect {
    Active(ActiveSkill),
    Passive(PassiveSkill),
}

#[derive(Clone, Debug, Default)]
pub enum ActiveSkill {
    #[default]
    TemporaryBuff,
    AreaAttack,
    Creation,
}

#[derive(Clone, Debug, Default)]
pub enum PassiveSkill {
    #[default]
    Buff,
    ActionUnlock, // hope to add more stuff
}

impl Reflection for Skill {
    fn reflect() -> &'static str {
        "Skill"
    }
}

impl PartialEq for Skill {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}
