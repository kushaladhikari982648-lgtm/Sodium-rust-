//! Sparse voxel octree storage.  Empty branches are never allocated.

use std::collections::BTreeMap;

#[derive(Clone, Debug, Default)]
pub struct SparseOctree {
    // (level, x, y, z) -> occupied voxel count in that branch.
    nodes: BTreeMap<(u8, u32, u32, u32), u32>,
}

impl SparseOctree {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, level: u8, position: [u32; 3]) {
        if level > 31 {
            return;
        }
        let mut key = (level, position[0], position[1], position[2]);
        loop {
            let entry = self.nodes.entry(key).or_insert(0);
            *entry = entry.saturating_add(1);
            if key.0 == 0 {
                break;
            }
            key.0 -= 1;
            key.1 /= 2;
            key.2 /= 2;
            key.3 /= 2;
        }
    }

    pub fn count(&self, level: u8, position: [u32; 3]) -> Option<u32> {
        self.nodes.get(&(level, position[0], position[1], position[2])).copied()
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    pub fn clear(&mut self) {
        self.nodes.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_branches_are_not_created() {
        let mut tree = SparseOctree::new();
        tree.insert(3, [7, 7, 7]);
        assert_eq!(tree.count(3, [7, 7, 7]), Some(1));
        assert_eq!(tree.count(3, [0, 0, 0]), None);
        assert!(tree.len() > 1);
    }
}
