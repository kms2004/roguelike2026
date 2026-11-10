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
