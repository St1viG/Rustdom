use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct GridPosition {
    pub row: u8,
    pub col: u8,
}

impl GridPosition {
    pub fn new(row: u8, col: u8) -> Self {
        Self { row, col }
    }

    pub fn center() -> Self {
        Self { row: 1, col: 1 }
    }

    pub fn is_valid(&self) -> bool {
        self.row <= 2 && self.col <= 2
    }

    pub fn distance(&self, other: &GridPosition) -> u8 {
        self.row.abs_diff(other.row) + self.col.abs_diff(other.col)
    }

    pub fn adjacent(&self) -> Vec<GridPosition> {
        let mut result = Vec::new();
        if self.row > 0 {
            result.push(GridPosition::new(self.row - 1, self.col));
        }
        if self.row < 2 {
            result.push(GridPosition::new(self.row + 1, self.col));
        }
        if self.col > 0 {
            result.push(GridPosition::new(self.row, self.col - 1));
        }
        if self.col < 2 {
            result.push(GridPosition::new(self.row, self.col + 1));
        }
        result
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Pattern {
    Single,
    Cross,
    Row,
    LShape,
    TShape,
}

impl Pattern {
    pub fn offsets(&self) -> Vec<(i8, i8)> {
        match self {
            Pattern::Single => vec![(0, 0)],
            Pattern::Cross => vec![(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)],
            Pattern::Row => vec![(0, -1), (0, 0), (0, 1)],
            Pattern::LShape => vec![(0, 0), (1, 0), (2, 0), (2, 1)],
            Pattern::TShape => vec![(0, 0), (-1, 0), (0, -1)],
        }
    }

    pub fn affected_tiles(&self, origin: GridPosition) -> Vec<GridPosition> {
        self.offsets()
            .iter()
            .filter_map(|&(dr, dc)| {
                let r = origin.row as i8 + dr;
                let c = origin.col as i8 + dc;
                if r >= 0 && r <= 2 && c >= 0 && c <= 2 {
                    Some(GridPosition::new(r as u8, c as u8))
                } else {
                    None
                }
            })
            .collect()
    }
}
