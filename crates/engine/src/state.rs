use crate::board::Board;
use crate::config::GameConfig;

#[derive(Debug, PartialEq)]
pub struct GameState {
    config: GameConfig,
    board: Board,
    frame: u64,
}

impl GameState {
    pub fn new() -> Self {
        let config = GameConfig::new();
        let board = Board::new(&config);
        Self {
            config,
            board,
            frame: 0,
        }
    }
}
