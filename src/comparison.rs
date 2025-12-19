use anyhow::{Context, Result};
use img_hash::{HashAlg, HasherConfig};

pub struct ImageComparator {
    hasher_config: HasherConfig,
}

impl ImageComparator {
    pub fn new(hash_alg: HashAlg) -> Self {
        Self {
            hasher_config: HasherConfig::new().hash_alg(hash_alg),
        }
    }

    /// Convert image bytes to img_hash format
    /// Handles JPG and other formats by using the image crate first
    fn convert_to_img_hash_format(&self, img_bytes: &[u8]) -> Result<img_hash::image::ImageBuffer<img_hash::image::Rgb<u8>, Vec<u8>>> {
        // Load image using the image crate (supports JPEG and other formats)
        let img = image::load_from_memory(img_bytes)
            .context("Failed to decode image from bytes")?;

        // Convert to RGB8 format that img_hash can work with
        let rgb_img = img.to_rgb8();

        // Convert image::RgbImage to img_hash::image::ImageBuffer
        let (width, height) = rgb_img.dimensions();
        let img_hash_buffer = img_hash::image::ImageBuffer::<img_hash::image::Rgb<u8>, _>::from_raw(
            width,
            height,
            rgb_img.into_raw(),
        )
        .context("Failed to convert image to img_hash format")?;

        Ok(img_hash_buffer)
    }

    /// Compares two images and returns the distance value
    pub fn compare_images_distance(
        &self,
        img1_bytes: &[u8],
        img2_bytes: &[u8],
    ) -> Result<u32> {
        // Decode and convert images to img_hash format
        let img1 = self.convert_to_img_hash_format(img1_bytes)
            .context("Failed to decode first image")?;
        let img2 = self.convert_to_img_hash_format(img2_bytes)
            .context("Failed to decode second image")?;

        let hasher = self.hasher_config.to_hasher();
        let hash1 = hasher.hash_image(&img1);
        let hash2 = hasher.hash_image(&img2);

        let distance = hash1.dist(&hash2);

        Ok(distance)
    }

    /// Compares two images with a configurable threshold
    /// Returns true if images are similar (distance <= threshold), false otherwise
    pub fn compare_images_with_threshold(
        &self,
        img1_bytes: &[u8],
        img2_bytes: &[u8],
        threshold: u32,
    ) -> Result<bool> {
        let distance = self.compare_images_distance(img1_bytes, img2_bytes)?;
        Ok(distance <= threshold)
    }
}

impl Default for ImageComparator {
    fn default() -> Self {
        Self::new(HashAlg::Blockhash)
    }
}

