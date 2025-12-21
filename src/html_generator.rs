use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use std::fs;
use serde::{Deserialize, Serialize};
use crate::summary::ComparisonSummary;

pub struct HtmlGenerator {
    base_output_dir: PathBuf,
    hash_alg_dir: PathBuf,
    cache_dir: Option<PathBuf>,
    hash_alg_name: String,
}

impl HtmlGenerator {
    pub fn new(base_output_dir: PathBuf, hash_alg: &str, cache_dir: Option<PathBuf>) -> Self {
        // Normalize hash algorithm name to directory-safe name
        let hash_alg_name = normalize_hash_alg_name(hash_alg);
        let hash_alg_dir = base_output_dir.join(&hash_alg_name);

        Self {
            base_output_dir,
            hash_alg_dir,
            cache_dir,
            hash_alg_name,
        }
    }

    /// Generate the static website from comparison summary
    pub fn generate(&self, summary: &ComparisonSummary) -> Result<()> {
        // Create hash algorithm subdirectory
        fs::create_dir_all(&self.hash_alg_dir)
            .context(format!("Failed to create output directory: {:?}", self.hash_alg_dir))?;

        // Create images subdirectory
        let images_dir = self.hash_alg_dir.join("images");
        fs::create_dir_all(&images_dir)
            .context(format!("Failed to create images directory: {:?}", images_dir))?;

        // Copy images from cache to website directory
        if let Some(ref cache_dir) = self.cache_dir {
            self.copy_images(cache_dir, &images_dir, &summary)?;
        }

        // Copy assets directory to output
        self.copy_assets()?;

        // Generate HTML for this hash algorithm
        let html = self.generate_html(summary)?;
        let html_path = self.hash_alg_dir.join("index.html");
        fs::write(&html_path, html)
            .context(format!("Failed to write HTML file: {:?}", html_path))?;

        // Update top-level index.html
        self.update_top_level_index(summary)?;

        Ok(())
    }

