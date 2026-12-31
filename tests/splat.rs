use std::path::PathBuf;
use tile_splat::{
    legal_k, needs_pad, occupancy_seed0_tick0, padded_k, read_back, scale_column_count,
    splat_codes, splat_grid, Cell, SplatError, EMPTY, MISSING, OBSERVE_SHA256, OCCUPIED,
    SPASIM_GRID,
};

fn row_128() -> Vec<Cell> {
    let mut row = vec![Cell::Empty; 128];
    row[0] = Cell::Occupied;
    row[17] = Cell::Missing;
    row[127] = Cell::Occupied;
    row
}

#[test]
fn spasim_128_wide_row_needs_no_pad() {
    assert!(legal_k(128));
    assert_eq!(128 % 16, 0);
    assert_eq!((128 / 16) % 4, 0);
    assert!(!needs_pad(128).unwrap());
    assert_eq!(padded_k(128).unwrap(), 128);
    assert_eq!(scale_column_count(128).unwrap(), 8);

    let tile = splat_grid(1, 128, &row_128()).unwrap();
    assert_eq!(tile.caller_k, 128);
    assert_eq!(tile.padded_k, 128);
    assert_eq!(tile.scale_columns, 8);
    assert_eq!(tile.codes.len(), 128);
    assert_eq!(tile.cell_at(0, 0).unwrap(), Cell::Occupied);
    assert_eq!(tile.cell_at(0, 17).unwrap(), Cell::Missing);
    assert_eq!(tile.cell_at(0, 1).unwrap(), Cell::Empty);
}

#[test]
fn width_100_pads_with_missing_to_next_legal_k() {
    assert!(!legal_k(100));
    assert!(needs_pad(100).unwrap());
    assert_eq!(padded_k(100).unwrap(), 128);
    assert_eq!(scale_column_count(padded_k(100).unwrap()).unwrap(), 8);

    let mut row = vec![Cell::Empty; 100];
    row[3] = Cell::Occupied;
    row[9] = Cell::Missing;
    let tile = splat_grid(1, 100, &row).unwrap();
    assert_eq!(tile.padded_k, 128);
    assert_eq!(tile.scale_columns, 8);
    assert_eq!(tile.caller_k, 100);
    assert_eq!(tile.cell_at(0, 3).unwrap(), Cell::Occupied);
    assert_eq!(tile.cell_at(0, 9).unwrap(), Cell::Missing);
    for col in 100..128 {
        assert_eq!(
            tile.code_at(0, col).unwrap(),
            MISSING,
            "pad column {col} must be missing, not empty"
        );
        assert_ne!(tile.code_at(0, col).unwrap(), EMPTY);
        assert_ne!(tile.code_at(0, col).unwrap(), OCCUPIED);
    }
}

#[test]
fn width_16_pads_to_64_because_scale_columns_must_be_multiple_of_4() {
    assert_eq!(16 % 16, 0);
    assert_ne!((16 / 16) % 4, 0);
    assert!(!legal_k(16));
    assert_eq!(padded_k(16).unwrap(), 64);
    assert_eq!(scale_column_count(64).unwrap(), 4);

    let row = vec![Cell::Occupied; 16];
    let tile = splat_grid(1, 16, &row).unwrap();
    assert_eq!(tile.padded_k, 64);
    for col in 16..64 {
        assert_eq!(tile.code_at(0, col).unwrap(), MISSING);
    }
}

#[test]
fn round_trip_recovers_occupied_empty_and_missing() {
    let cells = vec![
        Cell::Occupied,
        Cell::Empty,
        Cell::Missing,
        Cell::Empty,
        Cell::Occupied,
        Cell::Missing,
    ];
    // 2 rows x 3 cols. 3 is not legal, pad to 64.
    let tile = splat_grid(2, 3, &cells).unwrap();
    assert_eq!(tile.padded_k, 64);
    let back = read_back(&tile).unwrap();
    assert_eq!(back, cells);
    assert_eq!(back[0], Cell::Occupied);
    assert_eq!(back[1], Cell::Empty);
    assert_eq!(back[2], Cell::Missing);
}

#[test]
fn caller_missing_stays_missing_and_is_not_padded_as_empty() {
    let cells = vec![Cell::Missing, Cell::Empty, Cell::Occupied];
    let tile = splat_codes(1, 3, &[MISSING, EMPTY, OCCUPIED]).unwrap();
    assert_eq!(tile.cell_at(0, 0).unwrap(), Cell::Missing);
    assert_eq!(read_back(&tile).unwrap(), cells);
    assert_eq!(tile.code_at(0, 3).unwrap(), MISSING);
}

#[test]
fn unknown_code_is_refused() {
    let err = splat_codes(1, 2, &[0, 9]).unwrap_err();
    assert_eq!(err, SplatError::UnknownCode { code: 9 });
}

#[test]
fn length_mismatch_is_refused() {
    let err = splat_grid(2, 2, &[Cell::Empty; 3]).unwrap_err();
    assert_eq!(
        err,
        SplatError::LengthMismatch {
            expected: 4,
            got: 3
        }
    );
}

#[test]
fn constraint_cells_use_the_same_three_codes() {
    // Constraint clear = empty, marked = occupied, unknown = missing.
    let cells = vec![
        Cell::Empty,
        Cell::Occupied,
        Cell::Missing,
        Cell::Occupied,
    ];
    let tile = splat_grid(1, 4, &cells).unwrap();
    assert_eq!(read_back(&tile).unwrap(), cells);
    assert_eq!(tile.padded_k, 64);
    assert_eq!(tile.scale_columns, 4);
}

#[test]
fn seed0_tick0_occupancy_from_observe_tape() {
    let Some(path) = std::env::var_os("HOLO_OBSERVE").map(PathBuf::from) else {
        eprintln!("skip: set HOLO_OBSERVE");
        return;
    };
    let got = occupancy_seed0_tick0(&path).expect("observe fixture");
    assert_eq!(got.sha256, OBSERVE_SHA256);
    assert_eq!(got.tile.rows, SPASIM_GRID);
    assert_eq!(got.tile.caller_k, 128);
    assert_eq!(got.tile.padded_k, 128);
    assert_eq!(got.tile.scale_columns, 8);
    assert!(!needs_pad(got.tile.caller_k).unwrap());
    // Prior tick-0 occupied count was 64, one cell per entity if no collisions.
    // This tape has 64 unique cells on seed 0 tick 0.
    assert_eq!(got.occupied, 64);
    assert_eq!(got.tile.occupied_count(), 64);
}
