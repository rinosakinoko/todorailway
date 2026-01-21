mod commands;
mod database;
use database::sqlite_handlers::init_db;
use tauri::Manager; // これをインポートすることで app.path() が使えるようになる

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // appは、tauri::App型のインスタンス
            // このsetupメソッドに渡されたクロージャの処理は、アプリ起動時に毎回実行される！

            // app_data_dir はアプリ固有の設定やDBを置くのに最適な場所
            let app_dir = app
                .path()
                .app_data_dir()
                .map_err(|err| format!("Could not get app data dir: {}", err))?;

            init_db(&app_dir)?;

            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .invoke_handler(tauri::generate_handler![greet]) //この配列内にjsに渡す関数を入れよう！
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
