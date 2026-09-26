mod collections;
mod db;
mod decisions;
mod exports;
mod images;
mod passes;

use collections::{Collection, Photo};
use db::Db;
use decisions::{Decision, Verdict};
use exports::{Format, OnConflict, Outcome};
use images::{PhotoImages, PhotoMetadata};
use passes::{Participant, Pass};
use std::path::{Path, PathBuf};
use tauri::{Manager, State};
use tokio::sync::Semaphore;

/// The folder holding generated JPEGs, and a limit on how many RAW files are decoded at once.
struct ImageCache {
    dir: PathBuf,
    decoding: Semaphore,
}

type CommandResult<T> = Result<T, String>;

#[tauri::command]
fn list_collections(db: State<Db>) -> CommandResult<Vec<Collection>> {
    let conn = db.0.lock().unwrap();
    collections::list(&conn).map_err(|e| e.to_string())
}

/// What a folder would become as a Collection: its path, the Collection name and how many RAW files
/// it holds at the top level.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct FolderSummary {
    folder: String,
    name: String,
    raw_count: usize,
}

/// File extensions (lowercase) the app treats as RAW Photos.
#[tauri::command]
fn raw_extensions() -> Vec<&'static str> {
    collections::RAW_EXTENSIONS.to_vec()
}

/// Describes the folder that `path` is in, or `path` itself when it is a folder.
#[tauri::command]
fn inspect_folder(path: String) -> CommandResult<FolderSummary> {
    let path = Path::new(&path);
    let folder = if path.is_dir() { path } else { path.parent().ok_or("The file has no folder")? };
    let raw_count = collections::raw_files_in(folder).map_err(|e| e.to_string())?.len();
    Ok(FolderSummary {
        folder: folder.to_string_lossy().into_owned(),
        name: folder_name(folder),
        raw_count,
    })
}

fn folder_name(folder: &Path) -> String {
    folder
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| folder.display().to_string())
}

/// Creates a Collection from the RAW files at the top level of `folder`, named after the folder.
#[tauri::command]
fn create_collection_from_folder(db: State<Db>, folder: String) -> CommandResult<Collection> {
    let folder = Path::new(&folder);
    let files = collections::raw_files_in(folder).map_err(|e| e.to_string())?;
    if files.is_empty() {
        return Err(format!("No RAW files found in {}", folder.display()));
    }
    let name = folder_name(folder);
    let mut conn = db.0.lock().unwrap();
    collections::create(&mut conn, &name, &files).map_err(|e| e.to_string())
}

