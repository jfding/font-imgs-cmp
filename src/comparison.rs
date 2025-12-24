use anyhow::{Context, Result};
use image::GenericImageView;
use imghash::{ImageHash, ImageHasher};
use imghash::average::AverageHasher;
use imghash::difference::DifferenceHasher;
use imghash::perceptual::PerceptualHasher;

/// Comparison method enum - supports both hash-based and metric-based methods
#[derive(Clone, Copy, Debug)]
pub enum ComparisonMethod {
    // Hash-based methods (backward compatible)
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
    // Metric-based methods (more accurate for font comparison)
    /// Structural Similarity Index (SSIM) - best for perceptual similarity
    /// Returns similarity score 0.0-1.0, higher is more similar
    /// Normalized to distance: (1.0 - ssim) * 10000
    Ssim,
    /// Mean Squared Error (MSE) - pixel-level comparison
    /// Returns error value, lower is more similar
    /// Normalized: mse * 100 (clamped to u32::MAX)
    Mse,
    /// Peak Signal-to-Noise Ratio (PSNR) - derived from MSE
    /// Returns dB value, higher is more similar
    /// Normalized: (100.0 - psnr).max(0.0) * 100
    Psnr,
}

/// Hash algorithm enum (kept for backward compatibility)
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

impl From<HashAlg> for ComparisonMethod {
    fn from(alg: HashAlg) -> Self {
        match alg {
            HashAlg::Mean => ComparisonMethod::Mean,
            HashAlg::Gradient => ComparisonMethod::Gradient,
            HashAlg::VertGradient => ComparisonMethod::VertGradient,
            HashAlg::DoubleGradient => ComparisonMethod::DoubleGradient,
            HashAlg::Blockhash => ComparisonMethod::Blockhash,
        }
    }
}

pub struct ImageComparator {
    method: ComparisonMethod,
}

impl ImageComparator {
    pub fn new(method: ComparisonMethod) -> Self {
        Self { method }
    }

    /// Create from HashAlg (backward compatibility)
    pub fn from_hash_alg(hash_alg: HashAlg) -> Self {
        Self::new(hash_alg.into())
    }

    /// Convert image bytes to image::DynamicImage
    /// Handles JPG and other formats by using the image crate
    fn load_image(&self, img_bytes: &[u8]) -> Result<image::DynamicImage> {
        let img = image::load_from_memory(img_bytes)
            .context("Failed to decode image from bytes")?;
        Ok(img)
    }

    /// Hash an image using the configured algorithm
    fn hash_image(&self, img: &image::DynamicImage) -> Result<ImageHash> {
        match self.method {
            ComparisonMethod::Mean | ComparisonMethod::Blockhash => {
                let hasher = AverageHasher::default();
                Ok(hasher.hash_from_img(img))
            }
            ComparisonMethod::Gradient | ComparisonMethod::VertGradient => {
                let hasher = DifferenceHasher::default();
                Ok(hasher.hash_from_img(img))
            }
            ComparisonMethod::DoubleGradient => {
                let hasher = PerceptualHasher::default();
                Ok(hasher.hash_from_img(img))
            }
            _ => unreachable!("Hash method called for non-hash comparison"),
        }
    }

