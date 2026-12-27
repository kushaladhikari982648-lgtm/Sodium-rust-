//! Incremental chunk-update budgeting and distance ordering.

use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ChunkKey(pub i32, pub i32);

#[derive(Clone, Debug, Default)]
pub struct UpdateQueue {
    pending: BTreeMap<ChunkKey, u64>,
}

impl UpdateQueue {
    pub fn new() -> Self {
        Self::default()
    }

    /// Insert or replace a revision.  Older revisions never overwrite newer ones.
    pub fn submit(&mut self, chunk: ChunkKey, revision: u64) {
        let entry = self.pending.entry(chunk).or_insert(revision);
        *entry = (*entry).max(revision);
    }

    /// Take at most `budget` chunks in stable chunk order.
    pub fn drain(&mut self, budget: usize) -> Vec<(ChunkKey, u64)> {
        let count = budget.min(self.pending.len());
        self.pending.iter().take(count).map(|(&chunk, &revision)| (chunk, revision)).collect()
    }

    pub fn complete(&mut self, chunk: ChunkKey) {
        self.pending.remove(&chunk);
    }

    pub fn len(&self) -> usize {
        self.pending.len()
    }

    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }
}

pub fn sort_chunks_by_distance(chunks: &mut [(ChunkKey, f64)]) {
    chunks.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updates_are_bounded_and_newest_wins() {
        let mut queue = UpdateQueue::new();
        queue.submit(ChunkKey(1, 0), 2);
        queue.submit(ChunkKey(1, 0), 1);
        queue.submit(ChunkKey(0, 0), 4);
        assert_eq!(queue.drain(1), vec![(ChunkKey(0, 0), 4)]);
        assert_eq!(queue.len(), 2);
    }
}
