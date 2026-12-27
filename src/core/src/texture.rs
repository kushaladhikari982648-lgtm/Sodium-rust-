//! Simple texture-atlas and texture-array allocation.

#[derive(Clone, Debug)]
pub struct TextureAtlas {
    pub width: u32,
    pub height: u32,
    pub padding: u32,
    x: u32,
    y: u32,
    row_height: u32,
}

impl TextureAtlas {
    pub fn new(width: u32, height: u32, padding: u32) -> Self {
        Self { width, height, padding, x: 0, y: 0, row_height: 0 }
    }

    /// Allocate a rectangle in atlas pixels.  The returned rectangle is
    /// `[x, y, width, height]` and does not include padding.
    pub fn alloc(&mut self, width: u32, height: u32) -> Option<[u32; 4]> {
        if width == 0 || height == 0 || width > self.width || height > self.height {
            return None;
        }
        let required_width = width.saturating_add(self.padding);
        let required_height = height.saturating_add(self.padding);
        if self.x.saturating_add(required_width) > self.width {
            self.x = 0;
            self.y = self.y.saturating_add(self.row_height);
            self.row_height = 0;
        }
        if self.y.saturating_add(required_height) > self.height {
            return None;
        }
        let result = [self.x, self.y, width, height];
        self.x = self.x.saturating_add(required_width);
        self.row_height = self.row_height.max(required_height);
        Some(result)
    }
}

#[derive(Clone, Debug, Default)]
pub struct TextureArray {
    next_layer: u32,
    pub maximum_layers: u32,
}

impl TextureArray {
    pub fn new(maximum_layers: u32) -> Self {
        Self { next_layer: 0, maximum_layers }
    }

    pub fn alloc_layer(&mut self) -> Option<u32> {
        if self.next_layer >= self.maximum_layers {
            return None;
        }
        let layer = self.next_layer;
        self.next_layer += 1;
        Some(layer)
    }

    pub fn used_layers(&self) -> u32 {
        self.next_layer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atlas_wraps_rows_and_respects_bounds() {
        let mut atlas = TextureAtlas::new(8, 4, 0);
        assert_eq!(atlas.alloc(4, 2), Some([0, 0, 4, 2]));
        assert_eq!(atlas.alloc(4, 2), Some([4, 0, 4, 2]));
        assert_eq!(atlas.alloc(4, 2), Some([0, 2, 4, 2]));
        assert_eq!(atlas.alloc(4, 2), Some([4, 2, 4, 2]));
        assert_eq!(atlas.alloc(4, 2), None);
    }

    #[test]
    fn array_layer_limit_is_enforced() {
        let mut array = TextureArray::new(1);
        assert_eq!(array.alloc_layer(), Some(0));
        assert_eq!(array.alloc_layer(), None);
    }
}
