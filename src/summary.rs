use serde::{Deserialize, Serialize};
use chrono::Utc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterInfo {
    pub char: String,
    pub code_point: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Metadata {
    pub timestamp: String,
    pub font1: String,
    pub font2: String,
    pub api_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial_threshold: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SummaryStats {
    pub total_characters: usize,
    pub same: usize,
    pub different: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ComparisonSummary {
    pub metadata: Metadata,
    pub summary: SummaryStats,
    pub same_characters: Vec<CharacterInfo>,
    pub different_characters: Vec<CharacterInfo>,
    /// All characters with their distances, for dynamic threshold filtering
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all_characters: Option<Vec<CharacterInfo>>,
}

pub struct SummaryBuilder {
    font1: String,
    font2: String,
    api_url: String,
    same_characters: Vec<CharacterInfo>,
    different_characters: Vec<CharacterInfo>,
    all_characters: Vec<CharacterInfo>,
}

impl SummaryBuilder {
    pub fn new(font1: String, font2: String, api_url: String) -> Self {
        Self {
            font1,
            font2,
            api_url,
            same_characters: Vec::new(),
            different_characters: Vec::new(),
            all_characters: Vec::new(),
        }
    }

    pub fn add_same(&mut self, character: char, distance: Option<u32>) {
        let char_info = CharacterInfo {
            char: character.to_string(),
            code_point: format!("U+{:04X}", character as u32),
            distance,
        };
        self.same_characters.push(char_info.clone());
        self.all_characters.push(char_info);
    }

    pub fn add_different(&mut self, character: char, distance: Option<u32>) {
        let char_info = CharacterInfo {
            char: character.to_string(),
            code_point: format!("U+{:04X}", character as u32),
            distance,
        };
        self.different_characters.push(char_info.clone());
        self.all_characters.push(char_info);
    }

    pub fn build(self, initial_threshold: Option<u32>) -> ComparisonSummary {
        let total = self.same_characters.len() + self.different_characters.len();

        ComparisonSummary {
            metadata: Metadata {
                timestamp: Utc::now().to_rfc3339(),
                font1: self.font1,
                font2: self.font2,
                api_url: self.api_url,
                initial_threshold,
            },
            summary: SummaryStats {
                total_characters: total,
                same: self.same_characters.len(),
                different: self.different_characters.len(),
            },
            same_characters: self.same_characters,
            different_characters: self.different_characters,
            all_characters: Some(self.all_characters),
        }
    }
}

