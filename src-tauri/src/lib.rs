mod collections;
mod db;

use collections::{Collection, Photo};
use db::Db;
use std::path::Path;
use tauri::{Manager, State};

type CommandResult<T> = Result<T, String>;

#[tauri::command]
fn list_collections(db: State<Db>) -> CommandResult<Vec<Collection>> {
    let conn = db.0.lock().unwrap();
    collections::list(&conn).map_err(|e| e.to_string())
}

/// Creates a Collection from the RAW files at the top level of `folder`, named after the folder.
#[tauri::command]
fn create_collection_from_folder(db: State<Db>, folder: String) -> CommandResult<Collection> {
    let folder = Path::new(&folder);
    let files = collections::raw_files_in(folder).map_err(|e| e.to_string())?;
    if files.is_empty() {
        return Err(format!("No RAW files found in {}", folder.display()));
    }
    let name = folder
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| folder.display().to_string());
    let mut conn = db.0.lock().unwrap();
    collections::create(&mut conn, &name, &files).map_err(|e| e.to_string())
}

#[tauri::command]
fn collection_photos(db: State<Db>, collection_id: i64) -> CommandResult<Vec<Photo>> {
    let conn = db.0.lock().unwrap();
    collections::photos(&conn, collection_id).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            let conn = db::open(&data_dir.join("consensus.sqlite"))?;
            app.manage(Db(std::sync::Mutex::new(conn)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_collections,
            create_collection_from_folder,
            collection_photos
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
