use crate::cell::{Cell, MISSING};
use crate::error::SplatError;
use crate::shape::{padded_k, scale_column_count};

/// Dense CPU tile. Inner dimension `padded_k` is legal for VEC16_UE4M3.
///
/// This is an equality reference. It is not a launched kernel and not a rate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tile {
    /// Row count. Height is not padded.
    pub rows: usize,
    /// Caller width before pad.
    pub caller_k: usize,
    /// Inner dimension after pad. Multiple of 64.
    pub padded_k: usize,
    /// `padded_k / 16`. Multiple of 4.
    pub scale_columns: usize,
    /// Row-major codes, length `rows * padded_k`.
    pub codes: Vec<u8>,
}

impl Tile {
    /// Code at `(row, col)` in the padded tile.
    pub fn code_at(&self, row: usize, col: usize) -> Result<u8, SplatError> {
        if row >= self.rows || col >= self.padded_k {
            return Err(SplatError::IndexOutOfRange {
                row,
                col,
                rows: self.rows,
                cols: self.padded_k,
            });
        }
        Ok(self.codes[row * self.padded_k + col])
    }

    /// Cell at `(row, col)` in the padded tile.
    pub fn cell_at(&self, row: usize, col: usize) -> Result<Cell, SplatError> {
        Cell::from_code(self.code_at(row, col)?)
    }

    /// Occupied-cell count on the unpadded region.
    pub fn occupied_count(&self) -> usize {
        let mut n = 0usize;
        for row in 0..self.rows {
            let start = row * self.padded_k;
            for col in 0..self.caller_k {
                if self.codes[start + col] == crate::cell::OCCUPIED {
                    n += 1;
                }
            }
        }
        n
    }
}

fn check_grid(rows: usize, cols: usize, len: usize) -> Result<usize, SplatError> {
    if rows == 0 {
        return Err(SplatError::ExtentZero { name: "rows" });
    }
    if cols == 0 {
        return Err(SplatError::ExtentZero { name: "cols" });
    }
    let expected = rows
        .checked_mul(cols)
        .ok_or(SplatError::TileTooLarge {
            rows,
            padded_k: cols,
        })?;
    if len != expected {
        return Err(SplatError::LengthMismatch {
            expected,
            got: len,
        });
    }
    let pk = padded_k(cols)?;
    rows.checked_mul(pk).ok_or(SplatError::TileTooLarge {
        rows,
        padded_k: pk,
    })?;
    Ok(pk)
}

fn splat_codes_inner(
    rows: usize,
    cols: usize,
    codes: &[u8],
) -> Result<Tile, SplatError> {
    let pk = check_grid(rows, cols, codes.len())?;
    let scale_columns = scale_column_count(pk)?;
    let mut out = vec![MISSING; rows * pk];
    for row in 0..rows {
        let src = row * cols;
        let dst = row * pk;
        for col in 0..cols {
            let cell = Cell::from_code(codes[src + col])?;
            out[dst + col] = cell.code();
        }
        // Remaining columns stay MISSING. Pad is missing, not empty.
    }
    Ok(Tile {
        rows,
        caller_k: cols,
        padded_k: pk,
        scale_columns,
        codes: out,
    })
}

/// Splat a row-major occupancy or constraint grid into VEC16_UE4M3 tile shape.
///
/// If `cols` is not already legal, each row is padded with the missing code.
/// Pad is missing, not empty. Missing caller cells stay missing.
pub fn splat_grid(rows: usize, cols: usize, cells: &[Cell]) -> Result<Tile, SplatError> {
    let codes: Vec<u8> = cells.iter().map(|c| c.code()).collect();
    splat_codes_inner(rows, cols, &codes)
}

/// Splat a row-major code buffer. Codes must be 0, 1, or 2.
pub fn splat_codes(rows: usize, cols: usize, codes: &[u8]) -> Result<Tile, SplatError> {
    splat_codes_inner(rows, cols, codes)
}

/// Read back the unpadded region as cells, row-major, length `rows * caller_k`.
pub fn read_back(tile: &Tile) -> Result<Vec<Cell>, SplatError> {
    let mut out = Vec::with_capacity(tile.rows * tile.caller_k);
    for row in 0..tile.rows {
        for col in 0..tile.caller_k {
            out.push(tile.cell_at(row, col)?);
        }
    }
    Ok(out)
}

/// Read back the unpadded region as codes.
pub fn read_back_codes(tile: &Tile) -> Result<Vec<u8>, SplatError> {
    Ok(read_back(tile)?.into_iter().map(Cell::code).collect())
}
