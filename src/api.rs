use anyhow::{Context, Result};
use reqwest::Client;
use std::time::Duration;

pub struct ApiClient {
    client: Client,
    base_url: String,
}

impl ApiClient {
    pub fn new(base_url: String) -> Result<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .context("Failed to create HTTP client")?;

        Ok(Self { client, base_url })
    }

    /// Fetches an image for a character with a specific font
    /// URL format: {base_url}?char={char}&font={font}
    pub async fn fetch_font_image(&self, character: char, font: &str) -> Result<Vec<u8>> {
        let url = format!("{}?char={}&font={}", self.base_url, character, font);
        
        let response = self
            .client
            .get(&url)
            .send()
            .await
            .context(format!("Failed to fetch image for character '{}' with font '{}'", character, font))?;

        if !response.status().is_success() {
            anyhow::bail!(
                "API returned error status {} for character '{}' with font '{}'",
                response.status(),
                character,
                font
            );
        }

        let bytes = response
            .bytes()
            .await
            .context("Failed to read response body")?;

        Ok(bytes.to_vec())
    }

    /// Fetches font image with retry logic
    pub async fn fetch_font_image_with_retry(
        &self,
        character: char,
        font: &str,
        max_retries: u32,
    ) -> Result<Vec<u8>> {
        let mut last_error = None;

        for attempt in 0..=max_retries {
            match self.fetch_font_image(character, font).await {
                Ok(bytes) => return Ok(bytes),
                Err(e) => {
                    last_error = Some(e);
                    if attempt < max_retries {
                        // Exponential backoff: wait 2^attempt seconds
                        let delay = Duration::from_secs(2_u64.pow(attempt));
                        tokio::time::sleep(delay).await;
                    }
                }
            }
        }

        Err(last_error.unwrap())
    }
}

