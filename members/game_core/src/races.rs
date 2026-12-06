use crate::prelude::*;

#[derive(Clone, Debug, Default)]
pub struct Race {
    pub name: String,
    pub tree: Option<ClassKey>,
    /// each value is 1/10 of a proper one
    /// example
    /// health of 10 gives +1 health each level (1 levels*10/10)
    /// constitution of 5 gives +1 constitution each 2 levels (2 levels*5/10)
    pub scaling: GameStats,
    pub base_stats: GameStats,
}

impl std::fmt::Display for Race {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Race {}\nTree:{:?}\nBase\n{:?}Scaling\n{:?}",
            self.name, self.tree, self.base_stats, self.scaling
        )
    }
}

impl Reflection for Race {
    fn reflect() -> &'static str {
        "Race"
    }
}

// impl std::default::Default for Race {
//     fn default() -> Self {
//         Self {
//             name: Default::default(),
//             tree: Default::default(),
//             scaling: Default::default(),
//         }
//     }
// }

impl PartialEq for Race {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}