    /// Calculate SSIM between two images
    /// SSIM (Structural Similarity Index) measures perceptual similarity
    /// Returns a value between 0.0 and 1.0, where 1.0 means identical
    fn calculate_ssim(&self, img1: &image::DynamicImage, img2: &image::DynamicImage) -> Result<f64> {
        // Get image dimensions
        let (w1, h1) = img1.dimensions();
        let (w2, h2) = img2.dimensions();

        // Resize images if they have different dimensions
        let (img1_resized, img2_resized) = if w1 != w2 || h1 != h2 {
            // Determine the target size - use the larger dimensions to preserve detail
            let target_width = w1.max(w2);
            let target_height = h1.max(h2);

            // Resize both images to the same dimensions
            let resized_img1 = img1.resize_exact(target_width, target_height, image::imageops::Lanczos3);
            let resized_img2 = img2.resize_exact(target_width, target_height, image::imageops::Lanczos3);

            (resized_img1, resized_img2)
        } else {
            // Images already have the same dimensions
            (img1.clone(), img2.clone())
        };

        // Convert to grayscale
        let img1_gray = img1_resized.to_luma8();
        let img2_gray = img2_resized.to_luma8();

        let (width, height) = img1_resized.dimensions();
        let width = width as usize;
        let height = height as usize;
        let n = (width * height) as f64;

        // Calculate means
        let mut mu1 = 0.0;
        let mut mu2 = 0.0;
        for y in 0..height {
            for x in 0..width {
                mu1 += img1_gray.get_pixel(x as u32, y as u32)[0] as f64;
                mu2 += img2_gray.get_pixel(x as u32, y as u32)[0] as f64;
            }
        }
        mu1 /= n;
        mu2 /= n;

        // Calculate variance and covariance
        let mut sigma1_sq = 0.0;
        let mut sigma2_sq = 0.0;
        let mut sigma12 = 0.0;

        for y in 0..height {
            for x in 0..width {
                let p1 = img1_gray.get_pixel(x as u32, y as u32)[0] as f64;
                let p2 = img2_gray.get_pixel(x as u32, y as u32)[0] as f64;
                let diff1 = p1 - mu1;
                let diff2 = p2 - mu2;
                sigma1_sq += diff1 * diff1;
                sigma2_sq += diff2 * diff2;
                sigma12 += diff1 * diff2;
            }
        }
        sigma1_sq /= n - 1.0;
        sigma2_sq /= n - 1.0;
        sigma12 /= n - 1.0;

        // SSIM constants
        let c1: f64 = (0.01_f64 * 255.0_f64).powi(2);
        let c2: f64 = (0.03_f64 * 255.0_f64).powi(2);

        // Calculate SSIM
        let numerator = (2.0 * mu1 * mu2 + c1) * (2.0 * sigma12 + c2);
        let denominator = (mu1 * mu1 + mu2 * mu2 + c1) * (sigma1_sq + sigma2_sq + c2);
        let ssim = numerator / denominator;

        Ok(ssim)
    }

    /// Calculate MSE between two images
    /// MSE (Mean Squared Error) measures pixel-level differences
    fn calculate_mse(&self, img1: &image::DynamicImage, img2: &image::DynamicImage) -> Result<f64> {
        // Get image dimensions
        let (w1, h1) = img1.dimensions();
        let (w2, h2) = img2.dimensions();

        // Resize images if they have different dimensions
        let (img1_resized, img2_resized) = if w1 != w2 || h1 != h2 {
            // Determine the target size - use the larger dimensions to preserve detail
            let target_width = w1.max(w2);
            let target_height = h1.max(h2);

            // Resize both images to the same dimensions
            let resized_img1 = img1.resize_exact(target_width, target_height, image::imageops::Lanczos3);
            let resized_img2 = img2.resize_exact(target_width, target_height, image::imageops::Lanczos3);

            (resized_img1, resized_img2)
        } else {
            // Images already have the same dimensions
            (img1.clone(), img2.clone())
        };

        // Convert to RGB
        let img1_rgb = img1_resized.to_rgb8();
        let img2_rgb = img2_resized.to_rgb8();

        let (width, height) = img1_resized.dimensions();
        let width = width as usize;
        let height = height as usize;
        let n = (width * height) as f64;

        // Calculate MSE manually
        let mut sum_squared_diff = 0.0;
        for y in 0..height {
            for x in 0..width {
                let p1 = img1_rgb.get_pixel(x as u32, y as u32);
                let p2 = img2_rgb.get_pixel(x as u32, y as u32);
                for channel in 0..3 {
                    let diff = p1[channel] as f64 - p2[channel] as f64;
                    sum_squared_diff += diff * diff;
                }
            }
        }

        let mse = sum_squared_diff / (n * 3.0); // 3 channels
        Ok(mse)
    }

