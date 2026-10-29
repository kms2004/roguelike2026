pub type Health = i8;
pub type Mana = i8;
pub type Strength = i8;
pub type Inteligence = i8;
pub type Constitution = i8;

pub struct GameStats {
    health: Health,
    mana: Mana,
    strength: Strength,
    inteligence: Inteligence,
    constitution: Constitution,
}

#[derive(Debug)]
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
