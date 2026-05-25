use chrono::{DateTime, Utc};
use tauri::async_runtime;
use todorailway_engine::test_fixture::io_schedule::schedule_2path_each_1elem_set_2tasks_each_seg;
use todorailway_io::TodorailwayStore;

use crate::engine::store::handler::StoreHandler;

/// 安全に使うコツ
/// - 「デバッグ時だけ」
/// - 「明示的にONにした時だけ」
/// - 「一度入れたら分かる」
pub(crate) fn seed_dev_data(handler: StoreHandler) {
    tracing::warn!("DEV SEED: 開発用のダミーデータを投入します。");
    let Some(mode) = seed_mode() else {
        tracing::warn!("DEV SEED: 条件を満たさないため、ダミーデータの投入をスキップします。");
        return;
    };

    match mode {
        SeedMode::InsertIfEmpty => {}
        SeedMode::ForceInsert => {
            let schedule = schedule_2path_each_1elem_set_2tasks_each_seg(base_time());
            async_runtime::spawn(async move {
                let result = handler.save_instance_schedule(schedule).await;

                if let Err(e) = result {
                    tracing::error!(
                        "DEV SEED: ダミーデータの投入に失敗しました。エラー: {:?}",
                        e
                    );
                } else {
                    tracing::info!("DEV SEED: ダミーデータの投入に成功しました。");
                }
            });
        }
        SeedMode::Reset => {
            unimplemented!()
        }
    }
}

fn base_time() -> DateTime<Utc> {
    DateTime::parse_from_rfc3339("2024-01-01T00:00:00Z")
        .unwrap()
        .with_timezone(&Utc)
}

#[derive(Debug, Clone, Copy)]
enum SeedMode {
    InsertIfEmpty,
    ForceInsert,
    Reset,
}

fn seed_mode() -> Option<SeedMode> {
    if !cfg!(debug_assertions) {
        return None;
    }
    if !cfg!(feature = "dev_fixtures") {
        return None;
    }
    if std::env::var("TODORAILWAY_SEED").as_deref() != Ok("1") {
        return None;
    }

    match std::env::var("TODORAILWAY_SEED_MODE").as_deref() {
        Ok("reset") => Some(SeedMode::Reset),
        Ok("force") => Some(SeedMode::ForceInsert),
        _ => Some(SeedMode::InsertIfEmpty),
    }
}