    /// Calculate PSNR between two images
    /// PSNR (Peak Signal-to-Noise Ratio) is derived from MSE
    /// Returns dB value, typically 20-50 dB for similar images
    fn calculate_psnr(&self, img1: &image::DynamicImage, img2: &image::DynamicImage) -> Result<f64> {
        // Get image dimensions
        let (w1, h1) = img1.dimensions();
        let (w2, h2) = img2.dimensions();

        // Resize images if they have different dimensions
        let (img1_resized, img2_resized) = if w1 != w2 || h1 != h2 {
            // Determine the target size - use the larger dimensions to preserve detail
            let target_width = w1.max(w2);
            let target_height = h1.max(h2);

            // Resize both images to the same dimensions
            let resized_img1 = img1.resize_exact(target_width, target_height, image::imageops::Lanczos3);
            let resized_img2 = img2.resize_exact(target_width, target_height, image::imageops::Lanczos3);

            (resized_img1, resized_img2)
        } else {
            // Images already have the same dimensions
            (img1.clone(), img2.clone())
        };

        // Calculate MSE first
        let mse = self.calculate_mse(&img1_resized, &img2_resized)?;

        // PSNR = 20 * log10(MAX) - 10 * log10(MSE)
        // For 8-bit images, MAX = 255
        if mse == 0.0 {
            // Images are identical
            return Ok(f64::INFINITY);
        }

        let max_pixel_value: f64 = 255.0_f64;
        let psnr: f64 = 20.0_f64 * max_pixel_value.log10() - 10.0_f64 * mse.log10();
        Ok(psnr)
    }

    /// Compares two images and returns the distance value
    /// All methods are normalized to return a u32 where lower = more similar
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

        let distance = match self.method {
            // Hash-based methods
            ComparisonMethod::Mean
            | ComparisonMethod::Gradient
            | ComparisonMethod::VertGradient
            | ComparisonMethod::DoubleGradient
            | ComparisonMethod::Blockhash => {
                let hash1 = self.hash_image(&img1)?;
                let hash2 = self.hash_image(&img2)?;
                let dist = hash1.distance(&hash2)
                    .map_err(|e| anyhow::anyhow!("Failed to calculate distance: {}", e))?;
                dist as u32
            }
            // SSIM: 0.0-1.0, higher = more similar
            // Convert to distance: (1.0 - ssim) * 10000
            ComparisonMethod::Ssim => {
                let ssim = self.calculate_ssim(&img1, &img2)?;
                ((1.0 - ssim) * 10000.0) as u32
            }
            // MSE: 0+, lower = more similar
            // Scale by 100 to get reasonable values
            ComparisonMethod::Mse => {
                let mse = self.calculate_mse(&img1, &img2)?;
                (mse * 100.0).min(u32::MAX as f64) as u32
            }
            // PSNR: 0+, higher = more similar (typically 20-50 dB)
            // Convert to distance: (100.0 - psnr).max(0.0) * 100
            ComparisonMethod::Psnr => {
                let psnr = self.calculate_psnr(&img1, &img2)?;
                ((100.0 - psnr).max(0.0) * 100.0) as u32
            }
        };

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
        Self::new(ComparisonMethod::Blockhash)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ssim_different_sizes() {
        // Create two identical images with different sizes using the image crate
        let img1 = image::ImageBuffer::from_pixel(10, 10, image::Rgba([255u8, 0u8, 0u8, 255u8])); // 10x10 red
        let img2 = image::ImageBuffer::from_pixel(20, 20, image::Rgba([255u8, 0u8, 0u8, 255u8])); // 20x20 red

        // Save them to memory as PNG
        let mut img1_bytes = Vec::new();
        let mut cursor1 = std::io::Cursor::new(&mut img1_bytes);
        img1.write_to(&mut cursor1, image::ImageFormat::Png).unwrap();

        let mut img2_bytes = Vec::new();
        let mut cursor2 = std::io::Cursor::new(&mut img2_bytes);
        img2.write_to(&mut cursor2, image::ImageFormat::Png).unwrap();

        // Create comparator with SSIM
        let comparator = ImageComparator::new(ComparisonMethod::Ssim);

        // This should now work without error (previously would fail)
        let result = comparator.compare_images_distance(&img1_bytes, &img2_bytes);

        assert!(result.is_ok(), "SSIM comparison should work with different sized images");

        let distance = result.unwrap();
        // Since the images are identical in color, the distance should be low (0-10000 range, lower is more similar)
        println!("SSIM distance for same-color images: {}", distance);
        assert!(distance <= 5000, "Distance should be relatively low for similar images");
    }

