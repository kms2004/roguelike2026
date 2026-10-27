mod game_msg;

use game_msg::GameMsg;

pub struct GameDialogue {
    history: Vec<GameMsg>,
    max_history: usize,
}

impl std::fmt::Debug for GameDialogue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GameDialogue").finish()
    }
}

impl std::default::Default for GameDialogue {
    fn default() -> Self {
        GameDialogue {
            history: Vec::new(),
            max_history: 128,
        }
    }
}
