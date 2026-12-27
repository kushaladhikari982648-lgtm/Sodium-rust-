//! Weld duplicate vertices at chunk borders without retaining a second mesh.

use std::collections::BTreeMap;

#[derive(Default)]
pub struct BorderStitcher {
    seen: BTreeMap<[i64; 3], u32>,
    next: u32,
}

impl BorderStitcher {
    pub fn new() -> Self {
        Self::default()
    }

    /// Quantize to 1/1024 block and return a stable vertex index.  Positions
    /// on opposite sides of a border therefore share an index when they match.
    pub fn weld(&mut self, position: [f64; 3]) -> Option<u32> {
        if !position.iter().all(|value| value.is_finite()) {
            return None;
        }
        let key = position.map(|value| (value * 1024.0).round() as i64);
        if let Some(index) = self.seen.get(&key) {
            return Some(*index);
        }
        let index = self.next;
        self.next = self.next.saturating_add(1);
        self.seen.insert(key, index);
        Some(index)
    }

    pub fn len(&self) -> usize {
        self.seen.len()
    }

    pub fn clear(&mut self) {
        self.seen.clear();
        self.next = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matching_border_positions_share_an_index() {
        let mut stitcher = BorderStitcher::new();
        let a = stitcher.weld([0.0, 1.0, 2.0]).unwrap();
        let b = stitcher.weld([0.0, 1.0, 2.0]).unwrap();
        assert_eq!(a, b);
        assert_eq!(stitcher.len(), 1);
    }
}