    /// Update or create the top-level index.html that lists all hash algorithm reports
    fn update_top_level_index(&self, summary: &ComparisonSummary) -> Result<()> {
        // Ensure base directory exists
        fs::create_dir_all(&self.base_output_dir)
            .context(format!("Failed to create base output directory: {:?}", self.base_output_dir))?;

        // Read existing reports from JSON metadata file
        let metadata_path = self.base_output_dir.join("reports.json");
        let mut existing_reports: Vec<ReportInfo> = if metadata_path.exists() {
            if let Ok(content) = fs::read_to_string(&metadata_path) {
                serde_json::from_str(&content).unwrap_or_default()
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        };

        // Add or update current report
        let report_info = ReportInfo {
            hash_alg: self.hash_alg_name.clone(),
            font1: summary.metadata.font1.clone(),
            font2: summary.metadata.font2.clone(),
            timestamp: summary.metadata.timestamp.clone(),
            total: summary.summary.total_characters,
            same: summary.summary.same,
            different: summary.summary.different,
        };

        // Remove existing entry for this hash algorithm if it exists
        existing_reports.retain(|r| r.hash_alg != self.hash_alg_name);
        existing_reports.push(report_info);

        // Sort by hash algorithm name
        existing_reports.sort_by(|a, b| a.hash_alg.cmp(&b.hash_alg));

        // Save updated metadata
        let metadata_json = serde_json::to_string_pretty(&existing_reports)
            .context("Failed to serialize reports metadata")?;
        fs::write(&metadata_path, metadata_json)
            .context(format!("Failed to write reports metadata: {:?}", metadata_path))?;

        // Generate top-level index HTML
        let index_path = self.base_output_dir.join("index.html");
        let html = self.generate_top_level_index(&existing_reports);
        fs::write(&index_path, html)
            .context(format!("Failed to write top-level index: {:?}", index_path))?;

        Ok(())
    }

    /// Generate top-level index HTML
    fn generate_top_level_index(&self, reports: &[ReportInfo]) -> String {
        let reports_html: String = reports.iter()
            .map(|report| {
                format!(
                    r#"
                    <div class="report-card">
                        <div class="report-header">
                            <h3>{}</h3>
                            <div class="report-meta">
                                <span class="report-fonts">{} vs {}</span>
                                <span class="report-date">{}</span>
                            </div>
                        </div>
                        <div class="report-stats">
                            <div class="report-stat">
                                <span class="stat-value">{}</span>
                                <span class="stat-label">Total</span>
                            </div>
                            <div class="report-stat">
                                <span class="stat-value" style="color: #28a745;">{}</span>
                                <span class="stat-label">Same</span>
                            </div>
                            <div class="report-stat">
                                <span class="stat-value" style="color: #dc3545;">{}</span>
                                <span class="stat-label">Different</span>
                            </div>
                        </div>
                        <a href="{}/index.html" class="report-link">View Report →</a>
                    </div>"#,
                    html_escape(&report.hash_alg),
                    html_escape(&report.font1),
                    html_escape(&report.font2),
                    html_escape(&report.timestamp),
                    report.total,
                    report.same,
                    report.different,
                    html_escape(&report.hash_alg),
                )
            })
            .collect();

        format!(r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Font Comparison Reports</title>
    <style>
        * {{
            margin: 0;
            padding: 0;
            box-sizing: border-box;
        }}

        body {{
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            min-height: 100vh;
            padding: 20px;
            color: #333;
        }}

        .container {{
            max-width: 1200px;
            margin: 0 auto;
            background: white;
            border-radius: 12px;
            box-shadow: 0 20px 60px rgba(0, 0, 0, 0.3);
            overflow: hidden;
        }}

        .header {{
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            color: white;
            padding: 40px;
            text-align: center;
        }}

        .header h1 {{
            font-size: 2.5em;
            margin-bottom: 10px;
            font-weight: 700;
        }}

        .header .subtitle {{
            font-size: 1.2em;
            opacity: 0.9;
        }}

        .content {{
            padding: 40px;
        }}

        .reports-grid {{
            display: grid;
            grid-template-columns: repeat(auto-fill, minmax(350px, 1fr));
            gap: 25px;
        }}

        .report-card {{
            background: #f8f9fa;
            border-radius: 8px;
            padding: 25px;
            box-shadow: 0 2px 10px rgba(0, 0, 0, 0.1);
            transition: transform 0.2s, box-shadow 0.2s;
        }}

        .report-card:hover {{
            transform: translateY(-5px);
            box-shadow: 0 4px 20px rgba(0, 0, 0, 0.15);
        }}

        .report-header {{
            margin-bottom: 20px;
        }}

        .report-header h3 {{
            font-size: 1.5em;
            color: #333;
            margin-bottom: 10px;
            text-transform: capitalize;
        }}

        .report-meta {{
            display: flex;
            justify-content: space-between;
            font-size: 0.9em;
            color: #666;
        }}

        .report-stats {{
            display: grid;
            grid-template-columns: repeat(3, 1fr);
            gap: 15px;
            margin-bottom: 20px;
        }}

        .report-stat {{
            text-align: center;
            background: white;
            padding: 15px;
            border-radius: 6px;
        }}

        .report-stat .stat-value {{
            display: block;
            font-size: 1.8em;
            font-weight: 700;
            color: #667eea;
            margin-bottom: 5px;
        }}

        .report-stat .stat-label {{
            font-size: 0.75em;
            color: #666;
            text-transform: uppercase;
            letter-spacing: 1px;
        }}

        .report-link {{
            display: block;
            text-align: center;
            padding: 12px;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            color: white;
            text-decoration: none;
            border-radius: 6px;
            font-weight: 600;
            transition: opacity 0.2s;
        }}

        .report-link:hover {{
            opacity: 0.9;
        }}

        .empty-message {{
            text-align: center;
            padding: 60px;
            color: #888;
            font-size: 1.2em;
        }}

        @media (max-width: 768px) {{
            .header h1 {{
                font-size: 1.8em;
            }}

            .reports-grid {{
                grid-template-columns: 1fr;
            }}
        }}
    </style>
</head>
<body>
    <div class="container">
        <div class="header">
            <h1>Font Comparison Reports</h1>
            <div class="subtitle">Browse comparison results by hash algorithm</div>
        </div>

        <div class="content">
            <div class="reports-grid">
                {}
            </div>
        </div>
    </div>
</body>
</html>"#,
            if reports.is_empty() {
                r#"<div class="empty-message">No reports available yet.</div>"#.to_string()
            } else {
                reports_html
            }
        )
    }

    /// Copy cached images to website directory
    fn copy_images(
        &self,
        cache_dir: &Path,
        images_dir: &Path,
        summary: &ComparisonSummary,
    ) -> Result<()> {
        let font1 = &summary.metadata.font1;
        let font2 = &summary.metadata.font2;

        // Copy images for all characters in the summary
        let all_chars: Vec<_> = summary.same_characters.iter()
            .chain(summary.different_characters.iter())
            .collect();

        for char_info in all_chars {
            // Parse unicode code point
            let code_point = char_info.code_point.strip_prefix("U+")
                .ok_or_else(|| anyhow::anyhow!("Invalid code point format: {}", char_info.code_point))?;
            let unicode_hex = code_point;

            // Copy font1 image
            let cache_file1 = cache_dir.join(format!("{}-{}.jpg", unicode_hex, font1));
            if cache_file1.exists() {
                let dest_file1 = images_dir.join(format!("{}-{}.jpg", unicode_hex, font1));
                std::fs::copy(&cache_file1, &dest_file1)
                    .context(format!("Failed to copy image: {:?}", cache_file1))?;
            }

            // Copy font2 image
            let cache_file2 = cache_dir.join(format!("{}-{}.jpg", unicode_hex, font2));
            if cache_file2.exists() {
                let dest_file2 = images_dir.join(format!("{}-{}.jpg", unicode_hex, font2));
                std::fs::copy(&cache_file2, &dest_file2)
                    .context(format!("Failed to copy image: {:?}", cache_file2))?;
            }
        }

        Ok(())
    }

    /// Copy assets directory to output
    fn copy_assets(&self) -> Result<()> {
        let assets_src = PathBuf::from("assets");
        let assets_dest = self.hash_alg_dir.join("assets");

        if !assets_src.exists() {
            anyhow::bail!("Assets directory not found at: {:?}", assets_src);
        }

        // Create assets directory in output
        fs::create_dir_all(&assets_dest)
            .context(format!("Failed to create assets directory: {:?}", assets_dest))?;

        // Copy CSS file
        let css_src = assets_src.join("style.css");
        let css_dest = assets_dest.join("style.css");
        if css_src.exists() {
            fs::copy(&css_src, &css_dest)
                .context(format!("Failed to copy CSS file: {:?}", css_src))?;
        }

        Ok(())
    }

    /// Generate HTML content
    fn generate_html(&self, summary: &ComparisonSummary) -> Result<String> {
        let font1 = &summary.metadata.font1;
        let font2 = &summary.metadata.font2;
        let timestamp = &summary.metadata.timestamp;
        let hash_alg_display = &self.hash_alg_name;

        // Get all characters (use all_characters if available, otherwise combine same and different)
        let all_chars: Vec<&crate::summary::CharacterInfo> = if let Some(ref all) = summary.all_characters {
            all.iter().collect()
        } else {
            summary.same_characters.iter()
                .chain(summary.different_characters.iter())
                .collect()
        };

        // Serialize characters data for JavaScript
        let characters_json = serde_json::to_string(&all_chars).unwrap_or_else(|_| "[]".to_string());
        let initial_threshold = summary.metadata.initial_threshold.unwrap_or(10);

        // Load template HTML
        let template_path = PathBuf::from("assets/template.html");
        let template = fs::read_to_string(&template_path)
            .context(format!("Failed to read template file: {:?}", template_path))?;

        // Load JavaScript template
        let script_template_path = PathBuf::from("assets/script.js");
        let script_template = fs::read_to_string(&script_template_path)
            .context(format!("Failed to read script template: {:?}", script_template_path))?;

        // Inject data into JavaScript
        let script = script_template
            .replace("__CHARACTERS_DATA__", &characters_json)
            .replace("__FONT1__", font1)
            .replace("__FONT2__", font2)
            .replace("__INITIAL_THRESHOLD__", &initial_threshold.to_string());

        // Write script to assets directory
        let assets_dir = self.hash_alg_dir.join("assets");
        fs::create_dir_all(&assets_dir)
            .context(format!("Failed to create assets directory: {:?}", assets_dir))?;
        let script_path = assets_dir.join("script.js");
        fs::write(&script_path, &script)
            .context(format!("Failed to write script file: {:?}", script_path))?;

        // Replace placeholders in HTML template
        let html = template
            .replace("__FONT1__", font1)
            .replace("__FONT2__", font2)
            .replace("__HASH_ALG__", hash_alg_display)
            .replace("__TIMESTAMP__", timestamp)
            .replace("__TOTAL__", &summary.summary.total_characters.to_string())
            .replace("__SAME__", &summary.summary.same.to_string())
            .replace("__DIFFERENT__", &summary.summary.different.to_string())
            .replace("__INITIAL_THRESHOLD__", &initial_threshold.to_string());

        Ok(html)
    }


    /// Generate HTML for character cards
    fn generate_character_cards(
        &self,
        characters: &[crate::summary::CharacterInfo],
        font1: &str,
        font2: &str,
    ) -> String {
        if characters.is_empty() {
            return r#"<div class="empty-message">No characters in this category.</div>"#.to_string();
        }

        let mut html = String::from(r#"<div class="characters-grid">"#);

        for char_info in characters {
            let unicode_hex = char_info.code_point.strip_prefix("U+").unwrap_or(&char_info.code_point);
            let img1_path = format!("images/{}-{}.jpg", unicode_hex, font1);
            let img2_path = format!("images/{}-{}.jpg", unicode_hex, font2);

            let distance_html = if let Some(distance) = char_info.distance {
                format!(r#"<div class="character-distance">Distance: {}</div>"#, distance)
            } else {
                String::new()
            };

            html.push_str(&format!(
                r#"
                <div class="character-card">
                    <div class="character-info">
                        <div class="character-char">{}</div>
                        <div class="character-code">{}</div>
                        {}
                    </div>
                    <div class="images-container">
                        <div class="image-wrapper">
                            <img src="{}" alt="{} - {}" onerror="this.style.display='none'; this.nextElementSibling.style.display='block';">
                            <div class="image-label" style="display:none;">Image not available</div>
                            <div class="image-label">{}</div>
                        </div>
                        <div class="image-wrapper">
                            <img src="{}" alt="{} - {}" onerror="this.style.display='none'; this.nextElementSibling.style.display='block';">
                            <div class="image-label" style="display:none;">Image not available</div>
                            <div class="image-label">{}</div>
                        </div>
                    </div>
                </div>"#,
                html_escape(&char_info.char),
                char_info.code_point,
                distance_html,
                img1_path,
                char_info.char, font1,
                font1,
                img2_path,
                char_info.char, font2,
                font2,
            ));
        }

        html.push_str("</div>");
        html
    }
}

/// Normalize hash algorithm name to directory-safe name
fn normalize_hash_alg_name(alg: &str) -> String {
    alg.to_lowercase()
        .replace("_", "-")
        .replace(" ", "-")
}

/// Report information for top-level index
#[derive(Debug, Serialize, Deserialize)]
struct ReportInfo {
    hash_alg: String,
    font1: String,
    font2: String,
    timestamp: String,
    total: usize,
    same: usize,
    different: usize,
}

/// Escape HTML special characters
fn html_escape(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '<' => "&lt;".to_string(),
            '>' => "&gt;".to_string(),
            '&' => "&amp;".to_string(),
            '"' => "&quot;".to_string(),
            '\'' => "&#x27;".to_string(),
            _ => c.to_string(),
        })
        .collect::<Vec<_>>()
        .join("")
}
