// Needs:

// 1.GameConfig struct with game's foundational dimensions:cols,rows,zone_rows
// 2.
// 3. Standard game configuration
// 4. self derived methods like zone_top() outputs rows - zone_rows, botom_row() can be rows-1, etc
// 5. Field and method privacy
// 6. #[cfg(test)] mod tests for dimensionality checks
// 7. Cargo needs to see config.rs and must make a link with lib.rs, lib.rs needs declaring of config.rs somewhere in file

#[derive(Debug, PartialEq)]
pub struct GameConfig {
    rows: usize,
    cols: usize,
    zone_rows: usize,
}

impl GameConfig {
    // Associated function, GameConfig::new()
    // No parameters, AlienDefense strict row/col/zone_rows requirements
    pub fn new() -> Self {
        Self {
            rows: 36,
            cols: 28,
            zone_rows: 6,
        }
    }
    pub fn zone_top(&self) -> usize {
        self.rows - self.zone_rows
    }
    pub fn bottom_row(&self) -> usize {
        self.rows - 1
    }
    pub fn rows(&self) -> usize {
        self.rows
    }
    pub fn cols(&self) -> usize {
        self.cols
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zone_top_is_row_30() {
        let config = GameConfig::new();
        assert_eq!(config.zone_top(), 30);
    }
    #[test]
    fn bottom_row_is_row_35() {
        let config: GameConfig = GameConfig::new();
        assert_eq!(config.bottom_row(), 35);
    }
}
