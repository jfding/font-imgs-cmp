use anyhow::{Context, Result};
use clap::Parser;
use imghash::{ImageHash, ImageHasher};
use imghash::average::AverageHasher;
use imghash::difference::DifferenceHasher;
use imghash::perceptual::PerceptualHasher;
use std::path::PathBuf;

/// Hash algorithm enum that maps old algorithm names to imghash equivalents
#[derive(Clone, Copy, Debug)]
enum HashAlg {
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

    // Compute hashes for all images
    let mut image_hashes: Vec<(PathBuf, ImageHash)> = Vec::new();
    
    for image_path in &args.images {
        // Load image using the image crate (supports JPEG and other formats)
        let img = image::open(image_path)
            .with_context(|| format!("Failed to open/decode image: {}", image_path.display()))?;
        
        // Hash image using the selected algorithm
        let hash = match hash_alg {
            HashAlg::Mean | HashAlg::Blockhash => {
                let hasher = AverageHasher::default();
                hasher.hash_from_img(&img)
            }
            HashAlg::Gradient | HashAlg::VertGradient => {
                let hasher = DifferenceHasher::default();
                hasher.hash_from_img(&img)
            }
            HashAlg::DoubleGradient => {
                let hasher = PerceptualHasher::default();
                hasher.hash_from_img(&img)
            }
        };
        
        image_hashes.push((image_path.clone(), hash));
    }

    // Print hash strings
    println!("Hash strings:");
    for (path, hash) in &image_hashes {
        let hash_str = hash.encode();
        println!("  {}: {}", path.display(), hash_str);
    }

    // Print distances between all pairs
    if image_hashes.len() > 1 {
        println!("\nDistances between image pairs:");
        for i in 0..image_hashes.len() {
            for j in (i + 1)..image_hashes.len() {
                match image_hashes[i].1.distance(&image_hashes[j].1) {
                    Ok(distance) => {
                        println!(
                            "  {} <-> {}: {}",
                            image_hashes[i].0.display(),
                            image_hashes[j].0.display(),
                            distance
                        );
                    }
                    Err(e) => {
                        eprintln!(
                            "  {} <-> {}: Error calculating distance: {}",
                            image_hashes[i].0.display(),
                            image_hashes[j].0.display(),
                            e
                        );
                    }
                }
            }
        }
    }

    Ok(())
}
