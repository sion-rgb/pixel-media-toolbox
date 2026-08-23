use crate::types::{AppSettings, HistoryItem};
use rusqlite::{Connection, params};
use std::path::Path;
use std::sync::Mutex;

pub struct StorageState(pub Mutex<Connection>);

impl StorageState {
    pub fn new(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let conn = Connection::open(path).map_err(|e| e.to_string())?;
        conn.execute_batch(
            "PRAGMA journal_mode=WAL;
             CREATE TABLE IF NOT EXISTS settings (
               id INTEGER PRIMARY KEY CHECK (id = 1), value TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS history (
               id INTEGER PRIMARY KEY AUTOINCREMENT,
               input_path TEXT NOT NULL, action TEXT NOT NULL, output_path TEXT NOT NULL,
               created_at TEXT NOT NULL DEFAULT (datetime('now','localtime')),
               status TEXT NOT NULL, duration_ms INTEGER NOT NULL DEFAULT 0,
               original_bytes INTEGER NOT NULL DEFAULT 0, result_bytes INTEGER NOT NULL DEFAULT 0,
               settings_json TEXT NOT NULL DEFAULT '{}'
             );",
        )
        .map_err(|e| e.to_string())?;
        Ok(Self(Mutex::new(conn)))
    }
}

#[tauri::command]
pub fn load_settings(state: tauri::State<'_, StorageState>) -> Result<AppSettings, String> {
    let conn = state
        .0
        .lock()
        .map_err(|_| "Settings database lock failed")?;
    let result: Result<String, _> =
        conn.query_row("SELECT value FROM settings WHERE id=1", [], |r| r.get(0));
    match result {
        Ok(json) => serde_json::from_str(&json).map_err(|e| e.to_string()),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(AppSettings::default()),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
pub fn save_settings(
    settings: AppSettings,
    state: tauri::State<'_, StorageState>,
) -> Result<(), String> {
    let json = serde_json::to_string(&settings).map_err(|e| e.to_string())?;
    let conn = state
        .0
        .lock()
        .map_err(|_| "Settings database lock failed")?;
    conn.execute(
        "INSERT INTO settings(id,value) VALUES(1,?1) ON CONFLICT(id) DO UPDATE SET value=excluded.value",
        params![json],
    ).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn add_history(
    item: HistoryItem,
    state: tauri::State<'_, StorageState>,
) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|_| "History database lock failed")?;
    conn.execute(
        "INSERT INTO history(input_path,action,output_path,status,duration_ms,original_bytes,result_bytes,settings_json)
         VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
        params![item.input_path, item.action, item.output_path, item.status, item.duration_ms,
                item.original_bytes, item.result_bytes, item.settings_json],
    ).map_err(|e| e.to_string())?;
    Ok(conn.last_insert_rowid())
}

#[tauri::command]
pub fn get_history(state: tauri::State<'_, StorageState>) -> Result<Vec<HistoryItem>, String> {
    let conn = state.0.lock().map_err(|_| "History database lock failed")?;
    let mut stmt = conn.prepare(
        "SELECT id,input_path,action,output_path,created_at,status,duration_ms,original_bytes,result_bytes,settings_json
         FROM history ORDER BY id DESC LIMIT 250"
    ).map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            Ok(HistoryItem {
                id: row.get(0)?,
                input_path: row.get(1)?,
                action: row.get(2)?,
                output_path: row.get(3)?,
                created_at: row.get(4)?,
                status: row.get(5)?,
                duration_ms: row.get(6)?,
                original_bytes: row.get(7)?,
                result_bytes: row.get(8)?,
                settings_json: row.get(9)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn clear_history(state: tauri::State<'_, StorageState>) -> Result<(), String> {
    let conn = state.0.lock().map_err(|_| "History database lock failed")?;
    conn.execute("DELETE FROM history", [])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn database_persists_settings_and_history_schema() {
        let dir = tempdir().unwrap();
        let storage = StorageState::new(&dir.path().join("data.db")).unwrap();
        let conn = storage.0.lock().unwrap();
        let count: i64 = conn.query_row("SELECT count(*) FROM sqlite_master WHERE type='table' AND name IN ('settings','history')", [], |r| r.get(0)).unwrap();
        assert_eq!(count, 2);
    }
}
