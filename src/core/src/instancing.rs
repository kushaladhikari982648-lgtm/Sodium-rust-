//! CPU preparation for GPU instancing.  Submission is backend-specific.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModelInstance {
    /// Row-major 3×4 transform, matching Horizon's model-instance wire layout.
    pub transform: [f32; 12],
    pub tint: u32,
    pub light: u16,
}

impl Default for ModelInstance {
    fn default() -> Self {
        Self { transform: [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0], tint: 0xffff_ffff, light: 0 }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct InstanceBatch {
    pub transforms: Vec<[f32; 12]>,
    pub tints: Vec<u32>,
    pub lights: Vec<u16>,
}

impl InstanceBatch {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self { transforms: Vec::with_capacity(capacity), tints: Vec::with_capacity(capacity), lights: Vec::with_capacity(capacity) }
    }

    pub fn push(&mut self, instance: ModelInstance) {
        self.transforms.push(instance.transform);
        self.tints.push(instance.tint);
        self.lights.push(instance.light);
    }

    pub fn len(&self) -> usize {
        self.transforms.len()
    }

    pub fn is_empty(&self) -> bool {
        self.transforms.is_empty()
    }

    pub fn clear(&mut self) {
        self.transforms.clear();
        self.tints.clear();
        self.lights.clear();
    }
}

pub trait InstanceRenderer {
    fn draw(&mut self, batch: &InstanceBatch);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instance_columns_stay_aligned() {
        let mut batch = InstanceBatch::new();
        batch.push(ModelInstance::default());
        batch.push(ModelInstance::default());
        assert_eq!(batch.len(), 2);
        assert_eq!(batch.tints.len(), 2);
        assert_eq!(batch.lights.len(), 2);
    }
}
