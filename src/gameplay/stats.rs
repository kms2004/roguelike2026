pub type StatValue = usize;

pub struct GameStats {
    health: StatValue,
    mana: StatValue,
}

#[derive(Debug)]
pub enum StatEffect {
    Health(i8),
    Mana(i8),
}
