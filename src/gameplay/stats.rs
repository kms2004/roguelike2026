pub type statType = usize;

pub struct GameStats {
    health: statType,
    mana: statType,
}

#[derive(Debug)]
pub enum StatEffect {
    Health(i8),
    Mana(i8),
}
