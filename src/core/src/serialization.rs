//! Bounded binary serialization for chunk meshes.

use crate::greedy::{FaceKey, Mesh, Quad};

const MAGIC: &[u8; 4] = b"SODM";
const VERSION: u16 = 1;
const HEADER_LEN: usize = 20;
const QUAD_LEN: usize = 30;
const MAX_QUADS: usize = 262_144;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecodeError {
    Truncated,
    Magic,
    Version,
    Count,
    TrailingBytes,
}

fn put_u16(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_le_bytes());
}
fn put_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}
fn put_i32(out: &mut Vec<u8>, value: i32) {
    out.extend_from_slice(&value.to_le_bytes());
}

pub fn encode_mesh(mesh: &Mesh) -> Vec<u8> {
    let mut out = Vec::with_capacity(HEADER_LEN + mesh.quads.len() * QUAD_LEN);
    out.extend_from_slice(MAGIC);
    put_u16(&mut out, VERSION);
    put_u16(&mut out, 0);
    put_u32(&mut out, mesh.quads.len() as u32);
    put_u32(&mut out, mesh.source_faces as u32);
    put_u32(&mut out, mesh.merged_faces as u32);
    for quad in &mesh.quads {
        put_u16(&mut out, quad.key.id);
        put_u16(&mut out, quad.key.light);
        put_u32(&mut out, quad.key.tint);
        out.push(quad.key.axis);
        out.push(quad.key.direction as u8);
        for value in quad.origin {
            put_i32(&mut out, value);
        }
        put_u32(&mut out, quad.width);
        put_u32(&mut out, quad.height);
        // Keep the explicit axis/direction in the key and in the quad in sync.
        debug_assert_eq!(quad.axis, quad.key.axis);
        debug_assert_eq!(quad.direction, quad.key.direction);
    }
    out
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, count: usize) -> Result<&'a [u8], DecodeError> {
        let end = self.at.checked_add(count).ok_or(DecodeError::Truncated)?;
        let result = self.bytes.get(self.at..end).ok_or(DecodeError::Truncated)?;
        self.at = end;
        Ok(result)
    }
    fn u8(&mut self) -> Result<u8, DecodeError> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, DecodeError> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn u32(&mut self) -> Result<u32, DecodeError> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn i32(&mut self) -> Result<i32, DecodeError> {
        Ok(i32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
}

pub fn decode_mesh(bytes: &[u8]) -> Result<Mesh, DecodeError> {
    if bytes.len() < HEADER_LEN {
        return Err(DecodeError::Truncated);
    }
    let mut reader = Reader { bytes, at: 0 };
    if reader.take(4)? != MAGIC {
        return Err(DecodeError::Magic);
    }
    if reader.u16()? != VERSION || reader.u16()? != 0 {
        return Err(DecodeError::Version);
    }
    let count = reader.u32()? as usize;
    let source_faces = reader.u32()? as usize;
    let merged_faces = reader.u32()? as usize;
    if count > MAX_QUADS {
        return Err(DecodeError::Count);
    }
    let expected = HEADER_LEN.checked_add(count.checked_mul(QUAD_LEN).ok_or(DecodeError::Count)?).ok_or(DecodeError::Count)?;
    if bytes.len() < expected {
        return Err(DecodeError::Truncated);
    }
    if bytes.len() > expected {
        return Err(DecodeError::TrailingBytes);
    }
    let mut quads = Vec::with_capacity(count);
    for _ in 0..count {
        let id = reader.u16()?;
        let light = reader.u16()?;
        let tint = reader.u32()?;
        let axis = reader.u8()?;
        let direction = reader.u8()? as i8;
        if axis > 2 || !(-1..=1).contains(&direction) || direction == 0 {
            return Err(DecodeError::Count);
        }
        let origin = [reader.i32()?, reader.i32()?, reader.i32()?];
        let width = reader.u32()?;
        let height = reader.u32()?;
        if width == 0 || height == 0 || width > 16 || height > 16 {
            return Err(DecodeError::Count);
        }
        quads.push(Quad {
            key: FaceKey { id, light, tint, axis, direction },
            origin,
            axis,
            direction,
            width,
            height,
        });
    }
    Ok(Mesh { quads, source_faces, merged_faces })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::greedy::{mesh_section_with_air, Voxel, VoxelSection};

    #[test]
    fn mesh_binary_round_trip() {
        let mut section = VoxelSection::empty();
        section.blocks[0] = Voxel::solid(1);
        let mesh = mesh_section_with_air(&section).unwrap();
        let bytes = encode_mesh(&mesh);
        assert_eq!(decode_mesh(&bytes).unwrap(), mesh);
    }

    #[test]
    fn truncated_input_is_rejected() {
        let mut section = VoxelSection::empty();
        section.blocks[0] = Voxel::solid(1);
        let bytes = encode_mesh(&mesh_section_with_air(&section).unwrap());
        assert_eq!(decode_mesh(&bytes[..bytes.len() - 1]), Err(DecodeError::Truncated));
    }
}
