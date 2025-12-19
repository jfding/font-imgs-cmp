use anyhow::{Context, Result};
use img_hash::{HashAlg, HasherConfig};

pub struct ImageComparator {
    hasher_config: HasherConfig,
}

impl ImageComparator {
    pub fn new() -> Self {
        Self {
            hasher_config: HasherConfig::new().hash_alg(HashAlg::Gradient),
        }
    }

    /// Compares two images using perceptual hashing
    /// Returns true if images are the same (within threshold), false otherwise
    pub fn compare_images(&self, img1_bytes: &[u8], img2_bytes: &[u8]) -> Result<bool> {
        // Decode images using img_hash's image loader
        let img1 = img_hash::image::load_from_memory(img1_bytes)
            .context("Failed to decode first image")?;
        let img2 = img_hash::image::load_from_memory(img2_bytes)
            .context("Failed to decode second image")?;

        // Create hasher from config and calculate perceptual hashes
        let hasher = self.hasher_config.to_hasher();
        let hash1 = hasher.hash_image(&img1);
        let hash2 = hasher.hash_image(&img2);

        // Compare hashes (Hamming distance)
        // Images are considered the same if distance is 0 (exact match)
        // For perceptual hashing, we could use a threshold, but for font comparison
        // we want exact matches, so distance 0 means same
        let distance = hash1.dist(&hash2);
        
        Ok(distance == 0)
    }

    /// Compares two images with a configurable threshold
    /// Returns true if images are similar (distance <= threshold), false otherwise
    pub fn compare_images_with_threshold(
        &self,
        img1_bytes: &[u8],
        img2_bytes: &[u8],
        threshold: u32,
    ) -> Result<bool> {
        let img1 = img_hash::image::load_from_memory(img1_bytes)
            .context("Failed to decode first image")?;
        let img2 = img_hash::image::load_from_memory(img2_bytes)
            .context("Failed to decode second image")?;

        let hasher = self.hasher_config.to_hasher();
        let hash1 = hasher.hash_image(&img1);
        let hash2 = hasher.hash_image(&img2);

        let distance = hash1.dist(&hash2);
        
        Ok(distance <= threshold)
    }
}

impl Default for ImageComparator {
    fn default() -> Self {
        Self::new()
    }
}

