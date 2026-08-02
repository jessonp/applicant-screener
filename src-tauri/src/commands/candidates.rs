use crate::models::Candidate;
use crate::state::AppState;
use rusqlite::Row;
use tauri::State;

fn row_to_candidate(row: &Row) -> rusqlite::Result<Candidate> {
    let matched_json: String = row.get(6)?;
    let missing_json: String = row.get(7)?;
    Ok(Candidate {
        id: row.get(0)?,
        hiring_round_id: row.get(1)?,
        name: row.get(2)?,
        source_filename: row.get(3)?,
        file_path: row.get(4)?,
        status: row.get(5)?,
        matched_skills: serde_json::from_str(&matched_json).unwrap_or_default(),
        missing_skills: serde_json::from_str(&missing_json).unwrap_or_default(),
        years_experience: row.get(8)?,
        ai_rationale: row.get(9)?,
        scanned_at: row.get(10)?,
    })
}

#[tauri::command(rename_all = "snake_case")]
pub fn list_candidates(
    hiring_round_id: i64,
    state: State<AppState>,
) -> Result<Vec<Candidate>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let mut stmt = db
        .prepare(
            "SELECT id, hiring_round_id, name, source_filename, file_path, status, \
             matched_skills, missing_skills, years_experience, ai_rationale, scanned_at \
             FROM candidates WHERE hiring_round_id = ?1 ORDER BY scanned_at DESC",
        )
        .map_err(|e| e.to_string())?;

    let candidates = stmt
        .query_map([hiring_round_id], row_to_candidate)
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(candidates)
}

/// Deletes a candidate row and its stored resume copy on disk.
#[tauri::command(rename_all = "snake_case")]
pub fn delete_candidate(id: i64, state: State<AppState>) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;

    let file_path: String = db
        .query_row("SELECT file_path FROM candidates WHERE id = ?1", [id], |row| row.get(0))
        .map_err(|e| e.to_string())?;

    db.execute("DELETE FROM candidates WHERE id = ?1", [id])
        .map_err(|e| e.to_string())?;

    // Best-effort: the DB row is the source of truth: if the file is already
    // gone (or was never written, e.g. a purely-in-DB error row) that's fine.
    let _ = std::fs::remove_file(&file_path);

    Ok(())
}
