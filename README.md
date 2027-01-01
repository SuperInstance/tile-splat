# tile-splat

[Source](https://github.com/SuperInstance/tile-splat) · [API docs](https://docs.rs/tile-splat) · [crates.io](https://crates.io/crates/tile-splat)

`tile-splat` rasterizes occupancy and constraint cells into tiles whose inner dimension K is a multiple of 16 and whose NVFP4 scale-column count K/16 is a multiple of 4. That is the cuBLASLt `VEC16_UE4M3` shape named in the holographic ideation. Legal K is a multiple of 64.

Empty is 0. Occupied is 1. Missing is 2. Missing stays a distinct code. If the caller width is not already legal, pad with the missing code. Do not pad missing with empty.

A CPU splat into tensor-core shape is an equality reference. It is not a launched kernel and not a rate. This crate does not pack NVFP4 and does not launch a GPU kernel.

Library name: `tile_splat`.

## Install

```sh
cargo add tile-splat
```

To run the tests from a clone:

```sh
cargo test
```

## Level 1 — copy-paste a 100-wide row

```rust
use tile_splat::{padded_k, scale_column_count, splat_grid, Cell};

assert_eq!(padded_k(100).unwrap(), 128);
assert_eq!(scale_column_count(128).unwrap(), 8);

let mut row = vec![Cell::Empty; 100];
row[0] = Cell::Occupied;
row[1] = Cell::Missing;
let tile = splat_grid(1, 100, &row).unwrap();
assert_eq!(tile.padded_k, 128);
assert_eq!(tile.scale_columns, 8);
assert_eq!(tile.cell_at(0, 100).unwrap(), Cell::Missing);
```

A 128-wide spasim occupancy row already fits: `128 % 16 == 0` and `8 % 4 == 0`. No pad is required.

## Level 2 — codes, pad, round-trip

`splat_grid` takes `Cell` values. `splat_codes` takes stored codes 0, 1, or 2. Any other code is `UnknownCode`.

`read_back` recovers the unpadded region. Occupied, empty, and missing on that region survive the splat.

Pad columns are missing (`2`), not empty (`0`).

## Level 3 — call signature

```rust
pub fn padded_k(caller_k: usize) -> Result<usize, SplatError>
pub fn scale_column_count(k: usize) -> Result<usize, SplatError>
pub fn splat_grid(rows: usize, cols: usize, cells: &[Cell]) -> Result<Tile, SplatError>
pub fn splat_codes(rows: usize, cols: usize, codes: &[u8]) -> Result<Tile, SplatError>
pub fn read_back(tile: &Tile) -> Result<Vec<Cell>, SplatError>
```

`Tile` names `rows`, `caller_k`, `padded_k`, `scale_columns`, and row-major `codes`.

## Level 4 — what a splat does not prove

A successful tile shows that those cells were written at the named shape, with missing kept distinct and pad filled with missing. It does not show that a GPU kernel ran, that tensor cores accepted the tile, that NVFP4 packing recovered the cells, or that a rate was measured. Assembler acceptance of `tcgen05` is out of scope.

Read [docs/guide.md](docs/guide.md) for the rules and [docs/agents.md](docs/agents.md) for the call contract.

## Related crates

- [`occupancy-tile`](https://crates.io/crates/occupancy-tile): builds the occupancy cells
- [`pack-layout`](https://crates.io/crates/pack-layout): names how the numbers are laid out before packing
- [`refine-demand`](https://crates.io/crates/refine-demand): chooses which tiles to refine

## License

MIT OR Apache-2.0.
