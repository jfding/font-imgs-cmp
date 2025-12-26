mod api;
mod comparison;
mod html_generator;
mod summary;
mod unicode;

use anyhow::{Context, Result};
use clap::Parser;
use comparison::ComparisonMethod;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Semaphore;

#[derive(Parser, Debug)]
#[command(name = "cmp-font-pics")]
#[command(about = "Compare Chinese font renderings from an API service")]
struct Args {
    /// First font name
    #[arg(long)]
    font1: String,

    /// Second font name
    #[arg(long)]
    font2: String,

    /// threadhold value
    #[arg(long, default_value_t = 10)]
    threshold: u32,

    /// API base URL
    #[arg(long, default_value = "https://tool.tripitakas.net/static/img/fonts/{font}/{unicode_code}.jpg")]
    api_url: String,

    /// Output JSON file path
    #[arg(long, default_value = "comparison_result.json")]
    output: String,

    /// Maximum number of concurrent requests
    #[arg(long, default_value_t = 10)]
    concurrency: usize,

    /// Maximum retries for failed requests
    #[arg(long, default_value_t = 3)]
    max_retries: u32,

    /// Unicode value(s) for character comparison
    /// If provided, only specified characters will be compared instead of all CJK characters
    /// Supports: single value, comma-separated values, ranges, or combinations
    /// Example: --unicode 1234 or --unicode 1234,5679 or --unicode 1234-5678 or --unicode 1235-5678,1112
    /// Also supports hex: --unicode U+4E00 or --unicode 0x4E00 or --unicode 4E00
    #[arg(long)]
    unicode: Option<String>,

    /// Cache directory to save fetched images
    /// Images are saved with pattern: {unicode_code_point}-{font}.jpg
    /// If not provided, images are not cached
    #[arg(long)]
    cache_dir: Option<String>,

    /// Output directory for static website
    /// If provided, generates an HTML website with comparison results and images
    #[arg(long)]
    website_dir: Option<String>,

    /// Hash algorithm to use for image comparison
    /// Options: mean, gradient, vert-gradient, double-gradient, blockhash, ssim, mse, psnr, or ollama
    #[arg(long, default_value = "blockhash")]
    hash_alg: String,

    /// Ollama API URL (required when using ollama method)
    /// Default: http://127.0.0.1:11434
    #[arg(long, default_value = "http://127.0.0.1:11434")]
    ollama_api_url: String,

    /// Ollama model name (required when using ollama method)
    /// Examples: llava, bakllava, llava:13b
    #[arg(long, default_value = "gemma3:12b")]
    ollama_model: Option<String>,

    /// Enable verbose logging for Ollama API calls
    /// When enabled, logs all request/response details to stderr
    #[arg(long)]
    ollama_verbose: bool,
}

/// Parse a single unicode value string into a u32 code point
/// Supports formats: "U+4E00", "0x4E00", "4E00", or decimal "19968"
fn parse_unicode_value(s: &str) -> Result<u32> {
    let s = s.trim();

    // Handle U+ prefix
    if s.starts_with("U+") || s.starts_with("u+") {
        let hex_str = &s[2..];
        u32::from_str_radix(hex_str, 16)
            .context(format!("Invalid hex unicode value: {}", s))
    }
    // Handle 0x prefix
    else if s.starts_with("0x") || s.starts_with("0X") {
        u32::from_str_radix(&s[2..], 16)
            .context(format!("Invalid hex unicode value: {}", s))
    }
    // Try hex first (if contains A-F), then decimal
    else if s.chars().any(|c| matches!(c, 'A'..='F' | 'a'..='f')) {
        u32::from_str_radix(s, 16)
            .context(format!("Invalid hex unicode value: {}", s))
    }
    // Try decimal
    else {
        s.parse::<u32>()
            .context(format!("Invalid unicode value: {} (must be hex or decimal)", s))
    }
}

