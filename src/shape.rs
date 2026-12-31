use crate::error::SplatError;

/// NVFP4 block length. One UE4M3 scale covers 16 elements.
pub const BLOCK: usize = 16;
/// cuBLASLt `VEC16_UE4M3` wants the scale-column count to be a multiple of 4.
pub const SCALE_ALIGN: usize = 4;
/// Legal K is a multiple of `BLOCK * SCALE_ALIGN` = 64.
pub const LEGAL_K_MULTIPLE: usize = BLOCK * SCALE_ALIGN;

/// True when `k` is a legal inner dimension: `k % 16 == 0` and `(k / 16) % 4 == 0`.
pub fn legal_k(k: usize) -> bool {
    k > 0 && k % BLOCK == 0 && (k / BLOCK) % SCALE_ALIGN == 0
}

/// Next legal K that is at least `caller_k`. Already-legal widths stay put.
///
/// Legal K is a multiple of 64. A 128-wide spasim row already fits.
/// A 100-wide row pads to 128.
pub fn padded_k(caller_k: usize) -> Result<usize, SplatError> {
    if caller_k == 0 {
        return Err(SplatError::ExtentZero { name: "k" });
    }
    let rem = caller_k % LEGAL_K_MULTIPLE;
    if rem == 0 {
        Ok(caller_k)
    } else {
        caller_k
            .checked_add(LEGAL_K_MULTIPLE - rem)
            .ok_or(SplatError::TileTooLarge {
                rows: 1,
                padded_k: caller_k,
            })
    }
}

/// Scale-column count `K / 16` for a legal K. Refuses an illegal width.
pub fn scale_column_count(k: usize) -> Result<usize, SplatError> {
    if !legal_k(k) {
        return Err(SplatError::IllegalK { k });
    }
    Ok(k / BLOCK)
}

/// True when the caller width already satisfies the VEC16_UE4M3 shape.
pub fn needs_pad(caller_k: usize) -> Result<bool, SplatError> {
    Ok(padded_k(caller_k)? != caller_k)
}

/// Tiny shape helper. Does not pack NVFP4.
pub fn vec16_ue4m3_shape_ok(k: usize) -> bool {
    legal_k(k)
}
