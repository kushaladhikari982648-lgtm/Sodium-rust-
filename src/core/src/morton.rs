//! Morton (Z-order) indexing for cache-friendly chunk and block ordering.

#[inline]
const fn spread2(mut value: u32) -> u32 {
    value &= 0x0000_ffff;
    value = (value | (value << 8)) & 0x00ff_00ff;
    value = (value | (value << 4)) & 0x0f0f_0f0f;
    value = (value | (value << 2)) & 0x3333_3333;
    value = (value | (value << 1)) & 0x5555_5555;
    value
}

#[inline]
fn compact2(mut value: u32) -> u32 {
    value &= 0x5555_5555;
    value = (value | (value >> 1)) & 0x3333_3333;
    value = (value | (value >> 2)) & 0x0f0f_0f0f;
    value = (value | (value >> 4)) & 0x00ff_00ff;
    value = (value | (value >> 8)) & 0x0000_ffff;
    value
}

/// Interleave two 16-bit coordinates into one 32-bit key.
pub const fn morton2(x: u32, y: u32) -> u32 {
    spread2(x) | (spread2(y) << 1)
}

/// Interleave three 10-bit coordinates into a 30-bit key.
pub const fn morton3(x: u32, y: u32, z: u32) -> u32 {
    let mut result = 0;
    let mut bit = 0;
    while bit < 10 {
        result |= ((x >> bit) & 1) << (bit * 3);
        result |= ((y >> bit) & 1) << (bit * 3 + 1);
        result |= ((z >> bit) & 1) << (bit * 3 + 2);
        bit += 1;
    }
    result
}

pub fn decode2(mut key: u32) -> (u32, u32) {
    let x = compact2(key);
    key >>= 1;
    let y = compact2(key);
    (x, y)
}

pub fn decode3(key: u32) -> (u32, u32, u32) {
    let mut x = 0;
    let mut y = 0;
    let mut z = 0;
    for bit in 0..10 {
        x |= ((key >> (bit * 3)) & 1) << bit;
        y |= ((key >> (bit * 3 + 1)) & 1) << bit;
        z |= ((key >> (bit * 3 + 2)) & 1) << bit;
    }
    (x, y, z)
}

pub fn sort_by_morton(items: &mut [(i32, i32)], origin: (i32, i32)) {
    items.sort_by_key(|&(x, z)| {
        // Widen before subtracting so extreme i32 coordinates cannot panic
        // in debug builds; the key intentionally keeps the low 16 bits.
        let dx = (i64::from(x) - i64::from(origin.0)) as u32;
        let dz = (i64::from(z) - i64::from(origin.1)) as u32;
        morton2(dx, dz)
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_dimensional_round_trip() {
        for &(x, y) in &[(0, 0), (1, 0), (0, 1), (3, 5), (255, 128), (65535, 65535)] {
            assert_eq!(decode2(morton2(x, y)), (x, y));
        }
    }

    #[test]
    fn three_dimensional_round_trip() {
        for &(x, y, z) in &[(0, 0, 0), (1, 2, 3), (15, 7, 31), (1023, 1023, 1023)] {
            assert_eq!(decode3(morton3(x, y, z)), (x, y, z));
        }
    }

    #[test]
    fn sorting_extreme_coordinates_does_not_overflow() {
        let mut items = [(i32::MIN, i32::MIN), (i32::MAX, i32::MAX)];
        sort_by_morton(&mut items, (i32::MIN, i32::MIN));
        assert_eq!(items.len(), 2);
    }

    #[test]
    fn spread_and_compact_are_inverses() {
        for value in [0, 1, 2, 7, 19, 255, 4096, 65535] {
            assert_eq!(compact2(spread2(value)), value);
        }
    }
}
