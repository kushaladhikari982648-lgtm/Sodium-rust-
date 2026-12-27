//! Backend-neutral GPU capability and submission types.
//!
//! These traits do not issue GPU commands.  A native renderer implements them
//! with its actual API; the Peak WebAssembly mod cannot do that.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GpuCapabilities {
    pub instancing: bool,
    pub indirect_draw: bool,
    pub bindless_textures: bool,
    pub compute_shaders: bool,
    pub persistent_buffers: bool,
}

pub trait ExtensionQuery {
    fn has_extension(&self, name: &str) -> bool;
}

impl GpuCapabilities {
    pub fn query<Q: ExtensionQuery>(query: &Q) -> Self {
        Self {
            instancing: query.has_extension("instancing"),
            indirect_draw: query.has_extension("indirect_draw"),
            bindless_textures: query.has_extension("bindless_textures"),
            compute_shaders: query.has_extension("compute_shaders"),
            persistent_buffers: query.has_extension("persistent_buffers"),
        }
    }
}

pub trait ModCompatibilityQuery {
    fn supports(&self, capability: &str) -> bool;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndirectDraw {
    pub index_count: u32,
    pub instance_count: u32,
    pub first_index: u32,
    pub base_vertex: i32,
    pub first_instance: u32,
}

/// Remove empty draws while preserving submission order.
pub fn compact_indirect(draws: &[IndirectDraw]) -> Vec<IndirectDraw> {
    draws.iter().copied().filter(|draw| draw.index_count > 0 && draw.instance_count > 0).collect()
}

pub trait ComputeCulling {
    /// Implementations may use a compute shader or a CPU fallback.
    fn cull(&self, bounds: &[[f32; 6]], visible: &mut Vec<u32>);
}

pub trait BindlessTextureQuery {
    fn texture_handle(&self, atlas: &str, layer: u32) -> Option<u64>;
}

pub trait PersistentMappedBuffer {
    fn len(&self) -> usize;
    fn as_slice(&self) -> &[u8];
    fn as_mut_slice(&mut self) -> &mut [u8];
    fn flush(&mut self) -> bool;
}

pub trait DepthPrepass {
    fn begin(&mut self);
    fn draw_opaque(&mut self);
    fn resolve(&mut self);
    fn end(&mut self);
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Query;
    impl ExtensionQuery for Query {
        fn has_extension(&self, name: &str) -> bool {
            name == "indirect_draw" || name == "compute_shaders"
        }
    }

    #[test]
    fn capabilities_come_from_the_backend() {
        let capabilities = GpuCapabilities::query(&Query);
        assert!(capabilities.indirect_draw);
        assert!(capabilities.compute_shaders);
        assert!(!capabilities.bindless_textures);
    }

    #[test]
    fn empty_indirect_draws_are_removed() {
        let draws = [IndirectDraw { index_count: 0, instance_count: 1, ..Default::default() }, IndirectDraw { index_count: 6, instance_count: 2, ..Default::default() }];
        assert_eq!(compact_indirect(&draws).len(), 1);
    }
}
