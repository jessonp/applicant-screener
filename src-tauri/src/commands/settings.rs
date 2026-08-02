use crate::state::AppState;
use rusqlite::{params, Connection, OptionalExtension};
use tauri::State;

const ANTHROPIC_API_KEY_SETTING: &str = "anthropic_api_key";

/// Reads the stored Anthropic API key, if any. Internal helper — never
/// exposed directly as a command, so the raw key never round-trips to JS.
pub fn get_api_key(db: &Connection) -> Result<Option<String>, String> {
    db.query_row(
        "SELECT value FROM settings WHERE key = ?1",
        [ANTHROPIC_API_KEY_SETTING],
        |row| row.get(0),
    )
    .optional()
    .map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn save_api_key(api_key: String, state: State<AppState>) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2) \
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![ANTHROPIC_API_KEY_SETTING, api_key.trim()],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn get_api_key_status(state: State<AppState>) -> Result<bool, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let configured = get_api_key(&db)?.map(|k| !k.is_empty()).unwrap_or(false);
    Ok(configured)
}
