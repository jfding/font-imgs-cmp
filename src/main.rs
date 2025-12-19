mod api;
mod comparison;
mod summary;
mod unicode;

use anyhow::{Context, Result};
use clap::Parser;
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

    /// API base URL
    #[arg(long, default_value = "http://localhost:8080/font")]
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
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    println!("Starting font comparison:");
    println!("  Font 1: {}", args.font1);
    println!("  Font 2: {}", args.font2);
    println!("  API URL: {}", args.api_url);
    println!("  Output: {}", args.output);
    println!("  Concurrency: {}", args.concurrency);
    println!();

    // Initialize components
    let api_client = Arc::new(api::ApiClient::new(args.api_url.clone())?);
    let comparator = Arc::new(comparison::ImageComparator::new());
    let mut summary_builder = summary::SummaryBuilder::new(
        args.font1.clone(),
        args.font2.clone(),
        args.api_url.clone(),
    );

    // Create semaphore for concurrency control
    let semaphore = Arc::new(Semaphore::new(args.concurrency));
    let mut handles = Vec::new();

    // Collect all characters first
    let characters: Vec<char> = unicode::cjk_characters().collect();
    let total = characters.len();
    println!("Processing {} CJK characters...", total);

    // Process characters in parallel
    for (index, character) in characters.iter().enumerate() {
        let api_client = Arc::clone(&api_client);
        let comparator = Arc::clone(&comparator);
        let font1 = args.font1.clone();
        let font2 = args.font2.clone();
        let permit = semaphore.clone().acquire_owned().await?;
        let max_retries = args.max_retries;
        let character = *character; // Clone the character value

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
                    match comparator.compare_images(&img1_bytes, &img2_bytes) {
                        Ok(true) => Some((character, true)),
                        Ok(false) => Some((character, false)),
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
    let mut results: Vec<(usize, Option<(char, bool)>)> = Vec::new();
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
        if let Some((character, is_same)) = result {
            if is_same {
                summary_builder.add_same(character);
            } else {
                summary_builder.add_different(character);
            }
        }
    }

    // Generate and save summary
    let summary = summary_builder.build();
    
    println!("\nComparison complete!");
    println!("  Total characters: {}", summary.summary.total_characters);
    println!("  Same: {}", summary.summary.same);
    println!("  Different: {}", summary.summary.different);

    // Write JSON output
    let json = serde_json::to_string_pretty(&summary)
        .context("Failed to serialize summary to JSON")?;
    std::fs::write(&args.output, json)
        .context(format!("Failed to write output file: {}", args.output))?;

    println!("\nResults saved to: {}", args.output);

    Ok(())
}
