//! Vertex formats and a single-integer compressed representation.
//!
//! `PackedVertex` is intentionally lossy for position and UV: it uses 10 bits
//! per local position axis, 8 bits per UV axis, 8 bits RGB332 colour, 8 bits
//! light, and two flag bits.  It fits in one u64 on both 32-bit and 64-bit
//! targets.  Use `Vertex` when full precision is required.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vertex {
    pub position: [f32; 3],
    pub uv: [f32; 2],
    pub color: u32,
    pub light: u16,
}

impl Vertex {
    pub const fn new(position: [f32; 3], uv: [f32; 2], color: u32, light: u16) -> Self {
        Self { position, uv, color, light }
    }

    pub fn pack(self) -> PackedVertex {
        PackedVertex::from_vertex(self)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PackedVertex(pub u64);

impl PackedVertex {
    const POSITION_MASK: u64 = 0x3ff;
    const UV_MASK: u64 = 0xff;

    pub fn from_vertex(vertex: Vertex) -> Self {
        let px = quantize(vertex.position[0], 10);
        let py = quantize(vertex.position[1], 10);
        let pz = quantize(vertex.position[2], 10);
        let u = quantize(vertex.uv[0], 8);
        let v = quantize(vertex.uv[1], 8);
        let rgb = rgb332(vertex.color);
        let light = (vertex.light & 0xff) as u64;
        let flags = if vertex.position.iter().chain(vertex.uv.iter()).all(|v| v.is_finite()) { 0 } else { 1 };
        let packed = px
            | (py << 10)
            | (pz << 20)
            | (u << 30)
            | (v << 38)
            | (rgb << 46)
            | (light << 54)
            | (flags << 62);
        Self(packed)
    }

    pub fn position(self) -> [f32; 3] {
        [
            unquantize(self.0 & Self::POSITION_MASK, 10),
            unquantize((self.0 >> 10) & Self::POSITION_MASK, 10),
            unquantize((self.0 >> 20) & Self::POSITION_MASK, 10),
        ]
    }

    pub fn uv(self) -> [f32; 2] {
        [
            unquantize((self.0 >> 30) & Self::UV_MASK, 8),
            unquantize((self.0 >> 38) & Self::UV_MASK, 8),
        ]
    }

    pub fn color(self) -> u32 {
        unrgb332(((self.0 >> 46) & 0xff) as u8)
    }

    pub fn light(self) -> u16 {
        ((self.0 >> 54) & 0xff) as u16
    }

    pub fn has_non_finite_source(self) -> bool {
        (self.0 >> 62) & 1 != 0
    }
}

fn quantize(value: f32, bits: u32) -> u64 {
    if !value.is_finite() {
        return 0;
    }
    let max = (1u64 << bits) - 1;
    (value.clamp(0.0, 1.0) * max as f32).round() as u64
}

fn unquantize(value: u64, bits: u32) -> f32 {
    value as f32 / ((1u64 << bits) - 1) as f32
}

fn rgb332(color: u32) -> u64 {
    let r = ((color >> 16) & 0xff) as u64;
    let g = ((color >> 8) & 0xff) as u64;
    let b = color & 0xff;
    ((r >> 5) << 5) | ((g >> 5) << 2) | (u64::from(b) >> 6)
}

fn unrgb332(color: u8) -> u32 {
    let r = ((color >> 5) & 7) as u32;
    let g = ((color >> 2) & 7) as u32;
    let b = (color & 3) as u32;
    (r * 255 / 7) << 16 | (g * 255 / 7) << 8 | b * 255 / 3
}

pub fn pack_vertices(vertices: &[Vertex]) -> Vec<u64> {
    vertices.iter().map(|vertex| vertex.pack().0).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_vertex_is_one_integer() {
        assert_eq!(std::mem::size_of::<PackedVertex>(), 8);
        let packed = Vertex::new([0.0, 0.5, 1.0], [0.25, 0.75], 0xff80_40, 0xab).pack();
        assert!((packed.position()[1] - 0.5).abs() < 0.01);
        assert_eq!(packed.light(), 0xab);
    }

    #[test]
    fn non_finite_values_are_flagged_without_panicking() {
        let packed = Vertex::new([f32::NAN, 0.0, 0.0], [0.0, 0.0], 0, 0).pack();
        assert!(packed.has_non_finite_source());
    }
}
