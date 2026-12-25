//! Interleaving of two 30-bit integers (a Morton or Z-order code) with masks and shifts.

/// Moves bit i of the low 32 bits of `x` to bit 2i.
pub(crate) const fn spread(x: u32) -> u64 {
    let x = x as u64;
    let x = (x | (x << 16)) & 0x0000_ffff_0000_ffff;
    let x = (x | (x << 8)) & 0x00ff_00ff_00ff_00ff;
    let x = (x | (x << 4)) & 0x0f0f_0f0f_0f0f_0f0f;
    let x = (x | (x << 2)) & 0x3333_3333_3333_3333;
    (x | (x << 1)) & 0x5555_5555_5555_5555
}

/// Collects the even bits of `x`: the inverse of [`spread`].
pub(crate) const fn compact(x: u64) -> u32 {
    let x = x & 0x5555_5555_5555_5555;
    let x = (x | (x >> 1)) & 0x3333_3333_3333_3333;
    let x = (x | (x >> 2)) & 0x0f0f_0f0f_0f0f_0f0f;
    let x = (x | (x >> 4)) & 0x00ff_00ff_00ff_00ff;
    let x = (x | (x >> 8)) & 0x0000_ffff_0000_ffff;
    (x | (x >> 16)) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spread_places_each_bit_and_compact_undoes_it() {
        for bit in 0..32 {
            assert_eq!(spread(1 << bit), 1 << (2 * bit));
        }
        for x in [0, 1, 0x3fff_ffff, 0xdead_beef, u32::MAX] {
            assert_eq!(compact(spread(x)), x);
            assert_eq!(compact(spread(x) | (spread(!x) << 1)), x);
        }
    }
}
