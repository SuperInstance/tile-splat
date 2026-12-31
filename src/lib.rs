//! Splat occupancy and constraint cells into NVFP4 VEC16_UE4M3 tile shape.
//!
//! Inner dimension K is a multiple of 16 and the scale-column count K/16 is a
//! multiple of 4, so legal K is a multiple of 64. Empty is 0. Occupied is 1.
//! Missing is 2. If the caller width is not already legal, pad with missing.
//! Do not pad missing with empty.
//!
//! A CPU splat into tensor-core shape is an equality reference. It is not a
//! launched kernel and not a rate. Assembler acceptance of `tcgen05` is out of
//! scope. This crate does not pack NVFP4.
//!
//! ```
//! use tile_splat::{legal_k, padded_k, scale_column_count, splat_grid, Cell};
//!
//! assert!(legal_k(128));
//! assert_eq!(padded_k(128).unwrap(), 128);
//! assert_eq!(scale_column_count(128).unwrap(), 8);
//!
//! let mut row = vec![Cell::Empty; 100];
//! row[0] = Cell::Occupied;
//! row[1] = Cell::Missing;
//! let tile = splat_grid(1, 100, &row).unwrap();
//! assert_eq!(tile.padded_k, 128);
//! assert_eq!(tile.scale_columns, 8);
//! assert_eq!(tile.cell_at(0, 0).unwrap(), Cell::Occupied);
//! assert_eq!(tile.cell_at(0, 1).unwrap(), Cell::Missing);
//! assert_eq!(tile.cell_at(0, 100).unwrap(), Cell::Missing);
//! ```

#![forbid(unsafe_code)]

mod cell;
mod error;
mod fixture;
mod sha;
mod shape;
mod splat;

pub use cell::{Cell, EMPTY, MISSING, OCCUPIED};
pub use error::SplatError;
pub use fixture::{
    occupancy_seed0_tick0, spasim_cell, Tick0Occupancy, OBSERVE_RECORD_BYTES, OBSERVE_SHA256,
    SPASIM_ENTITIES, SPASIM_GRID,
};
pub use shape::{
    legal_k, needs_pad, padded_k, scale_column_count, vec16_ue4m3_shape_ok, BLOCK,
    LEGAL_K_MULTIPLE, SCALE_ALIGN,
};
pub use splat::{read_back, read_back_codes, splat_codes, splat_grid, Tile};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legal_widths_are_multiples_of_64() {
        assert!(legal_k(64));
        assert!(legal_k(128));
        assert!(legal_k(192));
        assert!(!legal_k(16));
        assert!(!legal_k(32));
        assert!(!legal_k(48));
        assert!(!legal_k(100));
        assert!(!legal_k(0));
        assert!(vec16_ue4m3_shape_ok(128));
        assert!(!vec16_ue4m3_shape_ok(100));
    }

    #[test]
    fn missing_code_is_distinct() {
        assert_eq!(EMPTY, 0);
        assert_eq!(OCCUPIED, 1);
        assert_eq!(MISSING, 2);
        assert_ne!(MISSING, EMPTY);
        assert_ne!(MISSING, OCCUPIED);
        assert_eq!(Cell::from_code(2).unwrap(), Cell::Missing);
        assert!(Cell::from_code(3).is_err());
    }
}
