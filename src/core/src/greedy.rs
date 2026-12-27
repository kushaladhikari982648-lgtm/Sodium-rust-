//! Bitmask-assisted greedy meshing for 16×16×16 voxel sections.
//!
//! Faces are culled against opaque neighbours before merging.  A face can only
//! merge with another face on the same slice, with the same normal, block,
//! light, tint, and orientation.  Thus merging never changes lighting or UVs.

pub const SECTION_SIZE: usize = 16;
pub const SECTION_VOLUME: usize = SECTION_SIZE * SECTION_SIZE * SECTION_SIZE;
const SLICE_CELLS: usize = SECTION_SIZE * SECTION_SIZE;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Voxel {
    pub id: u16,
    pub light: u16,
    pub tint: u32,
    pub opaque: bool,
}

impl Voxel {
    pub const fn new(id: u16, light: u16, tint: u32, opaque: bool) -> Self {
        Self { id, light, tint, opaque }
    }

    pub const fn air() -> Self {
        Self { id: 0, light: 0, tint: 0, opaque: false }
    }

    pub const fn solid(id: u16) -> Self {
        Self { id, light: 0, tint: 0xffff_ffff, opaque: true }
    }

    pub const fn is_air(self) -> bool {
        self.id == 0
    }
}

impl Default for Voxel {
    fn default() -> Self {
        Self::air()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoxelSection {
    pub blocks: Vec<Voxel>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectionError {
    WrongSize,
}

impl VoxelSection {
    pub fn new(blocks: Vec<Voxel>) -> Result<Self, SectionError> {
        if blocks.len() != SECTION_VOLUME {
            return Err(SectionError::WrongSize);
        }
        Ok(Self { blocks })
    }

    pub fn filled(voxel: Voxel) -> Self {
        Self { blocks: vec![voxel; SECTION_VOLUME] }
    }

    pub fn empty() -> Self {
        Self::filled(Voxel::air())
    }

    #[inline]
    fn get(&self, position: [i32; 3]) -> Option<Voxel> {
        if position.iter().any(|v| *v < 0 || *v >= SECTION_SIZE as i32) {
            return None;
        }
        let index = (position[0] as usize * SECTION_SIZE + position[1] as usize) * SECTION_SIZE
            + position[2] as usize;
        self.blocks.get(index).copied()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FaceKey {
    pub id: u16,
    pub light: u16,
    pub tint: u32,
    pub axis: u8,
    pub direction: i8,
}

impl FaceKey {
    fn from_voxel(voxel: Voxel, axis: u8, direction: i8) -> Self {
        Self { id: voxel.id, light: voxel.light, tint: voxel.tint, axis, direction }
    }
}

/// Four words are enough for one 16×16 slice.  Empty cells are zero bits;
/// merged cells are cleared as rectangles are emitted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FaceMask {
    words: [u64; 4],
}

impl FaceMask {
    pub const fn from_words(words: [u64; 4]) -> Self {
        Self { words }
    }

    pub const fn words(&self) -> &[u64; 4] {
        &self.words
    }

    pub fn set(&mut self, index: usize) -> bool {
        if index >= SLICE_CELLS {
            return false;
        }
        self.words[index / 64] |= 1u64 << (index % 64);
        true
    }

    pub fn clear(&mut self, index: usize) -> bool {
        if index >= SLICE_CELLS {
            return false;
        }
        self.words[index / 64] &= !(1u64 << (index % 64));
        true
    }

    pub fn get(&self, index: usize) -> bool {
        index < SLICE_CELLS && (self.words[index / 64] & (1u64 << (index % 64))) != 0
    }

    pub fn is_empty(&self) -> bool {
        self.words.iter().all(|word| *word == 0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
}

impl Rect {
    pub fn area(self) -> usize {
        self.width * self.height
    }
}

/// Merge the set bits of a binary mask into maximal rectangles.  This is the
/// binary-greedy primitive used by the keyed mesher and useful for masks.
pub fn binary_greedy(mask: &FaceMask, width: usize, height: usize) -> Vec<Rect> {
    if width == 0 || height == 0 || width > SECTION_SIZE || height > SECTION_SIZE
        || width * height > SLICE_CELLS
    {
        return Vec::new();
    }
    let mut merged = FaceMask::default();
    let mut result = Vec::new();
    for y in 0..height {
        for x in 0..width {
            let index = y * SECTION_SIZE + x;
            if !mask.get(index) || merged.get(index) {
                continue;
            }
            let mut rect_width = 1;
            while x + rect_width < width {
                let next = y * SECTION_SIZE + x + rect_width;
                if !mask.get(next) || merged.get(next) {
                    break;
                }
                rect_width += 1;
            }
            let mut rect_height = 1;
            'rows: while y + rect_height < height {
                for dx in 0..rect_width {
                    let next = (y + rect_height) * SECTION_SIZE + x + dx;
                    if !mask.get(next) || merged.get(next) {
                        break 'rows;
                    }
                }
                rect_height += 1;
            }
            for dy in 0..rect_height {
                for dx in 0..rect_width {
                    merged.set((y + dy) * SECTION_SIZE + x + dx);
                }
            }
            result.push(Rect { x, y, width: rect_width, height: rect_height });
        }
    }
    result
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Quad {
    pub key: FaceKey,
    /// Minimum block coordinate of the source cell.  The normal coordinate
    /// selects the face plane; `plane_coordinate` accounts for direction.
    pub origin: [i32; 3],
    pub axis: u8,
    pub direction: i8,
    pub width: u32,
    pub height: u32,
}

impl Quad {
    pub fn area(self) -> usize {
        self.width as usize * self.height as usize
    }

    pub fn plane_coordinate(self) -> i32 {
        self.origin[self.axis as usize] + if self.direction > 0 { 1 } else { 0 }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mesh {
    pub quads: Vec<Quad>,
    pub source_faces: usize,
    /// Number of source faces eliminated by merging (area - one quad per rectangle).
    pub merged_faces: usize,
}

impl Mesh {
    pub fn quad_count(&self) -> usize {
        self.quads.len()
    }

    pub fn represented_faces(&self) -> usize {
        self.quads.iter().map(|quad| quad.area()).sum()
    }
}

#[derive(Clone, Copy)]
struct KeyedRect {
    rect: Rect,
    key: FaceKey,
}

fn merge_keyed(keys: &[Option<FaceKey>; SLICE_CELLS], mask: &FaceMask) -> Vec<KeyedRect> {
    let mut merged = FaceMask::default();
    let mut result = Vec::new();
    for y in 0..SECTION_SIZE {
        for x in 0..SECTION_SIZE {
            let index = y * SECTION_SIZE + x;
            let Some(key) = keys[index] else { continue };
            if !mask.get(index) || merged.get(index) {
                continue;
            }
            let mut width = 1;
            while x + width < SECTION_SIZE {
                let next = y * SECTION_SIZE + x + width;
                if keys[next] != Some(key) || merged.get(next) {
                    break;
                }
                width += 1;
            }
            let mut height = 1;
            'rows: while y + height < SECTION_SIZE {
                for dx in 0..width {
                    let next = (y + height) * SECTION_SIZE + x + dx;
                    if keys[next] != Some(key) || merged.get(next) {
                        break 'rows;
                    }
                }
                height += 1;
            }
            for dy in 0..height {
                for dx in 0..width {
                    merged.set((y + dy) * SECTION_SIZE + x + dx);
                }
            }
            result.push(KeyedRect { rect: Rect { x, y, width, height }, key });
        }
    }
    result
}

fn should_draw(current: Voxel, neighbour: Voxel) -> bool {
    if current.is_air() {
        return false;
    }
    if neighbour.is_air() {
        return true;
    }
    if neighbour.opaque {
        return false;
    }
    if current.opaque {
        return true;
    }
    // Internal faces of the same transparent block are not needed.  Faces
    // between different transparent blocks remain visible on both sides.
    neighbour.id != current.id
}

fn voxel_at<F>(section: &VoxelSection, position: [i32; 3], outside: &mut F) -> Voxel
where
    F: FnMut([i32; 3]) -> Voxel,
{
    section.get(position).unwrap_or_else(|| outside(position))
}

/// Mesh a section.  `outside` supplies voxels just beyond the section border;
/// return `Voxel::air()` when the neighbouring chunk is not loaded.  The
/// caller should use a conservative neighbour provider when streaming chunks.
pub fn mesh_section<F>(section: &VoxelSection, mut outside: F) -> Result<Mesh, SectionError>
where
    F: FnMut([i32; 3]) -> Voxel,
{
    if section.blocks.len() != SECTION_VOLUME {
        return Err(SectionError::WrongSize);
    }
    let mut mesh = Mesh::default();
    for axis in 0..3u8 {
        for direction in [-1i8, 1i8] {
            for slice in 0..SECTION_SIZE as i32 {
                let mut keys = [None; SLICE_CELLS];
                let mut mask = FaceMask::default();
                for v in 0..SECTION_SIZE as i32 {
                    for u in 0..SECTION_SIZE as i32 {
                        let position = match axis {
                            0 => [slice, v, u],
                            1 => [u, slice, v],
                            _ => [u, v, slice],
                        };
                        let current = voxel_at(section, position, &mut outside);
                        let mut neighbour_position = position;
                        neighbour_position[axis as usize] += direction as i32;
                        let neighbour = voxel_at(section, neighbour_position, &mut outside);
                        if !should_draw(current, neighbour) {
                            continue;
                        }
                        let index = v as usize * SECTION_SIZE + u as usize;
                        let key = FaceKey::from_voxel(current, axis, direction);
                        keys[index] = Some(key);
                        mask.set(index);
                        mesh.source_faces += 1;
                    }
                }
                if mask.is_empty() {
                    continue;
                }
                for item in merge_keyed(&keys, &mask) {
                    let Rect { x, y, width, height } = item.rect;
                    let (u, v) = (x as i32, y as i32);
                    let origin = match axis {
                        0 => [slice, v, u],
                        1 => [u, slice, v],
                        _ => [u, v, slice],
                    };
                    mesh.quads.push(Quad {
                        key: item.key,
                        origin,
                        axis,
                        direction,
                        width: width as u32,
                        height: height as u32,
                    });
                }
            }
        }
    }
    let represented = mesh.represented_faces();
    mesh.merged_faces = represented.saturating_sub(mesh.quads.len());
    Ok(mesh)
}

pub fn mesh_section_with_air(section: &VoxelSection) -> Result<Mesh, SectionError> {
    mesh_section(section, |_| Voxel::air())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn section_with(positions: &[[i32; 3]], voxel: Voxel) -> VoxelSection {
        let mut section = VoxelSection::empty();
        for &position in positions {
            let index = (position[0] as usize * SECTION_SIZE + position[1] as usize) * SECTION_SIZE
                + position[2] as usize;
            section.blocks[index] = voxel;
        }
        section
    }

    #[test]
    fn one_voxel_has_six_faces() {
        let section = section_with(&[[1, 2, 3]], Voxel::solid(1));
        let mesh = mesh_section_with_air(&section).unwrap();
        assert_eq!(mesh.source_faces, 6);
        assert_eq!(mesh.quad_count(), 6);
        assert_eq!(mesh.merged_faces, 0);
    }

    #[test]
    fn adjacent_opaque_faces_are_culled_and_coplanar_faces_merge() {
        let section = section_with(&[[0, 0, 0], [1, 0, 0]], Voxel::solid(1));
        let mesh = mesh_section_with_air(&section).unwrap();
        assert_eq!(mesh.source_faces, 10);
        assert_eq!(mesh.quad_count(), 6);
        assert_eq!(mesh.merged_faces, 4);
        assert!(mesh.quads.iter().any(|quad| quad.axis == 1 && quad.width == 2));
    }

    #[test]
    fn flat_two_by_two_top_is_one_quad() {
        let section = section_with(&[[0, 0, 0], [1, 0, 0], [0, 0, 1], [1, 0, 1]], Voxel::solid(1));
        let mesh = mesh_section_with_air(&section).unwrap();
        let top = mesh.quads.iter().find(|quad| quad.axis == 1 && quad.direction == 1).unwrap();
        assert_eq!(top.area(), 4);
        assert_eq!(top.width, 2);
        assert_eq!(top.height, 2);
    }

    #[test]
    fn different_light_prevents_merging() {
        let mut section = section_with(&[[0, 0, 0], [1, 0, 0]], Voxel::solid(1));
        section.blocks[(1 * SECTION_SIZE) * SECTION_SIZE] = Voxel::new(1, 1, 0xffff_ffff, true);
        let mesh = mesh_section_with_air(&section).unwrap();
        let top_count = mesh.quads.iter().filter(|quad| quad.axis == 1 && quad.direction == 1).count();
        assert_eq!(top_count, 2);
    }

    #[test]
    fn binary_mask_merges_a_full_row() {
        let mut mask = FaceMask::default();
        for x in 0..4 {
            mask.set(x);
        }
        let rectangles = binary_greedy(&mask, 4, 1);
        assert_eq!(rectangles, vec![Rect { x: 0, y: 0, width: 4, height: 1 }]);
    }

    #[test]
    fn wrong_section_size_is_rejected() {
        assert_eq!(VoxelSection::new(vec![Voxel::air(); 2]), Err(SectionError::WrongSize));
    }
}
