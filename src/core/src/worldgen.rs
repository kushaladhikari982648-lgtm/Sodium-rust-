//! Deterministic world-generation helpers and job metadata.
//! Actual chunk generation remains a backend responsibility.

use crate::random_tick::splitmix64;

#[derive(Clone, Copy, Debug)]
pub struct WorldRng(u64);

impl WorldRng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        let value = splitmix64(self.0);
        self.0 = value;
        value
    }

    pub fn next_bool(&mut self) -> bool {
        self.next_u64() & 1 != 0
    }

    pub fn next_below(&mut self, upper: u32) -> u32 {
        if upper == 0 { 0 } else { (self.next_u64() % u64::from(upper)) as u32 }
    }
}

pub fn terrain_height(seed: u64, x: i32, z: i32) -> i32 {
    let noise = splitmix64(seed ^ (x as u32 as u64).rotate_left(13) ^ (z as u32 as u64).rotate_left(29));
    48 + ((noise >> 32) % 33) as i32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChunkGenJob {
    pub chunk: [i32; 2],
    pub seed: u64,
    pub revision: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generation_is_deterministic() {
        assert_eq!(terrain_height(7, 2, -4), terrain_height(7, 2, -4));
        let mut a = WorldRng::new(9);
        let mut b = WorldRng::new(9);
        assert_eq!(a.next_u64(), b.next_u64());
    }
}