/// Parse a unicode string that may contain ranges and comma-separated values
/// Supports formats:
///   - Single value: "1234", "U+4E00", "0x4E00"
///   - Multiple values: "1234,5679"
///   - Range: "1234-5678"
///   - Combination: "1235-5678,1112"
/// Returns a vector of code points
fn parse_unicode_range(s: &str) -> Result<Vec<u32>> {
    let mut code_points = Vec::new();

    // Split by comma to handle multiple values/ranges
    for part in s.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }

        // Check if it's a range (contains '-')
        if part.contains('-') {
            let parts: Vec<&str> = part.split('-').collect();
            if parts.len() != 2 {
                anyhow::bail!("Invalid range format: {} (expected 'start-end')", part);
            }

            let start = parse_unicode_value(parts[0].trim())
                .context(format!("Invalid start value in range: {}", part))?;
            let end = parse_unicode_value(parts[1].trim())
                .context(format!("Invalid end value in range: {}", part))?;

            if start > end {
                anyhow::bail!("Invalid range: start ({}) must be <= end ({})", start, end);
            }

            // Add all code points in the range
            for code_point in start..=end {
                code_points.push(code_point);
            }
        } else {
            // Single value
            let code_point = parse_unicode_value(part)
                .context(format!("Failed to parse unicode value: {}", part))?;
            code_points.push(code_point);
        }
    }

    // Remove duplicates and sort
    code_points.sort();
    code_points.dedup();

    Ok(code_points)
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    // Parse comparison method
    let comparison_method = match args.hash_alg.to_lowercase().as_str() {
        // Hash-based methods (backward compatible)
        "mean" => ComparisonMethod::Mean,
        "gradient" => ComparisonMethod::Gradient,
        "vert-gradient" | "vertgradient" => ComparisonMethod::VertGradient,
        "double-gradient" | "doublegradient" => ComparisonMethod::DoubleGradient,
        "blockhash" => ComparisonMethod::Blockhash,
        // Metric-based methods (recommended for font comparison)
        "ssim" => ComparisonMethod::Ssim,
        "mse" => ComparisonMethod::Mse,
        "psnr" => ComparisonMethod::Psnr,
        // AI-based methods
        "ollama" => ComparisonMethod::Ollama,
        _ => anyhow::bail!(
            "Unknown comparison method: {}. Use: mean, gradient, vert-gradient, double-gradient, blockhash, ssim, mse, psnr, or ollama",
            args.hash_alg
        ),
    };

    // Validate Ollama configuration if using Ollama method
    if matches!(comparison_method, ComparisonMethod::Ollama) {
        if args.ollama_model.is_none() {
            anyhow::bail!(
                "Ollama model is required when using ollama method. Use --ollama-model <model_name>"
            );
        }
    }

    println!("Starting font comparison:");
    println!("  Font 1: {}", args.font1);
    println!("  Font 2: {}", args.font2);
    println!("  Threshold: {}", args.threshold);
    println!("  Hash algorithm: {}", args.hash_alg);
    println!("  API URL: {}", args.api_url);
    println!("  Output: {}", args.output);
    println!("  Concurrency: {}", args.concurrency);
    if let Some(ref cache_dir) = args.cache_dir {
        println!("  Cache directory: {}", cache_dir);
    }
    println!();

    // Initialize components
    let cache_dir = args.cache_dir.as_ref().map(|s| PathBuf::from(s));
    let api_client = Arc::new(api::ApiClient::with_cache(args.api_url.clone(), cache_dir)?);

    // Create comparator with appropriate configuration
    let comparator = if matches!(comparison_method, ComparisonMethod::Ollama) {
        let model = args.ollama_model.as_ref()
            .ok_or_else(|| anyhow::anyhow!("Ollama model not specified"))?;
        Arc::new(comparison::ImageComparator::with_ollama(
            comparison_method,
            args.ollama_api_url.clone(),
            model.clone(),
            args.ollama_verbose,
        )?)
    } else {
        Arc::new(comparison::ImageComparator::new(comparison_method))
    };
    let mut summary_builder = summary::SummaryBuilder::new(
        args.font1.clone(),
        args.font2.clone(),
        args.api_url.clone(),
    );

    // Create semaphore for concurrency control
    let semaphore = Arc::new(Semaphore::new(args.concurrency));
    let mut handles = Vec::new();

    // Collect characters based on whether unicode argument is provided
    let is_custom_unicode_mode = args.unicode.is_some();
    let characters: Vec<char> = if let Some(ref unicode_str) = args.unicode {
        // Custom unicode mode - parse the unicode string (can be single value, range, or comma-separated)
        let code_points = parse_unicode_range(unicode_str)
            .context("Failed to parse unicode value")?;

        let mut chars = Vec::new();
        let mut invalid_points = Vec::new();

        for code_point in code_points {
            match char::from_u32(code_point) {
                Some(ch) => chars.push(ch),
                None => invalid_points.push(code_point),
            }
        }

        if !invalid_points.is_empty() {
            eprintln!("Warning: {} invalid unicode code point(s) ignored: {:?}",
                     invalid_points.len(), invalid_points);
        }

        if chars.is_empty() {
            anyhow::bail!("No valid characters found in unicode specification: {}", unicode_str);
        }

        println!("Custom unicode mode: {} character(s) specified", chars.len());
        if chars.len() <= 10 {
            let char_list: Vec<String> = chars.iter()
                .map(|ch| format!("{} (U+{:04X})", ch, *ch as u32))
                .collect();
            let char_list_str = char_list.join(", ");
            println!("  Characters: {}", char_list_str);
        } else {
            let first_few: Vec<String> = chars.iter().take(5)
                .map(|ch| format!("{} (U+{:04X})", ch, *ch as u32))
                .collect();
            let first_few_str = first_few.join(", ");
            println!("  First few: {} ... ({} total)", first_few_str, chars.len());
        }

        chars
    } else {
        // All CJK characters mode
        unicode::cjk_characters().collect()
    };
    let total = characters.len();
    if !is_custom_unicode_mode {
        println!("Processing {} CJK characters...", total);
    }

    // Process characters in parallel
    for (index, character) in characters.iter().enumerate() {
        let api_client = Arc::clone(&api_client);
        let comparator = Arc::clone(&comparator);
        let font1 = args.font1.clone();
        let font2 = args.font2.clone();
        let permit = semaphore.clone().acquire_owned().await?;
        let max_retries = args.max_retries;
        let threshold = args.threshold;
        let character = *character; // Clone the character value

        // print the character and the unicode value
        println!("Processing character: {} (U+{:04X})", character, character as u32);

        let handle = tokio::spawn(async move {
            let _permit = permit; // Hold permit until task completes

            // Fetch both images
            let img1_result = api_client
                .fetch_font_image_with_retry(character, &font1, max_retries)
                .await;
            let img2_result = api_client
                .fetch_font_image_with_retry(character, &font2, max_retries)
                .await;

            match (img1_result, img2_result) {
                (Ok(img1_bytes), Ok(img2_bytes)) => {
                    match comparator.compare_images_distance(&img1_bytes, &img2_bytes).await {
                        Ok(distance) => {
                            let is_same = distance <= threshold;
                            Some((character, is_same, Some(distance)))
                        }
                        Err(e) => {
                            eprintln!(
                                "Warning: Failed to compare images for character '{}': {}",
                                character, e
                            );
                            None
                        }
                    }
                }
                _ => {
                    eprintln!(
                        "Warning: Failed to fetch images for character '{}'",
                        character
                    );
                    None
                }
            }
        });

        handles.push((index, handle));

        // Log progress every 100 characters
        if (index + 1) % 100 == 0 {
            println!("Queued {} characters...", index + 1);
        }
    }

    println!("All characters queued. Processing...");

    // Collect results
    let mut results: Vec<(usize, Option<(char, bool, Option<u32>)>)> = Vec::new();
    for (index, handle) in handles {
        match handle.await {
            Ok(result) => results.push((index, result)),
            Err(e) => {
                eprintln!("Warning: Task failed: {}", e);
                results.push((index, None));
            }
        }

        // Log progress
        if results.len() % 100 == 0 {
            println!("Processed {}/{} characters...", results.len(), total);
        }
    }

    // Sort results by index to maintain order
    results.sort_by_key(|(index, _)| *index);

    // Build summary
    for (_, result) in results {
        if let Some((character, is_same, distance)) = result {
            if is_same {
                summary_builder.add_same(character, distance);
            } else {
                summary_builder.add_different(character, distance);
            }
        }
    }

    // Generate and save summary
    let summary = summary_builder.build(Some(args.threshold));

    println!("\nComparison complete!");
    println!("  Total characters: {}", summary.summary.total_characters);
    println!("  Same: {}", summary.summary.same);
    println!("  Different: {}", summary.summary.different);

    // Determine JSON output path
    // If website_dir is provided, save JSON in the hash algorithm subdirectory
    // Otherwise, use the specified output path
    let json_output_path = if let Some(ref website_dir) = args.website_dir {
        // Normalize hash algorithm name to directory-safe name (same as html_generator)
        let hash_alg_name = args.hash_alg.to_lowercase()
            .replace("_", "-")
            .replace(" ", "-");
        let hash_alg_dir = PathBuf::from(website_dir).join(&hash_alg_name);
        std::fs::create_dir_all(&hash_alg_dir)
            .context(format!("Failed to create output directory: {:?}", hash_alg_dir))?;
        hash_alg_dir.join("comparison_result.json")
    } else {
        PathBuf::from(&args.output)
    };

    // Write JSON output
    let json = serde_json::to_string_pretty(&summary)
        .context("Failed to serialize summary to JSON")?;
    std::fs::write(&json_output_path, json)
        .context(format!("Failed to write output file: {:?}", json_output_path))?;

    println!("\nResults saved to: {}", json_output_path.display());

    // Generate website if requested
    if let Some(ref website_dir) = args.website_dir {
        println!("\nGenerating static website...");
        let cache_dir = args.cache_dir.as_ref().map(|s| PathBuf::from(s));
        let html_gen = html_generator::HtmlGenerator::new(
            PathBuf::from(website_dir),
            &args.hash_alg,
            cache_dir,
        );
        html_gen.generate(&summary)
            .context("Failed to generate website")?;
        println!("Website generated at: {}", website_dir);
        println!("  Hash algorithm report: {}/{}/index.html", website_dir, args.hash_alg.to_lowercase().replace("_", "-").replace(" ", "-"));
        println!("  Top-level index: {}/index.html", website_dir);
    }

    Ok(())
}
