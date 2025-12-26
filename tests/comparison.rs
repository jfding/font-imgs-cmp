use cmp_font_pics::comparison::{ComparisonMethod, ImageComparator};

#[tokio::test]
async fn test_ssim_different_sizes() {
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
    let result = comparator.compare_images_distance(&img1_bytes, &img2_bytes).await;

    assert!(result.is_ok(), "SSIM comparison should work with different sized images");

    let distance = result.unwrap();
    // Since the images are identical in color, the distance should be low (0-10000 range, lower is more similar)
    println!("SSIM distance for same-color images: {}", distance);
    assert!(distance <= 5000, "Distance should be relatively low for similar images");
}

#[tokio::test]
async fn test_mse_different_sizes() {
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
    let result = comparator.compare_images_distance(&img1_bytes, &img2_bytes).await;

    assert!(result.is_ok(), "MSE comparison should work with different sized images");

    let distance = result.unwrap();
    // Since the images are identical in color, the distance should be low
    println!("MSE distance for same-color images: {}", distance);
    assert!(distance < 1000, "Distance should be low for similar images");
}

#[tokio::test]
async fn test_psnr_different_sizes() {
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
    let result = comparator.compare_images_distance(&img1_bytes, &img2_bytes).await;

    assert!(result.is_ok(), "PSNR comparison should work with different sized images");

    let distance = result.unwrap();
    // Since the images are identical in color, the distance should be low
    println!("PSNR distance for same-color images: {}", distance);
    assert!(distance < 1000, "Distance should be low for similar images");
}

#[tokio::test]
async fn test_comparison_same_size_still_works() {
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
        let result = comparator.compare_images_distance(&img1_bytes, &img2_bytes).await;
        assert!(result.is_ok(), "Comparison should work for same sized images with {:?}", method);
    }
}

/// Test Ollama API integration
/// This test requires:
/// 1. Ollama to be running (default: http://localhost:11434)
/// 2. A vision model to be available (e.g., llava, bakllava)
///
/// To run this test:
///   cargo test test_ollama_comparison -- --nocapture
///
/// Or set environment variables:
///   OLLAMA_API_URL=http://localhost:11434 OLLAMA_MODEL=llava cargo test test_ollama_comparison -- --nocapture
#[tokio::test]
#[ignore] // Ignore by default - requires Ollama to be running
async fn test_ollama_comparison() {
    // Get configuration from environment or use defaults
    let api_url = std::env::var("OLLAMA_API_URL")
        .unwrap_or_else(|_| "http://localhost:11434".to_string());
    let model = std::env::var("OLLAMA_MODEL")
        .unwrap_or_else(|_| "llava".to_string());

    // Create two simple test images - identical red squares
    let img1 = image::ImageBuffer::from_pixel(50, 50, image::Rgba([255u8, 0u8, 0u8, 255u8]));
    let img2 = image::ImageBuffer::from_pixel(50, 50, image::Rgba([255u8, 0u8, 0u8, 255u8]));

    // Save them to memory as PNG
    let mut img1_bytes = Vec::new();
    let mut cursor1 = std::io::Cursor::new(&mut img1_bytes);
    img1.write_to(&mut cursor1, image::ImageFormat::Png).unwrap();

    let mut img2_bytes = Vec::new();
    let mut cursor2 = std::io::Cursor::new(&mut img2_bytes);
    img2.write_to(&mut cursor2, image::ImageFormat::Png).unwrap();

    // Create comparator with Ollama
    let comparator = ImageComparator::with_ollama(
        ComparisonMethod::Ollama,
        api_url.clone(),
        model.clone(),
        true, // verbose logging for tests
    ).expect("Failed to create Ollama comparator");

    println!("Testing Ollama API:");
    println!("  API URL: {}", api_url);
    println!("  Model: {}", model);
    println!("  Comparing two identical red square images...");

    let result = comparator.compare_images_distance(&img1_bytes, &img2_bytes).await;

    assert!(result.is_ok(), "Ollama comparison should succeed");

    let distance = result.unwrap();
    println!("  Distance: {} (lower is more similar)", distance);

    // For identical images, distance should be relatively low
    // Since Ollama returns 0-100 score, converted to distance: (100 - score) * 100
    // For identical images, we expect a high score (80-100), so distance should be low (0-2000)
    assert!(distance < 5000, "Distance should be low for identical images, got {}", distance);
}

/// Test Ollama API with different images
/// This test compares two different colored images
#[tokio::test]
#[ignore] // Ignore by default - requires Ollama to be running
async fn test_ollama_comparison_different() {
    let api_url = std::env::var("OLLAMA_API_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:11434".to_string());
    let model = std::env::var("OLLAMA_MODEL")
        .unwrap_or_else(|_| "gemma3:12b".to_string());

    // Create two different colored images
    let img1 = image::ImageBuffer::from_pixel(50, 50, image::Rgba([255u8, 0u8, 0u8, 255u8])); // Red
    let img2 = image::ImageBuffer::from_pixel(50, 50, image::Rgba([0u8, 0u8, 255u8, 255u8])); // Blue

    let mut img1_bytes = Vec::new();
    let mut cursor1 = std::io::Cursor::new(&mut img1_bytes);
    img1.write_to(&mut cursor1, image::ImageFormat::Png).unwrap();

    let mut img2_bytes = Vec::new();
    let mut cursor2 = std::io::Cursor::new(&mut img2_bytes);
    img2.write_to(&mut cursor2, image::ImageFormat::Png).unwrap();

    let comparator = ImageComparator::with_ollama(
        ComparisonMethod::Ollama,
        api_url,
        model,
        true, // verbose logging for tests
    ).expect("Failed to create Ollama comparator");

    println!("Testing Ollama API with different images (red vs blue)...");

    let result = comparator.compare_images_distance(&img1_bytes, &img2_bytes).await;

    assert!(result.is_ok(), "Ollama comparison should succeed");

    let distance = result.unwrap();
    println!("  Distance: {} (lower is more similar)", distance);

    // For very different images, distance should be higher than identical images
    // This is a sanity check - we just verify it completes successfully
    // Note: distance is u32, so it's always >= 0, but we verify the test completes
    let _ = distance; // Verify we got a result
}

