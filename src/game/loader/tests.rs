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
            
            .class base/swordmaster
            name pl Mistrz Miecza
            name eng Master Swordsman
            skill 0 base/efficient_footwork
            skill 0 base/heavy_cut
            req.class_max base/warrior

            .class base/warrior
            name pl Wojownik
            name eng Warrior
            skill 0 base/trained
            skill 1 base/steady_hand

            .skill base/efficient_footwork
            name pl Uważny Krok
            name eng Efficient Footwork

            .skill base/heavy_cut
            name pl Ciężkie Ostrze
            name eng Heavy Cut
            
            .skill base/stead_hand
            name pl Pewna Ręka
            name eng Steady Hand
        "
    ));
    println!("{:?}", loader);
}
