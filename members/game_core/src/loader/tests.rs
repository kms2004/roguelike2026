use crate::loader::GameData;

#[test]
/// load actual game data from data/base
pub fn test_loading_data() {
    let mut loader = GameData::default();
    println!("{:?}", std::env::current_dir());
    loader.load_file("../../data/base/modules.txt").unwrap();
    println!("{:#?}", loader);
}

#[test]
#[ignore]
/// this test auto-passed
pub fn autosuccess_loading_colour_test() {
    let mut loader = GameData::default();
    loader
        .load(
            "
            .object base/simple_wall
            char #
            colour wihte :default
            .class test/arsonist
            skill 0 Arson
        ",
        )
        .unwrap();
}