#[tauri::command]
fn collection_photos(db: State<Db>, collection_id: i64) -> CommandResult<Vec<Photo>> {
    let conn = db.0.lock().unwrap();
    collections::photos(&conn, collection_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn rename_collection(db: State<Db>, collection_id: i64, name: String) -> CommandResult<()> {
    collections::rename(&db.0.lock().unwrap(), collection_id, &name)
}

/// Deletes a Collection with its Passes and Decisions; RAW files on disk are untouched.
#[tauri::command]
fn delete_collection(db: State<Db>, collection_id: i64) -> CommandResult<()> {
    collections::delete(&db.0.lock().unwrap(), collection_id).map_err(|e| e.to_string())
}

/// Appends Photos to a Pass, skipping ones it already has; returns the updated Pass.
#[tauri::command]
fn add_photos_to_pass(db: State<Db>, pass_id: i64, photo_ids: Vec<i64>) -> CommandResult<Pass> {
    passes::add_photos(&mut db.0.lock().unwrap(), pass_id, &photo_ids)
}

/// Removes Photos from a Pass with their Decisions in it; returns the updated Pass.
#[tauri::command]
fn remove_photos_from_pass(db: State<Db>, pass_id: i64, photo_ids: Vec<i64>) -> CommandResult<Pass> {
    passes::remove_photos(&mut db.0.lock().unwrap(), pass_id, &photo_ids)
}

#[tauri::command]
fn rename_pass(db: State<Db>, pass_id: i64, name: String) -> CommandResult<()> {
    passes::rename(&db.0.lock().unwrap(), pass_id, &name)
}

#[tauri::command]
fn delete_pass(db: State<Db>, pass_id: i64) -> CommandResult<()> {
    passes::delete(&db.0.lock().unwrap(), pass_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_passes(db: State<Db>) -> CommandResult<Vec<Pass>> {
    passes::list(&db.0.lock().unwrap())
}

/// Creates a Pass in a Collection over `photo_ids`, or over all its Original Negatives when omitted.
/// A missing or blank `name` becomes "Pass N"; `persons_from` names a Pass whose Persons join it.
#[tauri::command]
fn create_pass(
    db: State<Db>,
    collection_id: i64,
    photo_ids: Option<Vec<i64>>,
    name: Option<String>,
    persons_from: Option<i64>,
) -> CommandResult<Pass> {
    let mut conn = db.0.lock().unwrap();
    let photo_ids = match photo_ids {
        Some(ids) => ids,
        None => collections::photos(&conn, collection_id)
            .map_err(|e| e.to_string())?
            .into_iter()
            .map(|photo| photo.id)
            .collect(),
    };
    passes::create(&mut conn, collection_id, &photo_ids, name.as_deref(), persons_from)
}

#[tauri::command]
fn pass_photos(db: State<Db>, pass_id: i64) -> CommandResult<Vec<Photo>> {
    passes::photos(&db.0.lock().unwrap(), pass_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn add_person(db: State<Db>, pass_id: i64, name: String) -> CommandResult<Participant> {
    passes::add_person(&db.0.lock().unwrap(), pass_id, &name)
}

#[tauri::command]
fn remove_person(db: State<Db>, participant_id: i64) -> CommandResult<()> {
    passes::remove_person(&db.0.lock().unwrap(), participant_id)
}

#[tauri::command]
fn pass_decisions(db: State<Db>, pass_id: i64) -> CommandResult<Vec<Decision>> {
    decisions::of_pass(&db.0.lock().unwrap(), pass_id).map_err(|e| e.to_string())
}

/// Records a Participant's verdict on a Photo; a null verdict clears it back to Undecided.
#[tauri::command]
fn set_decision(db: State<Db>, participant_id: i64, photo_id: i64, verdict: Option<Verdict>) -> CommandResult<()> {
    decisions::set(&db.0.lock().unwrap(), participant_id, photo_id, verdict)
}

fn photo_path(db: &Db, photo_id: i64) -> CommandResult<PathBuf> {
    let conn = db.0.lock().unwrap();
    collections::photo_path(&conn, photo_id).map_err(|e| e.to_string())
}

/// Returns the cached thumbnail and preview JPEGs of a Photo, generating them on first request.
#[tauri::command]
async fn photo_images(
    db: State<'_, Db>,
    cache: State<'_, ImageCache>,
    photo_id: i64,
) -> CommandResult<PhotoImages> {
    let raw_path = photo_path(&db, photo_id)?;
    let _permit = cache.decoding.acquire().await.map_err(|e| e.to_string())?;
    let dir = cache.dir.clone();
    tauri::async_runtime::spawn_blocking(move || images::ensure(&dir, photo_id, &raw_path))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn photo_metadata(db: State<'_, Db>, photo_id: i64) -> CommandResult<PhotoMetadata> {
    let raw_path = photo_path(&db, photo_id)?;
    tauri::async_runtime::spawn_blocking(move || images::metadata(&raw_path))
        .await
        .map_err(|e| e.to_string())?
}

/// Exports one Photo into `folder`; with `on_conflict` "ask", a name clash is reported, not resolved.
#[tauri::command]
async fn export_photo(
    db: State<'_, Db>,
    cache: State<'_, ImageCache>,
    photo_id: i64,
    folder: String,
    format: Format,
    on_conflict: OnConflict,
) -> CommandResult<Outcome> {
    let raw_path = photo_path(&db, photo_id)?;
    let _permit = cache.decoding.acquire().await.map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || exports::export(&raw_path, Path::new(&folder), format, on_conflict))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // CONSENSUS_DATA_DIR points the database and cache at another folder, e.g. to try things
            // out without touching the real library.
            let override_dir = std::env::var_os("CONSENSUS_DATA_DIR").map(PathBuf::from);
            let data_dir = match &override_dir {
                Some(dir) => dir.clone(),
                None => app.path().app_data_dir()?,
            };
            std::fs::create_dir_all(&data_dir)?;
            let conn = db::open(&data_dir.join("consensus.sqlite"))?;
            app.manage(Db(std::sync::Mutex::new(conn)));
            let cache_dir = match &override_dir {
                Some(dir) => dir.join("cache"),
                None => app.path().app_cache_dir()?,
            };
            app.asset_protocol_scope().allow_directory(&cache_dir, true)?;
            let parallel_decodes = std::thread::available_parallelism().map_or(4, |n| n.get());
            app.manage(ImageCache { dir: cache_dir, decoding: Semaphore::new(parallel_decodes) });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_collections,
            raw_extensions,
            inspect_folder,
            create_collection_from_folder,
            collection_photos,
            photo_images,
            photo_metadata,
            list_passes,
            create_pass,
            pass_photos,
            add_person,
            remove_person,
            pass_decisions,
            set_decision,
            rename_collection,
            delete_collection,
            delete_pass,
            rename_pass,
            add_photos_to_pass,
            remove_photos_from_pass,
            export_photo
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
