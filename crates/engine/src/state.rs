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
//revisit tests and struct+impl
#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Cell;

    #[test]
    fn two_new_states_are_equal() {
        assert_eq!(GameState::new(), GameState::new());
    }

    #[test]
    fn new_state_starts_at_frame_zero() {
        let state = GameState::new();
        assert_eq!(state.frame, 0);
    }

    #[test]
    fn new_state_board_is_all_empty() {
        let state = GameState::new();
        for row in 0..state.config.rows() {
            for col in 0..state.config.cols() {
                assert_eq!(state.board.get(row, col), &Cell::Empty);
            }
        }
    }

    #[test]
    fn states_with_different_boards_are_not_equal() {
        // Equality must notice a single changed cell,
        // If we omit this then determinism tests arent reliable.
        let mut changed = GameState::new();
        changed.board.set(3, 3, Cell::Obstacle { hits_left: 4 });
        assert_ne!(changed, GameState::new());
    }
}
