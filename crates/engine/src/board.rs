use crate::config::GameConfig;

#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    Empty,
    Obstacle { hits_left: u8 },
}

#[derive(Debug, PartialEq)]
pub struct Board {
    rows: usize,
    cols: usize,
    cells: Vec<Cell>,
}

impl Board {
    pub fn new(config: &GameConfig) -> Self {
        let rows = config.rows();
        let cols = config.cols();
        Self {
            rows,
            cols,
            cells: vec![Cell::Empty; rows * cols],
        }
    }
    fn index(&self, row: usize, col: usize) -> usize {
        assert!(row < self.rows && col < self.cols);
        row * self.cols + col
    }
    pub fn get(&self, row: usize, col: usize) -> &Cell {
        let i = self.index(row, col);
        &self.cells[i] // returns reference to cell
    }
    pub fn set(&mut self, row: usize, col: usize, cell: Cell) {
        let i = self.index(row, col);
        self.cells[i] = cell;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_of_second_row_start_is_28() {
        // making Board, then assert_eq! on board.index(1,0)
        let board = Board::new(&GameConfig::new());
        assert_eq!(board.index(1, 0), 28);
    }

    #[test]
    #[should_panic]
    fn index_rejects_column_past_the_edge() {
        // make Board, then call board.index(0,28)
        let board = Board::new(&GameConfig::new());
        board.index(0, 28);
    }
    #[test]
    fn new_board_cell_is_empty() {
        let board = Board::new(&GameConfig::new());
        assert_eq!(board.get(0, 0), &Cell::Empty); //get returns &Cell reference
    }
    #[test]
    fn set_then_get_returns_the_obstacle() {
        // create a mut board, set obstacle, then check if get() returns it
        let mut board = Board::new(&GameConfig::new());
        board.set(3, 3, Cell::Obstacle { hits_left: 4 });
        assert_eq!(board.get(3, 3), &Cell::Obstacle { hits_left: 4 });
    }
}
