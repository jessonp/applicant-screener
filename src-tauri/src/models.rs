use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HiringRound {
    pub id: i64,
    pub title: String,
    pub criteria_text: String,
    pub required_skills: Vec<String>,
    pub min_years_experience: Option<f64>,
    pub created_at: String,
    pub candidate_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Candidate {
    pub id: i64,
    pub hiring_round_id: i64,
    pub name: Option<String>,
    pub source_filename: String,
    pub file_path: String,
    pub status: String,
    pub matched_skills: Vec<String>,
    pub missing_skills: Vec<String>,
    pub years_experience: Option<f64>,
    pub ai_rationale: Option<String>,
    pub scanned_at: String,
}
