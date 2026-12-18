mod commands;

use std::sync::Mutex;
use std::time::Duration;

use dejapply_core::{ChangeWatcher, DataDir, Store};
use tauri::{AppHandle, Emitter, Manager};

pub(crate) struct AppState {
    pub store: Mutex<Store>,
}

/// Event sent to the UI when another process (the MCP server) changes the database.
const DB_CHANGED: &str = "db-changed";

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default();
    // Launching the installed app again focuses the open window instead of starting a second
    // one. Dev builds skip this so `pnpm dev` can run next to the installed app.
    if !cfg!(debug_assertions) {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }));
    }
    builder
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            let data_dir = DataDir::resolve()?;
            let store = Store::open(data_dir.clone())?;
            let watcher = ChangeWatcher::open(&data_dir)?;
            app.manage(AppState {
                store: Mutex::new(store),
            });
            watch_database(app.handle().clone(), watcher);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::sync_positions,
            commands::list_positions,
            commands::add_position,
            commands::dismiss_position,
            commands::open_position,
            commands::search_applications,
            commands::get_application,
            commands::add_timeline_event,
            commands::open_resume_file,
            commands::open_posting,
            commands::get_profile,
            commands::update_profile_basics,
            commands::save_profile_item,
            commands::delete_profile_item,
            commands::move_profile_item,
            commands::list_resumes,
            commands::get_resume,
            commands::create_resume,
            commands::update_resume,
            commands::delete_resume,
            commands::profile_resume_content,
            commands::list_templates,
            commands::render_resume_preview,
            commands::export_resume_pdf,
            commands::resume_ats_text,
            commands::save_resume_pdf,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// Polls SQLite's data_version, which changes when another connection commits, and tells
/// the UI to refetch. Cheap: one pragma read per second.
fn watch_database(app: AppHandle, mut watcher: ChangeWatcher) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_secs(1));
            match watcher.changed() {
                Ok(true) => {
                    let _ = app.emit(DB_CHANGED, ());
                }
                Ok(false) => {}
                Err(err) => log::warn!("database watch failed: {err}"),
            }
        }
    });
}
