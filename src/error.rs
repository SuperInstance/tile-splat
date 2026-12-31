use std::fmt;

/// Named refusal. A refused call returns one reason and no tile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SplatError {
    /// A grid extent is 0.
    ExtentZero { name: &'static str },
    /// K is not a legal VEC16_UE4M3 inner dimension.
    IllegalK { k: usize },
    /// The cell buffer length does not match `rows * cols`.
    LengthMismatch { expected: usize, got: usize },
    /// A cell code is not empty, occupied, or missing.
    UnknownCode { code: u8 },
    /// A row or column index is outside the tile.
    IndexOutOfRange {
        row: usize,
        col: usize,
        rows: usize,
        cols: usize,
    },
    /// `rows * padded_k` overflows `usize`.
    TileTooLarge { rows: usize, padded_k: usize },
    /// The observe tape SHA-256 does not match the named fixture.
    ObserveShaMismatch { got: String },
    /// The observe tape length is not a multiple of 40 bytes.
    ObserveLength { bytes: usize },
    /// The observe tape is shorter than seed 0 tick 0.
    ObserveTooShort { records: usize },
    /// The observe file could not be read.
    ObserveIo { path: String, message: String },
}

impl fmt::Display for SplatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ExtentZero { name } => write!(f, "{name} is 0"),
            Self::IllegalK { k } => write!(
                f,
                "k {k} is not legal: need k % 16 == 0 and (k / 16) % 4 == 0"
            ),
            Self::LengthMismatch { expected, got } => {
                write!(f, "cell buffer length {got} != {expected}")
            }
            Self::UnknownCode { code } => {
                write!(f, "cell code {code} is not empty, occupied, or missing")
            }
            Self::IndexOutOfRange {
                row,
                col,
                rows,
                cols,
            } => write!(
                f,
                "index ({row}, {col}) is outside rows {rows} cols {cols}"
            ),
            Self::TileTooLarge { rows, padded_k } => {
                write!(f, "tile {rows} x {padded_k} overflows usize")
            }
            Self::ObserveShaMismatch { got } => {
                write!(f, "observe SHA-256 {got} does not match the named fixture")
            }
            Self::ObserveLength { bytes } => {
                write!(f, "observe length {bytes} is not a multiple of 40")
            }
            Self::ObserveTooShort { records } => {
                write!(f, "observe has {records} records; seed 0 tick 0 needs 64")
            }
            Self::ObserveIo { path, message } => {
                write!(f, "could not read observe tape {path}: {message}")
            }
        }
    }
}

impl std::error::Error for SplatError {}
