pub mod apply_persistence_request;
pub mod load_dispatch_session_init_latest;

// 学習メモ：マクロの内部で、マクロが定義されている元のクレートのパスを使う場合は、$crateを使う必要がある。$crateは、マクロが定義されているクレートを指す特別な変数。マクロが定義されている元のクレートに定義されている型や関数を使用するためには、$crateを使って正しいパスを指定する必要がある。

#[macro_export]
macro_rules! test_todorailway_store {
    // $(,)?は、マクロの引数リストの最後にカンマがあってもなくてもよいことを意味する。これにより、マクロの呼び出し時に最後の引数の後にカンマを付けてもエラーにならない。
    (setup: $setup_store:expr) => {
        #[cfg(test)]
        mod test_apply_persistence_request {
            use super::*;
            use $crate::test_materials::TestDataFactory;
            use $crate::test_materials::cases::apply_persistence_request;

            #[tokio::test]
            async fn test_persist_snapshot() {
                let store = $setup_store();
                let factory = TestDataFactory::new();
                apply_persistence_request::persist_snapshot(
                    &store,
                    factory.create_schedule(),
                    factory.create_insert_dispatcher_snapshot_request(),
                )
                .await
                .unwrap();
            }

            #[tokio::test]
            async fn test_persist_full() {
                let store = $setup_store();
                let factory = TestDataFactory::new();
                apply_persistence_request::persist_full(
                    &store,
                    factory.create_schedule(),
                    factory.create_full_persistence_request(),
                )
                .await
                .unwrap();
            }

            #[tokio::test]
            async fn test_persist_elem_actual() {
                let store = $setup_store();
                let factory = TestDataFactory::new();
                apply_persistence_request::persist_elem_actual(
                    &store,
                    factory.create_schedule(),
                    factory.create_upsert_timeline_element_actual_request(),
                )
                .await
                .unwrap();
            }

            #[tokio::test]
            async fn test_persist_task_actual() {
                let store = $setup_store();
                let factory = TestDataFactory::new();
                apply_persistence_request::persist_task_actual(
                    &store,
                    factory.create_schedule(),
                    factory.create_upsert_task_completion_actual_request(),
                )
                .await
                .unwrap();
            }
        }
    };
}
