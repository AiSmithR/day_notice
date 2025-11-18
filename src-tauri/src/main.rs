#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use tauri::{Manager, WindowEvent};

fn main() {
    tauri::Builder::default()
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let _ = window.hide();
                api.prevent_close();
            }
        })
        .setup(|app| {
            let handle = app.handle();
            let data_dir = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            let db_path = data_dir.join("daily_reminder.db");
            let db_res = tauri::async_runtime::block_on(async {
                crate::infra::db::Db::connect_file(&db_path).await
            });
            let db = match db_res { Ok(d) => d, Err(e) => return Err(Box::new(e)) };
            let db_clone = db.clone();
            handle.manage(AppState{ db });
            crate::infra::scheduler::start(handle.clone(), db_clone);
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.show();
                let _ = win.set_focus();
            }
            Ok(())
        })
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_log::Builder::default().level(log::LevelFilter::Info).build())
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.show();
                let _ = win.set_focus();
            }
        }))
        .invoke_handler(tauri::generate_handler![
            app::commands::app_version,
            app::commands::list_reminders,
            app::commands::create_reminder,
            app::commands::remove_reminder,
            app::commands::update_reminder,
            app::commands::get_settings,
            app::commands::save_settings,
            app::commands::list_fire_logs,
            app::commands::clear_fire_logs,
            app::commands::complete_reminder,
            app::commands::snooze_reminder,
            app::commands::set_reminder_enabled,
            app::commands::next_reminder_preview
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application")
}

mod app;
mod domain;
mod infra;

pub struct AppState { pub db: crate::infra::db::Db }