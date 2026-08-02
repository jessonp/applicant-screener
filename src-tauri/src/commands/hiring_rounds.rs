use crate::fs_layout;
use crate::models::HiringRound;
use crate::state::AppState;
use rusqlite::{params, Connection, Row};
use tauri::{AppHandle, State};

fn row_to_hiring_round(row: &Row) -> rusqlite::Result<HiringRound> {
    let skills_json: String = row.get(3)?;
    let required_skills: Vec<String> = serde_json::from_str(&skills_json).unwrap_or_default();
    Ok(HiringRound {
        id: row.get(0)?,
        title: row.get(1)?,
        criteria_text: row.get(2)?,
        required_skills,
        min_years_experience: row.get(4)?,
        created_at: row.get(5)?,
        candidate_count: row.get(6)?,
    })
}

const SELECT_COLUMNS: &str = "id, title, criteria_text, required_skills, min_years_experience, created_at, \
     (SELECT COUNT(*) FROM candidates WHERE candidates.hiring_round_id = hiring_rounds.id) AS candidate_count";

fn fetch_hiring_round(db: &Connection, id: i64) -> rusqlite::Result<HiringRound> {
    db.query_row(
        &format!("SELECT {SELECT_COLUMNS} FROM hiring_rounds WHERE id = ?1"),
        [id],
        row_to_hiring_round,
    )
}

#[tauri::command(rename_all = "snake_case")]
pub fn create_hiring_round(
    title: String,
    criteria_text: String,
    required_skills: Vec<String>,
    min_years_experience: Option<f64>,
    state: State<AppState>,
) -> Result<HiringRound, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let skills_json = serde_json::to_string(&required_skills).map_err(|e| e.to_string())?;

    db.execute(
        "INSERT INTO hiring_rounds (title, criteria_text, required_skills, min_years_experience) \
         VALUES (?1, ?2, ?3, ?4)",
        params![title, criteria_text, skills_json, min_years_experience],
    )
    .map_err(|e| e.to_string())?;

    let id = db.last_insert_rowid();
    fetch_hiring_round(&db, id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_hiring_rounds(state: State<AppState>) -> Result<Vec<HiringRound>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let mut stmt = db
        .prepare(&format!(
            "SELECT {SELECT_COLUMNS} FROM hiring_rounds ORDER BY created_at DESC"
        ))
        .map_err(|e| e.to_string())?;

    let rounds = stmt
        .query_map([], row_to_hiring_round)
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(rounds)
}

#[tauri::command]
pub fn get_hiring_round(id: i64, state: State<AppState>) -> Result<HiringRound, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    fetch_hiring_round(&db, id).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn update_hiring_round(
    id: i64,
    title: String,
    criteria_text: String,
    required_skills: Vec<String>,
    min_years_experience: Option<f64>,
    state: State<AppState>,
) -> Result<HiringRound, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let skills_json = serde_json::to_string(&required_skills).map_err(|e| e.to_string())?;

    db.execute(
        "UPDATE hiring_rounds SET title = ?1, criteria_text = ?2, required_skills = ?3, \
         min_years_experience = ?4 WHERE id = ?5",
        params![title, criteria_text, skills_json, min_years_experience, id],
    )
    .map_err(|e| e.to_string())?;

    fetch_hiring_round(&db, id).map_err(|e| e.to_string())
}

/// Deletes a hiring round, its candidate rows (cascades via foreign key),
/// and its stored resume copies on disk.
#[tauri::command(rename_all = "snake_case")]
pub fn delete_hiring_round(id: i64, app: AppHandle, state: State<AppState>) -> Result<(), String> {
    let title = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        let title: String = db
            .query_row("SELECT title FROM hiring_rounds WHERE id = ?1", [id], |row| row.get(0))
            .map_err(|e| e.to_string())?;

        db.execute("DELETE FROM hiring_rounds WHERE id = ?1", [id])
            .map_err(|e| e.to_string())?;

        title
    };

    fs_layout::remove_round_dir(&app, id, &title).map_err(|e| e.to_string())?;

    Ok(())
}
