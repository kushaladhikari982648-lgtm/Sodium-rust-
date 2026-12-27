//! A small hierarchical-Z reference implementation.
//!
//! Depth uses the conventional 0=near, 1=far ordering.  Parent tiles store
//! min/max child depth, so a query can reject an object only when it is behind
//! every sampled depth in a fully covered tile.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DepthTile {
    pub min: f32,
    pub max: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HiZLevel {
    pub width: u32,
    pub height: u32,
    pub tiles: Vec<DepthTile>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HiZBuffer {
    pub levels: Vec<HiZLevel>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HiZError {
    Empty,
    Dimensions,
    DepthLength,
    NonFinite,
}

impl HiZBuffer {
    pub fn new(width: u32, height: u32, depth: &[f32]) -> Result<Self, HiZError> {
        if width == 0 || height == 0 {
            return Err(HiZError::Empty);
        }
        let expected = (width as usize)
            .checked_mul(height as usize)
            .ok_or(HiZError::Dimensions)?;
        if depth.len() != expected {
            return Err(HiZError::DepthLength);
        }
        if depth.iter().any(|v| !v.is_finite() || !(0.0..=1.0).contains(v)) {
            return Err(HiZError::NonFinite);
        }
        let base = HiZLevel {
            width,
            height,
            tiles: depth.iter().map(|&value| DepthTile { min: value, max: value }).collect(),
        };
        let mut levels = vec![base];
        while levels.last().unwrap().width > 1 || levels.last().unwrap().height > 1 {
            let previous = levels.last().unwrap();
            let width = (previous.width + 1) / 2;
            let height = (previous.height + 1) / 2;
            let mut tiles = Vec::with_capacity(width as usize * height as usize);
            for y in 0..height {
                for x in 0..width {
                    let mut min = f32::INFINITY;
                    let mut max = f32::NEG_INFINITY;
                    for dy in 0..2 {
                        for dx in 0..2 {
                            let sx = x * 2 + dx;
                            let sy = y * 2 + dy;
                            if sx < previous.width && sy < previous.height {
                                let tile = previous.tiles[(sy * previous.width + sx) as usize];
                                min = min.min(tile.min);
                                max = max.max(tile.max);
                            }
                        }
                    }
                    tiles.push(DepthTile { min, max });
                }
            }
            levels.push(HiZLevel { width, height, tiles });
        }
        Ok(Self { levels })
    }

    /// Query a normalized rectangle `[u0, v0, u1, v1]`.  `object_near` is
    /// the nearest depth of the object.  The query is conservative when the
    /// rectangle is only partially covered by a tile.
    ///
    /// A tile is skipped only when its entire depth range is behind the
    /// object. A tile that might be visible is descended to its children;
    /// a visible leaf makes the whole query visible. Thus a near texel can
    /// never be hidden by a different, fully occluded tile.
    pub fn occluded(&self, rect: [f32; 4], object_near: f32) -> bool {
        if !object_near.is_finite() || !(0.0..=1.0).contains(&object_near)
            || rect.iter().any(|value| !value.is_finite())
        {
            return false;
        }
        let u0 = rect[0].clamp(0.0, 1.0);
        let v0 = rect[1].clamp(0.0, 1.0);
        let u1 = rect[2].clamp(0.0, 1.0);
        let v1 = rect[3].clamp(0.0, 1.0);
        if u1 <= u0 || v1 <= v0 || !self.levels_are_valid() {
            return false;
        }
        let rect = [u0, v0, u1, v1];
        let coarsest = self.levels.len() - 1;
        let level = &self.levels[coarsest];
        let mut saw_intersection = false;
        for y in 0..level.height {
            for x in 0..level.width {
                match self.visit(coarsest, x, y, rect, object_near) {
                    // `Some(true)` means at least one intersected leaf might
                    // be visible. `Some(false)` means this branch is hidden.
                    Some(true) => return false,
                    Some(false) => saw_intersection = true,
                    None => {}
                }
            }
        }
        saw_intersection
    }

    fn levels_are_valid(&self) -> bool {
        !self.levels.is_empty()
            && self.levels.iter().all(|level| {
                level.width > 0
                    && level.height > 0
                    && (level.width as usize)
                        .checked_mul(level.height as usize)
                        .is_some_and(|expected| expected == level.tiles.len())
            })
    }

    /// Return `None` for no intersection, `Some(false)` for a hidden branch,
    /// and `Some(true)` for a branch that may be visible.
    fn visit(
        &self,
        level_index: usize,
        x: u32,
        y: u32,
        rect: [f32; 4],
        object_near: f32,
    ) -> Option<bool> {
        let level = &self.levels[level_index];
        let [u0, v0, u1, v1] = rect;
        let tu0 = x as f32 / level.width as f32;
        let tv0 = y as f32 / level.height as f32;
        let tu1 = (x + 1) as f32 / level.width as f32;
        let tv1 = (y + 1) as f32 / level.height as f32;
        if tu0 >= u1 || tu1 <= u0 || tv0 >= v1 || tv1 <= v0 {
            return None;
        }
        let tile = level.tiles[(y * level.width + x) as usize];
        if object_near > tile.max {
            return Some(false);
        }
        if level_index == 0 {
            return Some(true);
        }
        let next = &self.levels[level_index - 1];
        let mut saw_hidden_branch = false;
        for dy in 0..2 {
            for dx in 0..2 {
                let sx = x * 2 + dx;
                let sy = y * 2 + dy;
                if sx >= next.width || sy >= next.height {
                    continue;
                }
                match self.visit(level_index - 1, sx, sy, rect, object_near) {
                    Some(true) => return Some(true),
                    Some(false) => saw_hidden_branch = true,
                    None => {}
                }
            }
        }
        // A non-empty parent rectangle always intersects a child. Keeping
        // this fallback conservative avoids culling if malformed levels are
        // constructed by a caller.
        saw_hidden_branch.then_some(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn object_behind_all_samples_is_occluded() {
        let hiz = HiZBuffer::new(2, 1, &[0.2, 0.4]).unwrap();
        assert!(hiz.occluded([0.0, 0.0, 1.0, 1.0], 0.5));
        assert!(!hiz.occluded([0.0, 0.0, 1.0, 1.0], 0.3));
    }

    #[test]
    fn partial_tile_does_not_over_cull() {
        let hiz = HiZBuffer::new(2, 2, &[0.1, 0.9, 0.1, 0.9]).unwrap();
        // The rectangle crosses both columns; the near 0.9 texels prevent a
        // whole-rectangle cull even though the left column is behind 0.5.
        assert!(!hiz.occluded([0.0, 0.0, 0.75, 1.0], 0.5));
        assert!(hiz.occluded([0.0, 0.0, 0.5, 1.0], 0.5));
    }
}
