pub mod apply_persistence_request;
pub mod archive_instance_schedule;
pub mod load_dispatch_session_init_latest;
// 学習メモ：マクロの内部で、マクロが定義されている元のクレートのパスを使う場合は、$crateを使う必要がある。$crateは、マクロが定義されているクレートを指す特別な変数。マクロが定義されている元のクレートに定義されている型や関数を使用するためには、$crateを使って正しいパスを指定する必要がある。

#[macro_export]
macro_rules! test_todorailway_store {
    // $(,)?は、マクロの引数リストの最後にカンマがあってもなくてもよいことを意味する。これにより、マクロの呼び出し時に最後の引数の後にカンマを付けてもエラーにならない。
    (setup: $setup_store:expr) => {
        #[cfg(test)]
        mod test_apply_persistence_request {
            use super::*;
            use $crate::test_materials::cases::apply_persistence_request;

            #[tokio::test]
            async fn test_persist_snapshot() {
                let store = $setup_store();
                apply_persistence_request::persist_snapshot(&store)
                .await
                .unwrap();
            }

            #[tokio::test]
            async fn test_persist_full() {
                let store = $setup_store();
                apply_persistence_request::persist_full(&store)
                .await
                .unwrap();
            }

            #[tokio::test]
            async fn test_persist_elem_actual() {
                let store = $setup_store();
                apply_persistence_request::persist_elem_actual(&store)
                .await
                .unwrap();
            }

            #[tokio::test]
            async fn test_persist_task_actual() {
                let store = $setup_store();
                apply_persistence_request::persist_task_actual(&store)
                .await
                .unwrap();
            }
        }

        #[cfg(test)]
        mod test_load_dispatch_session_init_latest {
            use super::*;
            use $crate::test_materials::cases::load_dispatch_session_init_latest;

            #[tokio::test]
            async fn test_next_available_schedule_means_the_schedule_that_is_not_archived_and_has_the_earliest_start_time() {
                let store = $setup_store();
                load_dispatch_session_init_latest::next_available_schedule_means_the_schedule_that_is_not_archived_and_has_the_earliest_start_time(&store)
                .await
                .unwrap();
            }

            #[tokio::test]
            async fn test_restorable_when_both_actual_and_snapshot_exist(){
                let store = $setup_store();
                load_dispatch_session_init_latest::restorable_when_both_actual_and_snapshot_exist(&store)
                .await
                .unwrap();
            }

            #[tokio::test]
            async fn test_schedule_without_restoration_when_neither_actual_nor_snapshot_exist(){
                let store = $setup_store();
                load_dispatch_session_init_latest::schedule_without_restoration_when_neither_actual_nor_snapshot_exist(&store)
                .await
                .unwrap();
            }

            #[tokio::test]
            async fn test_schedule_without_restoration_when_only_snapshot_exists(){
                let store = $setup_store();
                load_dispatch_session_init_latest::schedule_without_restoration_when_only_snapshot_exists(&store)
                .await
                .unwrap();
            }

            #[tokio::test]
            async fn test_broken_data_detected_when_only_actual_exists(){
                let store = $setup_store();
                load_dispatch_session_init_latest::broken_data_detected_when_only_actual_exists(&store)
                .await
                .unwrap();
            }
        }

        #[cfg(test)]
        mod test_archive_instance_schedule{
            use super::*;
             use
            $crate::test_materials::cases::archive_instance_schedule;
            #[tokio::test]
            async fn test_archived_schedule_is_not_loaded_as_next_available_schedule(){
                let store = $setup_store();
                archive_instance_schedule::archived_schedule_is_not_loaded_as_next_available_schedule(&store)
                .await
                .unwrap();
            }

            #[tokio::test]
            async fn test_archived_schedule_has_indempotent_behavior(){
                let store = $setup_store();
                archive_instance_schedule::archived_schedule_has_indempotent_behavior(&store)
                .await
                .unwrap();
            }
        }
    };
}
