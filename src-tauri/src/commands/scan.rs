use crate::claude;
use crate::commands::settings;
use crate::fs_layout::{self, Bucket};
use crate::pdf;
use crate::state::AppState;
use regex::Regex;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

#[tauri::command]
pub async fn pick_resume_folder(app: AppHandle) -> Result<Option<String>, String> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog().file().pick_folder(move |folder| {
        let _ = tx.send(folder);
    });

    let picked = rx.await.map_err(|e| e.to_string())?;
    Ok(picked.map(|p| p.to_string()))
}

#[tauri::command]
pub async fn pick_resume_files(app: AppHandle) -> Result<Option<Vec<String>>, String> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .add_filter("PDF", &["pdf"])
        .pick_files(move |files| {
            let _ = tx.send(files);
        });

    let picked = rx.await.map_err(|e| e.to_string())?;
    Ok(picked.map(|files| files.into_iter().map(|f| f.to_string()).collect()))
}

/// Which qualification engine to run a scan with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScanMode {
    /// Free, instant, offline: qualified iff every required skill keyword
    /// appears (case-insensitively) in the extracted resume text.
    Keyword,
    /// Sends resume text + full criteria to Claude for a real judgment call.
    /// Requires an Anthropic API key configured in Settings.
    Ai,
}

#[derive(Debug, Serialize)]
pub struct ScanSummary {
    pub total: usize,
    pub qualified: usize,
    pub rejected: usize,
    pub needs_review: usize,
}

struct Outcome {
    status: &'static str,
    name: Option<String>,
    matched_skills: Vec<String>,
    missing_skills: Vec<String>,
    years_experience: Option<f64>,
    rationale: String,
}

impl Outcome {
    fn from_verdict(v: claude::Verdict) -> Self {
        Outcome {
            status: if v.qualified { "qualified" } else { "rejected" },
            name: v.candidate_name,
            matched_skills: v.matched_skills,
            missing_skills: v.missing_skills,
            years_experience: v.years_experience,
            rationale: v.rationale,
        }
    }

    fn error(rationale: String) -> Self {
        Outcome {
            status: "error",
            name: None,
            matched_skills: vec![],
            missing_skills: vec![],
            years_experience: None,
            rationale,
        }
    }
}

/// Matches things like "5 years", "3+ yrs", optionally followed by
/// "of experience" / "experience" — used as a heuristic signal for how
/// confident we are that a number refers to work experience vs. something
/// else entirely (a phone number, a project duration, etc).
fn years_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)(\d{1,2}(?:\.\d)?)\s*\+?\s*(?:years?|yrs?)\b(\s*(?:of\s+)?(?:experience|exp\.?))?")
            .expect("valid regex")
    })
}

/// Best-effort years-of-experience extraction for the offline Quick Scan
/// mode. Prefers numbers directly followed by "experience"/"exp"; falls
/// back to the largest bare "N years" mention otherwise. This is a heuristic
/// over unstructured text, not a real understanding of the resume — the AI
/// scan mode extracts this far more reliably.
fn extract_years_experience(text: &str) -> Option<f64> {
    let mut best_with_experience: Option<f64> = None;
    let mut best_any: Option<f64> = None;

    for caps in years_regex().captures_iter(text) {
        let Some(num_match) = caps.get(1) else { continue };
        let Ok(num) = num_match.as_str().parse::<f64>() else { continue };

        if caps.get(2).is_some() {
            best_with_experience = Some(best_with_experience.map_or(num, |b: f64| b.max(num)));
        } else {
            best_any = Some(best_any.map_or(num, |b: f64| b.max(num)));
        }
    }

    best_with_experience.or(best_any)
}

/// Keyword-match qualification: no AI call, no cost, works without an API key.
fn evaluate_keyword(text: &str, required_skills: &[String], min_years_experience: Option<f64>) -> Outcome {
    let text_lower = text.to_lowercase();
    let mut matched = Vec::new();
    let mut missing = Vec::new();

    for skill in required_skills {
        if text_lower.contains(&skill.to_lowercase()) {
            matched.push(skill.clone());
        } else {
            missing.push(skill.clone());
        }
    }

    let years_experience = extract_years_experience(text);

    let mut experience_note = String::new();
    let mut experience_ok = true;
    if let Some(min) = min_years_experience {
        experience_ok = match years_experience {
            Some(y) if y < min => {
                experience_note =
                    format!(" Detected ~{y} yrs experience, below the {min} yr minimum.");
                false
            }
            Some(y) => {
                experience_note = format!(" Detected ~{y} yrs experience (meets {min} yr minimum).");
                true
            }
            None => {
                experience_note = format!(
                    " Could not detect years of experience from resume text (minimum required: {min} yrs)."
                );
                true
            }
        };
    }

    let status = if missing.is_empty() && experience_ok { "qualified" } else { "rejected" };
    let rationale = format!(
        "Quick scan (keyword match): {}/{} required skills found in resume text.{}",
        matched.len(),
        required_skills.len(),
        experience_note
    );

    Outcome {
        status,
        name: None,
        matched_skills: matched,
        missing_skills: missing,
        years_experience,
        rationale,
    }
}

