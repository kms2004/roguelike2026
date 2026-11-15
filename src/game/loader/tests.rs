use std::path::Path;

use crate::{game::loader::game_loader::GameLoader, prelude::*};

#[test]
/// load actual game data from data/base
pub fn test_loading_data() {
    let mut loader = GameLoader::new();
    println!("{:?}", std::env::current_dir());
    loader
        .load_files(Path::new("./data/base/modules.txt"))
        .unwrap();
    println!("{}", loader);
}

#[test]
#[ignore]
/// this test auto-passed
pub fn autosuccess_loading_colour_test() {
    let mut loader = GameLoader::new();
    loader.load(
        "
            .object base/simple_wall
            char #
            colour wihte :default
            .class test/arsonist
            skill 0 Arson
        ",
    );
}
