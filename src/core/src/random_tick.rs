//! Deterministic random-tick throttling primitives.  The game remains authoritative;
//! these functions only decide whether a caller should schedule work.

#[inline]
pub fn splitmix64(mut value: u64) -> u64 {
    value = value.wrapping_add(0x9e37_79b9_7f4a_7c15);
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    value ^ (value >> 31)
}

pub fn hash_chunk(chunk_x: i32, chunk_z: i32, tick: u64, salt: u64) -> u64 {
    let mut value = salt ^ (tick.rotate_left(17));
    value ^= (chunk_x as u32 as u64).rotate_left(11);
    value ^= (chunk_z as u32 as u64).rotate_left(23);
    splitmix64(value)
}

/// Distant chunks run fewer random ticks.  The hash makes the choice stable for a
/// given chunk/tick rather than depending on thread scheduling.
pub fn should_random_tick(
    chunk: [i32; 2],
    camera_chunk: [i32; 2],
    tick: u64,
    view_distance: u32,
    salt: u64,
) -> bool {
    // Use unsigned 128-bit intermediates: the difference of two i32 chunk
    // coordinates and the square of a u32 view distance do not fit in i64.
    let dx = (i64::from(chunk[0]) - i64::from(camera_chunk[0])) as i128;
    let dz = (i64::from(chunk[1]) - i64::from(camera_chunk[1])) as i128;
    let distance_sq = (dx * dx + dz * dz) as u128;
    let radius = u128::from(view_distance);
    if distance_sq > radius * radius {
        return false;
    }
    let half_radius = u128::from(view_distance / 2).max(1);
    let period: u64 = if distance_sq > half_radius * half_radius { 4 } else { 1 };
    if period == 1 {
        return true;
    }
    let bucket = tick / u64::from(period);
    hash_chunk(chunk[0], chunk[1], bucket, salt) & (u64::from(period) - 1) == 0
}

#[derive(Clone, Copy, Debug)]
pub struct RedrawThrottle {
    pub interval_ms: u64,
    pub last_redraw_ms: u64,
    pub dirty: bool,
}

impl RedrawThrottle {
    pub const fn new(interval_ms: u64) -> Self {
        Self { interval_ms, last_redraw_ms: 0, dirty: true }
    }

    pub fn should_redraw(&mut self, now_ms: u64, content_changed: bool) -> bool {
        self.dirty |= content_changed;
        if !self.dirty {
            return false;
        }
        if now_ms.saturating_sub(self.last_redraw_ms) < self.interval_ms {
            return false;
        }
        self.last_redraw_ms = now_ms;
        self.dirty = false;
        true
    }

    pub fn invalidate(&mut self) {
        self.dirty = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outside_view_distance_is_skipped() {
        assert!(!should_random_tick([100, 0], [0, 0], 10, 8, 1));
    }

    #[test]
    fn extreme_coordinates_do_not_overflow() {
        assert!(!should_random_tick(
            [i32::MAX, i32::MAX],
            [i32::MIN, i32::MIN],
            10,
            u32::MAX,
            1,
        ));
        assert!(should_random_tick(
            [i32::MAX, i32::MAX],
            [i32::MAX, i32::MAX],
            10,
            u32::MAX,
            1,
        ));
    }

    #[test]
    fn throttle_waits_for_interval_and_change() {
        let mut throttle = RedrawThrottle::new(10);
        assert!(throttle.should_redraw(10, false));
        assert!(!throttle.should_redraw(11, false));
        assert!(!throttle.should_redraw(19, false));
        assert!(throttle.should_redraw(20, true));
    }
}
