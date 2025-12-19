use anyhow::{Context, Result};
use clap::Parser;
use img_hash::{HashAlg, HasherConfig, ImageHash};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "hash-image")]
#[command(about = "Print hash strings and distances of input images")]
struct Args {
    /// Image file paths
    #[arg(required = true)]
    images: Vec<PathBuf>,

    /// Hash algorithm to use
    /// Options: mean, gradient, vert-gradient, double-gradient, blockhash
    #[arg(long, default_value = "mean")]
    algorithm: String,
}

fn main() -> Result<()> {
    let args = Args::parse();

    // Parse hash algorithm
    let hash_alg = match args.algorithm.to_lowercase().as_str() {
        "mean" => HashAlg::Mean,
        "gradient" => HashAlg::Gradient,
        "vert-gradient" | "vertgradient" => HashAlg::VertGradient,
        "double-gradient" | "doublegradient" => HashAlg::DoubleGradient,
        "blockhash" => HashAlg::Blockhash,
        _ => anyhow::bail!("Unknown hash algorithm: {}. Use: mean, gradient, vert-gradient, double-gradient, or blockhash", args.algorithm),
    };

    let hasher_config = HasherConfig::new().hash_alg(hash_alg);
    let hasher = hasher_config.to_hasher();

    // Compute hashes for all images
    let mut image_hashes: Vec<(PathBuf, ImageHash<_>)> = Vec::new();
    
    for image_path in &args.images {
        // Load image using the image crate (supports JPEG and other formats)
        let img = image::open(image_path)
            .with_context(|| format!("Failed to open/decode image: {}", image_path.display()))?;
        
        // Convert to RGB8 format that img_hash can work with
        let rgb_img = img.to_rgb8();
        
        // Convert image::RgbImage to img_hash::image::ImageBuffer
        let (width, height) = rgb_img.dimensions();
        let img_hash_buffer = img_hash::image::ImageBuffer::<img_hash::image::Rgb<u8>, _>::from_raw(
            width,
            height,
            rgb_img.into_raw(),
        )
        .with_context(|| format!("Failed to convert image to img_hash format: {}", image_path.display()))?;
        
        let hash = hasher.hash_image(&img_hash_buffer);
        image_hashes.push((image_path.clone(), hash));
    }

    // Print hash strings
    println!("Hash strings:");
    for (path, hash) in &image_hashes {
        let hash_str = hash.to_base64();
        println!("  {}: {}", path.display(), hash_str);
    }

    // Print distances between all pairs
    if image_hashes.len() > 1 {
        println!("\nDistances between image pairs:");
        for i in 0..image_hashes.len() {
            for j in (i + 1)..image_hashes.len() {
                let distance = image_hashes[i].1.dist(&image_hashes[j].1);
                println!(
                    "  {} <-> {}: {}",
                    image_hashes[i].0.display(),
                    image_hashes[j].0.display(),
                    distance
                );
            }
        }
    }

    Ok(())
}
