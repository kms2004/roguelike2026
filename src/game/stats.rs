pub type Health = i8;
pub type Mana = i8;
pub type Strength = i8;
pub type Inteligence = i8;
pub type Constitution = i8;

#[derive(Clone, Debug, Default)]
pub struct GameStats {
    pub health: Health,
    pub mana: Mana,
    pub strength: Strength,
    pub inteligence: Inteligence,
    pub constitution: Constitution,
}

// impl std::default::Default for GameStats {
//     fn default() -> Self {
//         Self {
//             health: Default::default(),
//             mana: Default::default(),
//             strength: Default::default(),
//             inteligence: Default::default(),
//             constitution: Default::default(),
//         }
//     }
// }

#[derive(Debug, Clone)]
pub enum StatEffect {
    /// representation of current physical state
    Health(Health),
    /// pool of energy for arcane actions
    Mana(Mana),
    /// physical damage modifier + armour weight limitations
    Strength(Strength),
    /// magical damage modifier + arcane tools limitations
    Inteligence(Inteligence),
    /// health scaling + effects resistance
    Constitution(Constitution),
}
