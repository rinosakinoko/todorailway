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
    tracing::warn!(event = "dev.fixture_injection.requested");
    let Some(mode) = seed_mode() else {
        tracing::warn!(
            event = "dev.fixture_injection.skipped",
            reason = "conditions_not_met"
        );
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
                        event = "dev.fixture_injection.failed",
                        error = ?e
                    );
                } else {
                    tracing::info!(event = "dev.fixture_injection.succeeded", seed = "seed_1");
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
