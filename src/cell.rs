use crate::error::SplatError;

/// Empty cell. Distinct from occupied and from missing.
pub const EMPTY: u8 = 0;
/// Occupied or constraint-marked cell. Distinct from empty and from missing.
pub const OCCUPIED: u8 = 1;
/// Missing cell. Distinct from empty and from occupied. Pad uses this code.
pub const MISSING: u8 = 2;

/// One occupancy or constraint cell.
///
/// Empty is 0. Occupied is 1. Missing is 2. Missing is not empty and not occupied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Empty,
    Occupied,
    Missing,
}

impl Cell {
    /// Stored code: empty 0, occupied 1, missing 2.
    pub fn code(self) -> u8 {
        match self {
            Self::Empty => EMPTY,
            Self::Occupied => OCCUPIED,
            Self::Missing => MISSING,
        }
    }

    /// Parse a stored code. Any other value is `UnknownCode`.
    pub fn from_code(code: u8) -> Result<Self, SplatError> {
        match code {
            EMPTY => Ok(Self::Empty),
            OCCUPIED => Ok(Self::Occupied),
            MISSING => Ok(Self::Missing),
            other => Err(SplatError::UnknownCode { code: other }),
        }
    }

    pub fn is_empty(self) -> bool {
        matches!(self, Self::Empty)
    }

    pub fn is_occupied(self) -> bool {
        matches!(self, Self::Occupied)
    }

    pub fn is_missing(self) -> bool {
        matches!(self, Self::Missing)
    }
}
