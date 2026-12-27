//! Structure-of-arrays storage for vertex streams.

use crate::vertex::Vertex;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct VertexSoA {
    pub positions: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub colors: Vec<u32>,
    pub lights: Vec<u16>,
    pub indices: Vec<u32>,
}

impl VertexSoA {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            positions: Vec::with_capacity(capacity),
            uvs: Vec::with_capacity(capacity),
            colors: Vec::with_capacity(capacity),
            lights: Vec::with_capacity(capacity),
            indices: Vec::with_capacity(capacity),
        }
    }

    pub fn push(&mut self, vertex: Vertex) -> u32 {
        let index = self.positions.len() as u32;
        self.positions.push(vertex.position);
        self.uvs.push(vertex.uv);
        self.colors.push(vertex.color);
        self.lights.push(vertex.light);
        index
    }

    pub fn push_indexed(&mut self, vertex: Vertex) -> u32 {
        let index = self.push(vertex);
        self.indices.push(index);
        index
    }

    pub fn len(&self) -> usize {
        self.positions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.positions.is_empty()
    }

    pub fn clear(&mut self) {
        self.positions.clear();
        self.uvs.clear();
        self.colors.clear();
        self.lights.clear();
        self.indices.clear();
    }

    pub fn get(&self, index: usize) -> Option<Vertex> {
        Some(Vertex {
            position: *self.positions.get(index)?,
            uv: *self.uvs.get(index)?,
            color: *self.colors.get(index)?,
            light: *self.lights.get(index)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_stay_aligned() {
        let mut soa = VertexSoA::new();
        let vertex = Vertex::new([1.0, 2.0, 3.0], [0.25, 0.75], 0x1234_5678, 0xabcd);
        assert_eq!(soa.push_indexed(vertex), 0);
        assert_eq!(soa.get(0), Some(vertex));
        assert_eq!(soa.indices, vec![0]);
    }
}
