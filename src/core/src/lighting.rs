//! Compact light values and fixed-point interpolation for lighting engines.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Light {
    pub sky: u8,
    pub block: u8,
}

impl Light {
    pub const fn new(sky: u8, block: u8) -> Self {
        Self {
            sky: if sky > 15 { 15 } else { sky },
            block: if block > 15 { 15 } else { block },
        }
    }

    /// Four bits per channel, matching Minecraft's 0..15 light range.
    pub const fn pack(self) -> u8 {
        (self.sky << 4) | self.block
    }

    pub const fn unpack(packed: u8) -> Self {
        Self::new((packed >> 4) & 0x0f, packed & 0x0f)
    }

    /// Fixed-point interpolation; no floating point is needed on mobile CPUs.
    pub fn lerp(self, other: Self, numerator: u32, denominator: u32) -> Self {
        if denominator == 0 {
            return self;
        }
        let n = numerator.min(denominator);
        let blend = |a: u8, b: u8| {
            let a = u32::from(a);
            let b = u32::from(b);
            ((a * (denominator - n) + b * n) / denominator) as u8
        };
        Self::new(blend(self.sky, other.sky), blend(self.block, other.block))
    }
}

#[derive(Clone, Debug, Default)]
pub struct LightQueue {
    queue: std::collections::VecDeque<[i32; 3]>,
    queued: std::collections::BTreeSet<[i32; 3]>,
}

impl LightQueue {
    pub fn push(&mut self, position: [i32; 3]) -> bool {
        if self.queued.insert(position) {
            self.queue.push_back(position);
            true
        } else {
            false
        }
    }

    pub fn pop(&mut self) -> Option<[i32; 3]> {
        let position = self.queue.pop_front()?;
        self.queued.remove(&position);
        Some(position)
    }

    pub fn len(&self) -> usize {
        self.queue.len()
    }

    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }

    pub fn clear(&mut self) {
        self.queue.clear();
        self.queued.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_pack_round_trip() {
        for sky in 0..=15 {
            for block in 0..=15 {
                assert_eq!(Light::unpack(Light::new(sky, block).pack()), Light::new(sky, block));
            }
        }
    }

    #[test]
    fn queue_deduplicates_positions() {
        let mut queue = LightQueue::default();
        assert!(queue.push([1, 2, 3]));
        assert!(!queue.push([1, 2, 3]));
        assert_eq!(queue.pop(), Some([1, 2, 3]));
        assert!(queue.push([1, 2, 3]));
    }
}
