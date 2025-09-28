// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use base64::Engine as _;
use rusqlite::{types::ValueRef, Connection};
use serde::Serialize;
use std::fs;
use std::path::Path;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn find_pga_db() -> Result<serde_json::Value, String> {
    let home_dir = std::env::var("HOME").map_err(|err| format!("HOME env var not set: {err}"))?;
    let db_path = Path::new(&home_dir)
        .join(".local")
        .join("share")
        .join("lutris")
        .join("pga.db");

    if !db_path.exists() {
        return Err(format!(
            "pga.db not found at expected location: {}",
            db_path.display()
        ));
    }

    let connection = Connection::open(&db_path)
        .map_err(|err| format!("Failed to open database at {}: {err}", db_path.display()))?;

    let mut table_stmt = connection
        .prepare("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'")
        .map_err(|err| format!("Failed to list tables: {err}"))?;

    let table_names = table_stmt
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(|err| format!("Failed to iterate tables: {err}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|err| format!("Failed to collect table names: {err}"))?;

    let mut db_json = serde_json::Map::new();

    for table in table_names {
        let escaped_table = table.replace('"', "\"\"");
        let mut stmt = connection
            .prepare(&format!("SELECT * FROM \"{}\"", escaped_table))
            .map_err(|err| format!("Failed to prepare query for table {table}: {err}"))?;

        let column_names: Vec<String> = stmt
            .column_names()
            .into_iter()
            .map(|name| name.to_string())
            .collect();

        let mut rows = stmt
            .query([])
            .map_err(|err| format!("Failed to query table {table}: {err}"))?;

        let mut table_rows = Vec::new();
        while let Some(row) = rows
            .next()
            .map_err(|err| format!("Failed to read row from table {table}: {err}"))?
        {
            let mut row_json = serde_json::Map::with_capacity(column_names.len());
            for (idx, column_name) in column_names.iter().enumerate() {
                let value_ref = row.get_ref(idx).map_err(|err| {
                    format!("Failed to read column {column_name} in table {table}: {err}")
                })?;
                let value_json = value_ref_to_json(value_ref)?;
                row_json.insert(column_name.clone(), value_json);
            }
            table_rows.push(serde_json::Value::Object(row_json));
        }

        db_json.insert(table, serde_json::Value::Array(table_rows));
    }

    Ok(serde_json::Value::Object(db_json))
}

#[derive(Serialize)]
struct LutrisArtFiles {
    banners: Vec<String>,
    covers: Vec<String>,
}

#[tauri::command]
fn list_lutris_art_files() -> Result<LutrisArtFiles, String> {
    let home_dir = std::env::var("HOME").map_err(|err| format!("HOME env var not set: {err}"))?;
    let base_path = Path::new(&home_dir)
        .join(".local")
        .join("share")
        .join("lutris");

    let banners_dir = base_path.join("banners");
    let covers_dir = base_path.join("coverart");

    let banners = list_files_in_dir(&banners_dir)?;
    let covers = list_files_in_dir(&covers_dir)?;

    Ok(LutrisArtFiles { banners, covers })
}

fn list_files_in_dir(dir: &Path) -> Result<Vec<String>, String> {
    if !dir.exists() {
        return Ok(Vec::new());
    }

    let entries = fs::read_dir(dir)
        .map_err(|err| format!("Failed to read directory {}: {err}", dir.display()))?;

    let mut files = Vec::new();
    for entry in entries {
        let entry =
            entry.map_err(|err| format!("Failed to iterate directory {}: {err}", dir.display()))?;
        let path = entry.path();
        if path.is_file() {
            files.push(path.to_string_lossy().into_owned());
        }
    }

    files.sort();
    Ok(files)
}

#[tauri::command]
fn read_image_base64(path: String) -> Result<String, String> {
    let path_ref = Path::new(&path);

    if !path_ref.exists() {
        return Err(format!("File not found: {}", path));
    }

    if !path_ref.is_file() {
        return Err(format!("Path is not a file: {}", path));
    }

    let bytes = fs::read(path_ref).map_err(|err| format!("Failed to read file {}: {err}", path))?;

    Ok(base64::engine::general_purpose::STANDARD.encode(bytes))
}

fn value_ref_to_json(value: ValueRef<'_>) -> Result<serde_json::Value, String> {
    Ok(match value {
        ValueRef::Null => serde_json::Value::Null,
        ValueRef::Integer(i) => serde_json::Value::from(i),
        ValueRef::Real(r) => match serde_json::Number::from_f64(r) {
            Some(number) => serde_json::Value::Number(number),
            None => serde_json::Value::String(r.to_string()),
        },
        ValueRef::Text(text) => {
            serde_json::Value::String(String::from_utf8_lossy(text).into_owned())
        }
        ValueRef::Blob(blob) => {
            let encoded = base64::engine::general_purpose::STANDARD.encode(blob);
            serde_json::Value::String(encoded)
        }
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            find_pga_db,
            list_lutris_art_files,
            read_image_base64
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
