//! CPU box-filter mipmaps for texture-atlas and texture-array backends.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub channels: u8,
    pub data: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MipmapError {
    Empty,
    InvalidDimensions,
    InvalidChannels,
    DataLength,
}

impl Image {
    pub fn new(width: u32, height: u32, channels: u8, data: Vec<u8>) -> Result<Self, MipmapError> {
        if width == 0 || height == 0 {
            return Err(MipmapError::Empty);
        }
        if !(1..=4).contains(&channels) {
            return Err(MipmapError::InvalidChannels);
        }
        let expected = width as usize * height as usize * channels as usize;
        if data.len() != expected {
            return Err(MipmapError::DataLength);
        }
        Ok(Self { width, height, channels, data })
    }

    pub fn mipmap(&self) -> Result<Self, MipmapError> {
        if self.width == 1 && self.height == 1 {
            return Err(MipmapError::InvalidDimensions);
        }
        let width = (self.width / 2).max(1);
        let height = (self.height / 2).max(1);
        let channels = self.channels as usize;
        let mut data = vec![0; width as usize * height as usize * channels];
        for y in 0..height as usize {
            for x in 0..width as usize {
                for channel in 0..channels {
                    let mut sum = 0u32;
                    let mut count = 0u32;
                    for dy in 0..2 {
                        for dx in 0..2 {
                            let sx = (x * 2 + dx).min(self.width as usize - 1);
                            let sy = (y * 2 + dy).min(self.height as usize - 1);
                            sum += u32::from(self.data[(sy * self.width as usize + sx) * channels + channel]);
                            count += 1;
                        }
                    }
                    data[(y * width as usize + x) * channels + channel] = (sum / count) as u8;
                }
            }
        }
        Self::new(width, height, self.channels, data)
    }
}

pub fn generate_mipmaps(image: &Image) -> Result<Vec<Image>, MipmapError> {
    let mut result = Vec::new();
    let mut current = image.clone();
    while current.width > 1 || current.height > 1 {
        current = current.mipmap()?;
        result.push(current.clone());
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn box_filter_averages_channels() {
        let image = Image::new(2, 2, 1, vec![0, 10, 20, 30]).unwrap();
        let small = image.mipmap().unwrap();
        assert_eq!(small.data, vec![15]);
    }

    #[test]
    fn odd_dimensions_clamp_at_edges() {
        let image = Image::new(3, 1, 1, vec![0, 10, 20]).unwrap();
        let small = image.mipmap().unwrap();
        assert_eq!(small.width, 1);
        assert_eq!(small.height, 1);
        assert_eq!(small.data, vec![5]);
    }
}