    #[test]
    fn test_mse_different_sizes() {
        // Create two identical images with different sizes
        let img1 = image::ImageBuffer::from_pixel(10, 10, image::Rgba([255u8, 0u8, 0u8, 255u8])); // 10x10 red
        let img2 = image::ImageBuffer::from_pixel(20, 20, image::Rgba([255u8, 0u8, 0u8, 255u8])); // 20x20 red

        // Save them to memory as PNG
        let mut img1_bytes = Vec::new();
        let mut cursor1 = std::io::Cursor::new(&mut img1_bytes);
        img1.write_to(&mut cursor1, image::ImageFormat::Png).unwrap();

        let mut img2_bytes = Vec::new();
        let mut cursor2 = std::io::Cursor::new(&mut img2_bytes);
        img2.write_to(&mut cursor2, image::ImageFormat::Png).unwrap();

        // Create comparator with MSE
        let comparator = ImageComparator::new(ComparisonMethod::Mse);

        // This should now work without error (previously would fail)
        let result = comparator.compare_images_distance(&img1_bytes, &img2_bytes);

        assert!(result.is_ok(), "MSE comparison should work with different sized images");

        let distance = result.unwrap();
        // Since the images are identical in color, the distance should be low
        println!("MSE distance for same-color images: {}", distance);
        assert!(distance < 1000, "Distance should be low for similar images");
    }

    #[test]
    fn test_psnr_different_sizes() {
        // Create two identical images with different sizes
        let img1 = image::ImageBuffer::from_pixel(10, 10, image::Rgba([255u8, 0u8, 0u8, 255u8])); // 10x10 red
        let img2 = image::ImageBuffer::from_pixel(20, 20, image::Rgba([255u8, 0u8, 0u8, 255u8])); // 20x20 red

        // Save them to memory as PNG
        let mut img1_bytes = Vec::new();
        let mut cursor1 = std::io::Cursor::new(&mut img1_bytes);
        img1.write_to(&mut cursor1, image::ImageFormat::Png).unwrap();

        let mut img2_bytes = Vec::new();
        let mut cursor2 = std::io::Cursor::new(&mut img2_bytes);
        img2.write_to(&mut cursor2, image::ImageFormat::Png).unwrap();

        // Create comparator with PSNR
        let comparator = ImageComparator::new(ComparisonMethod::Psnr);

        // This should now work without error (previously would fail)
        let result = comparator.compare_images_distance(&img1_bytes, &img2_bytes);

        assert!(result.is_ok(), "PSNR comparison should work with different sized images");

        let distance = result.unwrap();
        // Since the images are identical in color, the distance should be low
        println!("PSNR distance for same-color images: {}", distance);
        assert!(distance < 1000, "Distance should be low for similar images");
    }

    #[test]
    fn test_comparison_same_size_still_works() {
        // Create two identical images with the same size
        let img1 = image::ImageBuffer::from_pixel(10, 10, image::Rgba([255u8, 0u8, 0u8, 255u8])); // 10x10 red
        let img2 = image::ImageBuffer::from_pixel(10, 10, image::Rgba([255u8, 0u8, 0u8, 255u8])); // 10x10 red

        // Save them to memory as PNG
        let mut img1_bytes = Vec::new();
        let mut cursor1 = std::io::Cursor::new(&mut img1_bytes);
        img1.write_to(&mut cursor1, image::ImageFormat::Png).unwrap();

        let mut img2_bytes = Vec::new();
        let mut cursor2 = std::io::Cursor::new(&mut img2_bytes);
        img2.write_to(&mut cursor2, image::ImageFormat::Png).unwrap();

        // Test all comparison methods
        let methods = [
            ComparisonMethod::Ssim,
            ComparisonMethod::Mse,
            ComparisonMethod::Psnr,
        ];

        for method in methods {
            let comparator = ImageComparator::new(method);
            let result = comparator.compare_images_distance(&img1_bytes, &img2_bytes);
            assert!(result.is_ok(), "Comparison should work for same sized images with {:?}", method);
        }
    }
}

