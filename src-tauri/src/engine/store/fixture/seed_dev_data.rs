use chrono::{DateTime, Utc};
use tauri::async_runtime;
use todorailway_engine::test_fixture::seed_1_fixture::seed_1_fixture;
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
        SeedMode::InsertIfEmpty { seed_number: _ } => {}
        SeedMode::ForceInsert { seed_number: 1 } => {
            let schedule = seed_1_fixture(base_time());
            async_runtime::spawn(async move {
                let result = handler.save_instance_schedule(schedule).await;

                if let Err(e) = result {
                    tracing::error!(
                        "DEV SEED: ダミーデータの投入に失敗しました。エラー: {:?}",
                        e
                    );
                } else {
                    tracing::info!("DEV SEED: ダミーデータ(seed_1)の投入に成功しました。");
                }
            });
        }
        SeedMode::Reset => {
            unimplemented!()
        }
        _ => {
            unimplemented!()
        }
    }
}

fn base_time() -> DateTime<Utc> {
    Utc::now()
}

#[derive(Debug, Clone, Copy)]
enum SeedMode {
    InsertIfEmpty { seed_number: i64 },
    ForceInsert { seed_number: i64 },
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
        Ok("force") => Some(SeedMode::ForceInsert { seed_number: 1 }),
        _ => Some(SeedMode::InsertIfEmpty { seed_number: 1 }),
    }
}
