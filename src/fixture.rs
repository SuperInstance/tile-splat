use crate::cell::Cell;
use crate::error::SplatError;
use crate::sha::sha256_hex;
use crate::splat::{splat_grid, Tile};
use std::fs;
use std::path::Path;

/// Named observe tape SHA-256.
pub const OBSERVE_SHA256: &str =
    "02d13650a3bd5393a560970db3747b5033c93e7f68f4d7814ba8eae5650e4008";
/// Spasim occupancy grid side.
pub const SPASIM_GRID: usize = 128;
/// Entities per tick.
pub const SPASIM_ENTITIES: usize = 64;
/// Observe record size in bytes.
pub const OBSERVE_RECORD_BYTES: usize = 40;

/// Cell index from a world coordinate.
///
/// `xf = round(x * 65536) as i64`; `cx = min(xf >> 24, 127)`.
pub fn spasim_cell(coord: f64) -> usize {
    let xf = (coord * 65536.0).round() as i64;
    ((xf >> 24) as usize).min(SPASIM_GRID - 1)
}

/// Occupancy of seed 0 tick 0, plus the occupied-cell count.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tick0Occupancy {
    pub tile: Tile,
    pub occupied: usize,
    pub sha256: String,
}

fn read_u64_le(bytes: &[u8], off: usize) -> u64 {
    u64::from_le_bytes(bytes[off..off + 8].try_into().expect("8 bytes"))
}

fn read_f64_le(bytes: &[u8], off: usize) -> f64 {
    f64::from_bits(read_u64_le(bytes, off))
}

/// Load seed 0 tick 0 occupancy from an observe tape.
///
/// The tape SHA-256 must match [`OBSERVE_SHA256`]. Grid is 128 by 128.
/// Empty cells stay 0. Occupied cells are 1. This fixture has no missing cells
/// in the caller region. A 128-wide row needs no pad.
pub fn occupancy_seed0_tick0(path: &Path) -> Result<Tick0Occupancy, SplatError> {
    let bytes = fs::read(path).map_err(|err| SplatError::ObserveIo {
        path: path.display().to_string(),
        message: err.to_string(),
    })?;
    if bytes.len() % OBSERVE_RECORD_BYTES != 0 {
        return Err(SplatError::ObserveLength { bytes: bytes.len() });
    }
    let sha = sha256_hex(&bytes);
    if sha != OBSERVE_SHA256 {
        return Err(SplatError::ObserveShaMismatch { got: sha });
    }
    let records = bytes.len() / OBSERVE_RECORD_BYTES;
    if records < SPASIM_ENTITIES {
        return Err(SplatError::ObserveTooShort { records });
    }

    let mut cells = vec![Cell::Empty; SPASIM_GRID * SPASIM_GRID];
    for e in 0..SPASIM_ENTITIES {
        let off = e * OBSERVE_RECORD_BYTES;
        let x = read_f64_le(&bytes, off + 8);
        let y = read_f64_le(&bytes, off + 16);
        let cx = spasim_cell(x);
        let cy = spasim_cell(y);
        cells[cy * SPASIM_GRID + cx] = Cell::Occupied;
    }

    let tile = splat_grid(SPASIM_GRID, SPASIM_GRID, &cells)?;
    let occupied = tile.occupied_count();
    Ok(Tick0Occupancy {
        tile,
        occupied,
        sha256: sha,
    })
}
