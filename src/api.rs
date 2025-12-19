use anyhow::{Context, Result};
use reqwest::Client;
use std::path::PathBuf;
use std::time::Duration;

pub struct ApiClient {
    client: Client,
    base_url: String,
    cache_dir: Option<PathBuf>,
}

impl ApiClient {
    pub fn new(base_url: String) -> Result<Self> {
        Self::with_cache(base_url, None)
    }

    pub fn with_cache(base_url: String, cache_dir: Option<PathBuf>) -> Result<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .context("Failed to create HTTP client")?;

        // Create cache directory if it's provided
        if let Some(ref cache_path) = cache_dir {
            std::fs::create_dir_all(cache_path)
                .context(format!("Failed to create cache directory: {:?}", cache_path))?;
        }

        Ok(Self {
            client,
            base_url,
            cache_dir,
        })
    }

    /// Get the cache file path for a character and font
    fn cache_path(&self, character: char, font: &str) -> Option<PathBuf> {
        self.cache_dir.as_ref().map(|cache_dir| {
            let unicode_code = character as u32;
            let unicode_hex = format!("{:X}", unicode_code);
            cache_dir.join(format!("{}-{}.jpg", unicode_hex, font))
        })
    }

    /// Load image from cache if it exists
    async fn load_from_cache(&self, character: char, font: &str) -> Result<Option<Vec<u8>>> {
        if let Some(cache_path) = self.cache_path(character, font) {
            match tokio::fs::read(&cache_path).await {
                Ok(bytes) => {
                    return Ok(Some(bytes));
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    return Ok(None);
                }
                Err(e) => {
                    return Err(e).context(format!(
                        "Failed to read cache file: {:?}",
                        cache_path
                    ));
                }
            }
        }
        Ok(None)
    }

    /// Save image to cache
    async fn save_to_cache(&self, character: char, font: &str, bytes: &[u8]) -> Result<()> {
        if let Some(cache_path) = self.cache_path(character, font) {
            tokio::fs::write(&cache_path, bytes)
                .await
                .context(format!("Failed to write cache file: {:?}", cache_path))?;
        }
        Ok(())
    }

    /// Fetches an image for a character with a specific font
    /// URL format supports placeholders: {font} and {unicode_code}
    /// Example: https://tool.tripitakas.net/static/img/fonts/{font}/{unicode_code}.jpg
    /// Or query parameters: {base_url}?char={char}&font={font}
    /// Checks cache first, then fetches from API if not cached
    pub async fn fetch_font_image(&self, character: char, font: &str) -> Result<Vec<u8>> {
        // Check cache first
        if let Some(cached_bytes) = self.load_from_cache(character, font).await? {
            return Ok(cached_bytes);
        }

        // Not in cache, fetch from API
        let unicode_code = character as u32;
        let unicode_hex = format!("{:X}", unicode_code);

        // Replace placeholders if they exist, otherwise use query parameter format
        let url = if self.base_url.contains("{font}") || self.base_url.contains("{unicode_code}") {
            self.base_url
                .replace("{font}", font)
                .replace("{unicode_code}", &unicode_hex)
        } else {
            // Fallback to query parameter format for backward compatibility
            format!("{}?char={}&font={}", self.base_url, character, font)
        };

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

        let bytes_vec = bytes.to_vec();

        // Save to cache
        self.save_to_cache(character, font, &bytes_vec).await?;

        Ok(bytes_vec)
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

