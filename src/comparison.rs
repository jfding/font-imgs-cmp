use anyhow::{Context, Result};
use imghash::{ImageHash, ImageHasher};
use imghash::average::AverageHasher;
use imghash::difference::DifferenceHasher;
use imghash::perceptual::PerceptualHasher;

/// Hash algorithm enum that maps old algorithm names to imghash equivalents
#[derive(Clone, Copy, Debug)]
pub enum HashAlg {
    /// Mean hash - maps to Average hash
    Mean,
    /// Gradient hash - maps to Difference hash
    Gradient,
    /// Vertical gradient hash - maps to Difference hash
    VertGradient,
    /// Double gradient hash - maps to Perceptual hash
    DoubleGradient,
    /// Blockhash - maps to Average hash (no direct equivalent)
    Blockhash,
}

pub struct ImageComparator {
    hash_alg: HashAlg,
}

impl ImageComparator {
    pub fn new(hash_alg: HashAlg) -> Self {
        Self { hash_alg }
    }

    /// Convert image bytes to image::DynamicImage
    /// Handles JPG and other formats by using the image crate
    fn load_image(&self, img_bytes: &[u8]) -> Result<image::DynamicImage> {
        // Load image using the image crate (supports JPEG and other formats)
        let img = image::load_from_memory(img_bytes)
            .context("Failed to decode image from bytes")?;
        Ok(img)
    }

    /// Hash an image using the configured algorithm
    fn hash_image(&self, img: &image::DynamicImage) -> Result<ImageHash> {
        match self.hash_alg {
            HashAlg::Mean | HashAlg::Blockhash => {
                let hasher = AverageHasher::default();
                Ok(hasher.hash_from_img(img))
            }
            HashAlg::Gradient | HashAlg::VertGradient => {
                let hasher = DifferenceHasher::default();
                Ok(hasher.hash_from_img(img))
            }
            HashAlg::DoubleGradient => {
                let hasher = PerceptualHasher::default();
                Ok(hasher.hash_from_img(img))
            }
        }
    }

    /// Compares two images and returns the distance value
    pub fn compare_images_distance(
        &self,
        img1_bytes: &[u8],
        img2_bytes: &[u8],
    ) -> Result<u32> {
        // Decode images
        let img1 = self.load_image(img1_bytes)
            .context("Failed to decode first image")?;
        let img2 = self.load_image(img2_bytes)
            .context("Failed to decode second image")?;

        let hash1 = self.hash_image(&img1)?;
        let hash2 = self.hash_image(&img2)?;

        let distance = hash1.distance(&hash2)
            .map_err(|e| anyhow::anyhow!("Failed to calculate distance: {}", e))?;

        // Convert usize to u32 (distance should be small enough)
        Ok(distance as u32)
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

