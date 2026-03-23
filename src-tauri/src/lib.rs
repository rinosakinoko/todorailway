/// tauri::Appと、TodorailwayAppを区別するために、前者はapp,後者はtdrと略すことにする。
use tauri::Manager;
use todorailway_app::TodorailwayApp;
use tokio::sync::mpsc;

use crate::{actor::AppActorHandle, tauri_store::TauriStore}; // これをインポートすることで app.path() が使えるようになる

pub mod actor;
pub mod api;
pub mod tauri_store;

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

            // 2. AppActorを起動する
            // stateに関するドキュメント: https://tauri.app/develop/state-management

            // 2.1. TodorailwayAppのインスタンスを作成
            let tdr = TodorailwayApp::new(TauriStore::new(app_dir));

            // 2.2. AppActorと通信するためのチャネルを作成
            let (tx1, rs) = mpsc::channel(32);
            let tx2 = tx1.clone();

            // 2.3. AppActorを非同期タスクとして起動する
            tauri::async_runtime::spawn(async move {
                actor::AppActor::new(tdr, rs, tx2).run().await;
            });

            // 2.4. AppActorHandleを作成して、tauri::Appの状態として管理する
            app.manage(AppActorHandle { tx: tx1 }); // リモコンを共有

            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .invoke_handler(tauri::generate_handler![
            api::get_operation_info,
            api::action_from_command
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
