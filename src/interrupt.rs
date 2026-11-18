/// escalated from deeper code to the Window layer
/// only for major, one-off actions
pub enum InterruptCommand {
    // drop **all** the game data, entities, classes, presets and more :)
    DropData,
    QuitGame,
    None,
}
