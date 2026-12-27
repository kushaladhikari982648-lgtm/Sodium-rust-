//! CPU-side static batching, transparency splitting, and distance ordering.
//! GPU submission remains the responsibility of a rendering backend.

use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ChunkPos(pub i32, pub i32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderPass {
    Opaque,
    Transparent,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RenderItem {
    pub mesh: u64,
    pub material: u64,
    pub distance_sq: f64,
    pub pass: RenderPass,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Batch {
    pub material: u64,
    pub meshes: Vec<u64>,
}

#[derive(Default)]
pub struct StaticBatcher {
    groups: BTreeMap<u64, Vec<u64>>,
}

impl StaticBatcher {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, material: u64, mesh: u64) {
        let meshes = self.groups.entry(material).or_default();
        if !meshes.contains(&mesh) {
            meshes.push(mesh);
        }
    }

    pub fn batches(&self) -> Vec<Batch> {
        self.groups.iter().map(|(&material, meshes)| Batch { material, meshes: meshes.clone() }).collect()
    }

    pub fn clear(&mut self) {
        self.groups.clear();
    }
}

pub fn split_passes(items: &[RenderItem]) -> (Vec<RenderItem>, Vec<RenderItem>) {
    let mut opaque = Vec::new();
    let mut transparent = Vec::new();
    for item in items {
        match item.pass {
            RenderPass::Opaque => opaque.push(item.clone()),
            RenderPass::Transparent => transparent.push(item.clone()),
        }
    }
    sort_distance(&mut opaque);
    // Back-to-front ordering is required for blended geometry.
    transparent.sort_by(|a, b| b.distance_sq.total_cmp(&a.distance_sq));
    (opaque, transparent)
}

pub fn sort_distance(items: &mut [RenderItem]) {
    items.sort_by(|a, b| {
        a.distance_sq.total_cmp(&b.distance_sq).then_with(|| a.mesh.cmp(&b.mesh))
    });
}

#[derive(Clone, Debug, Default)]
pub struct ChunkMeshPool {
    meshes: BTreeMap<ChunkPos, u64>,
    free: Vec<u64>,
}

impl ChunkMeshPool {
    pub fn acquire(&mut self, chunk: ChunkPos) -> u64 {
        if let Some(mesh) = self.meshes.get(&chunk) {
            return *mesh;
        }
        let mesh = self.free.pop().unwrap_or_else(|| self.meshes.len() as u64 + 1);
        self.meshes.insert(chunk, mesh);
        mesh
    }

    pub fn release(&mut self, chunk: ChunkPos) {
        if let Some(mesh) = self.meshes.remove(&chunk) {
            self.free.push(mesh);
        }
    }

    pub fn get(&self, chunk: ChunkPos) -> Option<u64> {
        self.meshes.get(&chunk).copied()
    }

    pub fn len(&self) -> usize {
        self.meshes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.meshes.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(mesh: u64, distance: f64, pass: RenderPass) -> RenderItem {
        RenderItem { mesh, material: 1, distance_sq: distance, pass }
    }

    #[test]
    fn transparency_is_split_and_sorted() {
        let (opaque, transparent) = split_passes(&[
            item(1, 10.0, RenderPass::Transparent),
            item(2, 20.0, RenderPass::Opaque),
            item(3, 30.0, RenderPass::Transparent),
        ]);
        assert_eq!(opaque[0].mesh, 2);
        assert_eq!(transparent.iter().map(|i| i.mesh).collect::<Vec<_>>(), vec![3, 1]);
    }

    #[test]
    fn chunk_mesh_ids_are_reused() {
        let mut pool = ChunkMeshPool::default();
        let chunk = ChunkPos(1, 2);
        let mesh = pool.acquire(chunk);
        pool.release(chunk);
        assert_eq!(pool.acquire(chunk), mesh);
    }
}
