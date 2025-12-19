use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use crate::summary::ComparisonSummary;

pub struct HtmlGenerator {
    output_dir: PathBuf,
    cache_dir: Option<PathBuf>,
}

impl HtmlGenerator {
    pub fn new(output_dir: PathBuf, cache_dir: Option<PathBuf>) -> Self {
        Self {
            output_dir,
            cache_dir,
        }
    }

    /// Generate the static website from comparison summary
    pub fn generate(&self, summary: &ComparisonSummary) -> Result<()> {
        // Create output directory
        std::fs::create_dir_all(&self.output_dir)
            .context(format!("Failed to create output directory: {:?}", self.output_dir))?;

        // Create images subdirectory
        let images_dir = self.output_dir.join("images");
        std::fs::create_dir_all(&images_dir)
            .context(format!("Failed to create images directory: {:?}", images_dir))?;

        // Copy images from cache to website directory
        if let Some(ref cache_dir) = self.cache_dir {
            self.copy_images(cache_dir, &images_dir, &summary)?;
        }

        // Generate HTML
        let html = self.generate_html(summary);
        let html_path = self.output_dir.join("index.html");
        std::fs::write(&html_path, html)
            .context(format!("Failed to write HTML file: {:?}", html_path))?;

        Ok(())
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

    /// Generate HTML content
    fn generate_html(&self, summary: &ComparisonSummary) -> String {
        let font1 = &summary.metadata.font1;
        let font2 = &summary.metadata.font2;
        let timestamp = &summary.metadata.timestamp;

        format!(r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Font Comparison: {} vs {}</title>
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
            max-width: 1400px;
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

        .header .meta {{
            margin-top: 20px;
            font-size: 0.9em;
            opacity: 0.8;
        }}

        .stats {{
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
            gap: 20px;
            padding: 40px;
            background: #f8f9fa;
        }}

        .stat-card {{
            background: white;
            padding: 25px;
            border-radius: 8px;
            box-shadow: 0 2px 10px rgba(0, 0, 0, 0.1);
            text-align: center;
            transition: transform 0.2s;
        }}

        .stat-card:hover {{
            transform: translateY(-5px);
            box-shadow: 0 4px 20px rgba(0, 0, 0, 0.15);
        }}

        .stat-value {{
            font-size: 2.5em;
            font-weight: 700;
            color: #667eea;
            margin-bottom: 5px;
        }}

        .stat-label {{
            font-size: 0.9em;
            color: #666;
            text-transform: uppercase;
            letter-spacing: 1px;
        }}

        .content {{
            padding: 40px;
        }}

        .section {{
            margin-bottom: 50px;
        }}

        .section-title {{
            font-size: 1.8em;
            margin-bottom: 25px;
            color: #333;
            border-bottom: 3px solid #667eea;
            padding-bottom: 10px;
        }}

        .characters-grid {{
            display: grid;
            grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
            gap: 25px;
        }}

        .character-card {{
            background: #f8f9fa;
            border-radius: 8px;
            padding: 20px;
            box-shadow: 0 2px 10px rgba(0, 0, 0, 0.1);
            transition: transform 0.2s, box-shadow 0.2s;
        }}

        .character-card:hover {{
            transform: translateY(-3px);
            box-shadow: 0 4px 20px rgba(0, 0, 0, 0.15);
        }}

        .character-info {{
            text-align: center;
            margin-bottom: 15px;
        }}

        .character-char {{
            font-size: 3em;
            font-weight: 700;
            margin-bottom: 5px;
            color: #333;
        }}

        .character-code {{
            font-size: 0.9em;
            color: #666;
            font-family: 'Courier New', monospace;
        }}

        .character-distance {{
            font-size: 0.85em;
            color: #888;
            margin-top: 5px;
        }}

        .images-container {{
            display: grid;
            grid-template-columns: 1fr 1fr;
            gap: 15px;
            margin-top: 15px;
        }}

        .image-wrapper {{
            text-align: center;
        }}

        .image-wrapper img {{
            max-width: 100%;
            height: auto;
            border-radius: 4px;
            box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
            background: white;
            padding: 5px;
        }}

        .image-label {{
            font-size: 0.75em;
            color: #666;
            margin-top: 5px;
            font-weight: 600;
        }}

        .same-section .character-card {{
            border-left: 4px solid #28a745;
        }}

        .different-section .character-card {{
            border-left: 4px solid #dc3545;
        }}

        .empty-message {{
            text-align: center;
            padding: 40px;
            color: #888;
            font-size: 1.1em;
        }}

        @media (max-width: 768px) {{
            .header h1 {{
                font-size: 1.8em;
            }}

            .characters-grid {{
                grid-template-columns: 1fr;
            }}

            .images-container {{
                grid-template-columns: 1fr;
            }}
        }}
    </style>
</head>
<body>
    <div class="container">
        <div class="header">
            <h1>Font Comparison Report</h1>
            <div class="subtitle">{} vs {}</div>
            <div class="meta">Generated: {}</div>
        </div>

        <div class="stats">
            <div class="stat-card">
                <div class="stat-value">{}</div>
                <div class="stat-label">Total Characters</div>
            </div>
            <div class="stat-card">
                <div class="stat-value" style="color: #28a745;">{}</div>
                <div class="stat-label">Same</div>
            </div>
            <div class="stat-card">
                <div class="stat-value" style="color: #dc3545;">{}</div>
                <div class="stat-label">Different</div>
            </div>
        </div>

        <div class="content">
            <div class="section different-section">
                <h2 class="section-title">Different Characters ({})</h2>
                {}
            </div>

            <div class="section same-section">
                <h2 class="section-title">Same Characters ({})</h2>
                {}
            </div>
        </div>
    </div>
</body>
</html>"#,
            font1, font2,
            font1, font2,
            timestamp,
            summary.summary.total_characters,
            summary.summary.same,
            summary.summary.different,
            summary.different_characters.len(),
            self.generate_character_cards(&summary.different_characters, font1, font2),
            summary.same_characters.len(),
            self.generate_character_cards(&summary.same_characters, font1, font2),
        )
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