fn is_pdf(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.eq_ignore_ascii_case("pdf"))
        .unwrap_or(false)
}

async fn run_scan(
    app: &AppHandle,
    state: &AppState,
    hiring_round_id: i64,
    scan_mode: ScanMode,
    pdf_paths: Vec<PathBuf>,
) -> Result<ScanSummary, String> {
    let (title, criteria_text, required_skills, min_years_experience, api_key) = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        let (title, criteria_text, skills_json, min_years_experience): (
            String,
            String,
            String,
            Option<f64>,
        ) = db
            .query_row(
                "SELECT title, criteria_text, required_skills, min_years_experience \
                 FROM hiring_rounds WHERE id = ?1",
                [hiring_round_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .map_err(|e| e.to_string())?;
        let skills: Vec<String> = serde_json::from_str(&skills_json).unwrap_or_default();

        let api_key = match scan_mode {
            ScanMode::Ai => Some(
                settings::get_api_key(&db)?.filter(|k| !k.is_empty()).ok_or_else(|| {
                    "No Anthropic API key configured. Add one in Settings before running an AI scan."
                        .to_string()
                })?,
            ),
            ScanMode::Keyword => None,
        };

        (title, criteria_text, skills, min_years_experience, api_key)
    };

    let mut summary = ScanSummary { total: 0, qualified: 0, rejected: 0, needs_review: 0 };

    for path in pdf_paths {
        summary.total += 1;
        let source_filename = path.file_name().unwrap().to_string_lossy().to_string();

        let outcome = match pdf::extract_text(&path) {
            Ok(text) => match scan_mode {
                ScanMode::Keyword => evaluate_keyword(&text, &required_skills, min_years_experience),
                ScanMode::Ai => {
                    let api_key = api_key.as_deref().expect("checked before loop");
                    match claude::evaluate_resume(
                        &state.http_client,
                        api_key,
                        &criteria_text,
                        &required_skills,
                        min_years_experience,
                        &text,
                    )
                    .await
                    {
                        Ok(verdict) => Outcome::from_verdict(verdict),
                        Err(e) => Outcome::error(format!("Claude API call failed: {e}")),
                    }
                }
            },
            Err(e) => Outcome::error(format!("PDF text extraction failed: {e}")),
        };

        let bucket = match outcome.status {
            "qualified" => Bucket::Qualified,
            "rejected" => Bucket::Rejected,
            _ => Bucket::NeedsReview,
        };

        match outcome.status {
            "qualified" => summary.qualified += 1,
            "rejected" => summary.rejected += 1,
            _ => summary.needs_review += 1,
        }

        let dest_dir = fs_layout::bucket_dir(app, hiring_round_id, &title, bucket)
            .map_err(|e| e.to_string())?;
        let dest_path = fs_layout::copy_with_collision_handling(&path, &dest_dir)
            .map_err(|e| e.to_string())?;

        let matched_json =
            serde_json::to_string(&outcome.matched_skills).map_err(|e| e.to_string())?;
        let missing_json =
            serde_json::to_string(&outcome.missing_skills).map_err(|e| e.to_string())?;

        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.execute(
            "INSERT INTO candidates \
             (hiring_round_id, name, source_filename, file_path, status, matched_skills, missing_skills, years_experience, ai_rationale) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                hiring_round_id,
                outcome.name,
                source_filename,
                dest_path.to_string_lossy().to_string(),
                outcome.status,
                matched_json,
                missing_json,
                outcome.years_experience,
                outcome.rationale,
            ],
        )
        .map_err(|e| e.to_string())?;
    }

    Ok(summary)
}

#[tauri::command(rename_all = "snake_case")]
pub async fn scan_resumes(
    hiring_round_id: i64,
    folder_path: String,
    scan_mode: ScanMode,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<ScanSummary, String> {
    let entries = std::fs::read_dir(&folder_path).map_err(|e| e.to_string())?;
    let pdf_paths: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| is_pdf(path))
        .collect();

    run_scan(&app, state.inner(), hiring_round_id, scan_mode, pdf_paths).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn scan_resume_files(
    hiring_round_id: i64,
    file_paths: Vec<String>,
    scan_mode: ScanMode,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<ScanSummary, String> {
    let pdf_paths: Vec<PathBuf> = file_paths
        .into_iter()
        .map(PathBuf::from)
        .filter(|path| is_pdf(path))
        .collect();

    run_scan(&app, state.inner(), hiring_round_id, scan_mode, pdf_paths).await
}
