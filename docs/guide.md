# tile-splat guide

## Why a splat crate exists

A later tensor-core sitting wants dense tiles whose inner dimension matches NVFP4 `VEC16_UE4M3`: K is a multiple of 16, and the scale-column count K/16 is a multiple of 4. Occupancy and constraint maps from spasim are not always that width. This crate writes the CPU equality tile. It does not launch a kernel.

## Cell codes

| Cell | Code |
|---|---|
| Empty | 0 |
| Occupied | 1 |
| Missing | 2 |

Missing is not 0 and not 1. A missing cell is not an empty cell. Constraint maps use the same three codes: clear is empty, marked is occupied, unknown is missing.

## Pad rule

Legal K means `K % 16 == 0` and `(K / 16) % 4 == 0`. Those two conditions together mean K is a multiple of 64.

If the caller width already satisfies both, padded K equals caller K. A 128-wide spasim occupancy row already fits: `128 % 16 == 0` and `8 % 4 == 0`.

If the caller width does not fit, pad each row to the next legal width with the missing code. A 100-wide row pads to 128. Pad columns are missing, not empty. Caller missing cells stay missing.

Height is not padded. The tile reports `padded_k` and `scale_columns = padded_k / 16`.

## Round-trip

Splat then `read_back` recovers occupied, empty, and missing on the unpadded region. Pad columns are not part of that recovery.

## Spasim fixture

Optional fixture: seed 0 tick 0 occupancy from the perspective-forcing observe tape, SHA-256 `02d13650a3bd5393a560970db3747b5033c93e7f68f4d7814ba8eae5650e4008`.

Cell rule: `xf = round(x * 65536) as i64`; `cx = min(xf >> 24, 127)`. Same for `y`. Grid 128. 64 entities.

The fixture loader refuses a tape whose SHA-256 does not match.

## Refusals

| Reason | When |
|---|---|
| `ExtentZero` | Rows, cols, or K is 0. |
| `IllegalK` | `scale_column_count` was asked for a width that is not legal. |
| `LengthMismatch` | Cell buffer length is not `rows * cols`. |
| `UnknownCode` | A code is not 0, 1, or 2. |
| `IndexOutOfRange` | A read is outside the padded tile. |
| `TileTooLarge` | `rows * padded_k` overflows. |
| `ObserveShaMismatch` | Observe tape SHA-256 is not the named fixture. |
| `ObserveLength` | Observe length is not a multiple of 40. |
| `ObserveTooShort` | Fewer than 64 records. |
| `ObserveIo` | The observe path could not be read. |

A refused call returns one reason and no tile.

## What this crate does not do

NVFP4 packing, GPU launch, tensor-core throughput, `tcgen05` assembly, and rate measurement. A CPU splat into tensor-core shape is an equality reference, not a launched kernel and not a rate.
