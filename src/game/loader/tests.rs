use crate::prelude::*;

#[test]
/// check if first loading a class and then skills that it requires works
pub fn test_loading_unordered_data() {
    let mut loader = GameLoader::new();
    assert!(loader.load(
        "
            .skill base/trained
            name pl Trening
            name eng Trained
            
            .class base/warrior
            name pl Wojownik
            name eng Warrior
            skill 0 base/trained
            skill 1 base/steady_hand
            
            .skill base/stead_hand
            name pl Pewna Ręka
            name eng Steady Hand
        "
    ))
}
