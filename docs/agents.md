# tile-splat agent contract

## Call

```rust
padded_k(caller_k) -> Result<usize, SplatError>
scale_column_count(k) -> Result<usize, SplatError>
needs_pad(caller_k) -> Result<bool, SplatError>
splat_grid(rows, cols, cells) -> Result<Tile, SplatError>
splat_codes(rows, cols, codes) -> Result<Tile, SplatError>
read_back(tile) -> Result<Vec<Cell>, SplatError>
occupancy_seed0_tick0(path) -> Result<Tick0Occupancy, SplatError>
```

- `cells`: row-major `Cell` values, length `rows * cols`.
- `codes`: row-major `u8` values. Empty 0, occupied 1, missing 2.
- `caller_k` / `cols`: inner dimension before pad.
- Observe fixture path must hash to `02d13650a3bd5393a560970db3747b5033c93e7f68f4d7814ba8eae5650e4008`.

## Success

`Tile` names:

- `rows`: caller height, unpadded
- `caller_k`: caller width
- `padded_k`: legal inner dimension, a multiple of 64
- `scale_columns`: `padded_k / 16`, a multiple of 4
- `codes`: row-major, length `rows * padded_k`

A 128-wide spasim row: `padded_k = 128`, `scale_columns = 8`, no pad.
A 100-wide row: `padded_k = 128`, pad columns are missing code 2.

## Failure

A refused call returns one `SplatError` and no tile.

| Reason | When |
|---|---|
| `ExtentZero` | Rows, cols, or K is 0. |
| `IllegalK` | Scale-column count asked for an illegal K. |
| `LengthMismatch` | Buffer length is not `rows * cols`. |
| `UnknownCode` | Code is not 0, 1, or 2. |
| `IndexOutOfRange` | Read outside the padded tile. |
| `TileTooLarge` | Tile length overflows. |
| `ObserveShaMismatch` | Observe SHA-256 is not the named fixture. |
| `ObserveLength` | Observe length is not a multiple of 40. |
| `ObserveTooShort` | Fewer than 64 records. |
| `ObserveIo` | Observe path could not be read. |

No silent repair. Do not fill missing with empty. Do not pad with empty.

## Invariants

- Empty is 0. Occupied is 1. Missing is 2.
- Missing stays distinct from empty and from occupied.
- Legal K: `K % 16 == 0` and `(K / 16) % 4 == 0`.
- If caller K is already legal, padded K equals caller K.
- If caller K is not legal, pad with missing to the next multiple of 64.
- Scale-column count is `padded_k / 16`.
- Round-trip recovers occupied, empty, and missing on the unpadded region.
- A CPU splat into tensor-core shape is an equality reference, not a launched kernel and not a rate.

## Out of scope

NVFP4 packing, GPU kernels, tensor-core throughput, and assembler acceptance of `tcgen05`. Those jobs belong to a later sitting or to the caller.

## Does not prove

A successful tile does not prove:

- that a GPU kernel ran
- that tensor cores consumed the tile
- that NVFP4 pack and decode recovered the cells
- that a rate or tensor-core throughput was measured
- that `tcgen05` assembled
- that missing cells in a later reconstruction stayed missing after a codec round-trip
