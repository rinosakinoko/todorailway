/// tauri::Appと、TodorailwayAppを区別するために、前者はapp,後者はtdrと略すことにする。
use tauri::{AppHandle, Emitter, Manager};

use todorailway_app::logic::actor::setup_actor;
use todorailway_contracts::{ActionExecutionStatus, ApiError};

use crate::tauri_store::TauriStore; // これをインポートすることで app.path() が使えるようになる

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

            // 2.1. AppActorのセットアップ
            let store = TauriStore::new(app_dir);
            let comp_notif = create_comp_notif(app.handle().clone());
            let (actor, handle) = setup_actor(store, comp_notif);

            // 2.2. AppActorを非同期タスクとして起動する
            tauri::async_runtime::spawn(async move {
                actor.run().await;
            });

            // 2.3. AppActorHandleをtauri::Appの状態として管理する
            // stateに関するドキュメント: https://tauri.app/develop/state-management
            app.manage(handle); // リモコンを共有

            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .invoke_handler(tauri::generate_handler![
            api::get_operation_info,
            api::action_from_form
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn create_comp_notif(
    app_handle: AppHandle,
) -> impl Fn(Result<ActionExecutionStatus, ApiError>) + Send + 'static {
    move |result: Result<_, _>| {
        // これが失敗するのはフロントが死んでいる時のみ。だからエラーは握りつぶして大丈夫。
        let result = match result {
            Ok(status) => status,
            Err(err) => ActionExecutionStatus::Failed { error: err },
        };
        let _ = app_handle.emit("pending_task_completed", result);
    }
}
