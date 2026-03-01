/// tauri::Appと、TodorailwayAppを区別するために、前者はapp,後者はtdrと略すことにする。
use std::sync::Mutex;

use tauri::Manager;
use todorailway_app::TodorailwayApp; // これをインポートすることで app.path() が使えるようになる

pub mod commands;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // appは、tauri::App型のインスタンス
            // このsetupメソッドに渡されたクロージャの処理は、アプリ起動時に毎回実行される！

            // 1. アプリが使用するデータディレクトリのパスを取得
            // app_data_dir はアプリ固有の設定やDBを置くのに最適な場所
            let app_dir = app
                .path()
                .app_data_dir()
                .map_err(|err| format!("Could not get app data dir: {}", err))?;

            // 2. TodorailwayAppの共有状態を登録
            // stateに関するドキュメント: https://tauri.app/develop/state-management/
            app.manage(Mutex::new(TodorailwayApp::new()));

            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .invoke_handler(tauri::generate_handler![
            commands::init_schedule_for_now,
            commands::activate_first_path,
            commands::start_first_element,
            commands::finish_current_element,
            commands::proceed_to_next_element,
            commands::finish_current_path,
            commands::proceed_to_next_path,
            commands::get_schedule,
            commands::get_active_path,
            commands::get_active_element,
            commands::kill_dispatcher,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
