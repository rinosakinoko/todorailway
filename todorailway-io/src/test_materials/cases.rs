pub mod apply_dispatch_persistence_request;
pub mod archive_schedule;
pub mod delete;
pub mod load;
pub mod load_dispatch_session_init;
pub mod save;
pub mod schedule_is_editing;
pub mod template_train_path_is_editing;
pub mod upsert;
// 学習メモ：マクロの内部で、マクロが定義されている元のクレートのパスを使う場合は、$crateを使う必要がある。$crateは、マクロが定義されているクレートを指す特別な変数。マクロが定義されている元のクレートに定義されている型や関数を使用するためには、$crateを使って正しいパスを指定する必要がある。

// 学習メモ：`#[doc(hidden)]`を付与すると、APIドキュメントや入力補完に表示されなくなる。

#[doc(hidden)]
#[macro_export]
macro_rules! __test_cases {
    ($setup_store:expr, $($test_name:ident),+ $(,)?) => {
            // $(,)?は、マクロの引数リストの最後にカンマがあってもなくてもよいことを意味する。これにより、マクロの呼び出し時に最後の引数の後にカンマを付けてもエラーにならない。忘れずに記述しよう！！これのせいでカンマを付けてエラーが出まくって原因特定に時間がかかった

            // 学習メモ：$crate::__paste の $crate は、必ず**クレートのルート（根底）**を指すので、use paste::paste as __paste;は、lib.rsに記述する
        $crate::__paste! {
            $(
                #[tokio::test]
                async fn [<test_ $test_name>]() {
                    let store = $setup_store();
                    $test_name(&store).await.unwrap();
                }
            )+
        }
    };
}

#[macro_export]
macro_rules! test_todorailway_store {
    (setup: $setup_store:expr) => {
        #[cfg(test)]
        mod test_apply_dispatch_persistence_request {
            use super::*;
            use $crate::test_materials::cases::apply_dispatch_persistence_request::*;

            $crate::__test_cases!(
                $setup_store,
                persist_2_events,
                keep_event_sequence_even_occurred_at_same,
            );
        }

        #[cfg(test)]
        mod test_load_dispatch_session_init {
            use super::*;
            use $crate::test_materials::cases::load_dispatch_session_init::*;

            $crate::__test_cases!(
                $setup_store,
                archived_schedule_is_not_loadable,
                load_latest_version_schedule,
                return_not_fount_when_schedule_is_not_existing,
            );
        }

        #[cfg(test)]
        mod test_archive_schedule {
            use super::*;
            use $crate::test_materials::cases::archive_schedule::*;

            $crate::__test_cases!(
                $setup_store,
                archived_schedule_has_indempotent_behavior,
                without_version_archives_all_versions,
            );
        }

        #[cfg(test)]
        mod test_save {
            use super::*;
            use $crate::test_materials::cases::save::*;

            $crate::__test_cases!(
                $setup_store,
                old_version_schedule_get_archived_after_new_one_saved,
                save_schedule_happy_path,
                save_schedule_with_same_version_fails,
                save_schedule_with_old_version_fails,
                already_archived_schedule_is_not_saved_again,
            );
        }

        #[cfg(test)]
        mod test_upsert {
            use super::*;
            use $crate::test_materials::cases::upsert::*;

            $crate::__test_cases!(
                $setup_store,
                upsert_new_draft_schedule,
                upsert_existing_draft_schedule,
                upsert_new_draft_template_schedule,
                upsert_existing_draft_template_schedule,
                upsert_new_draft_template_train_path,
                upsert_existing_draft_template_train_path,
                upsert_new_template_train_path,
                upsert_existing_template_train_path,
                upsert_new_template_schedule,
                upsert_existing_template_schedule,
            );
        }

        #[cfg(test)]
        mod test_delete {
            use super::*;
            use $crate::test_materials::cases::delete::*;

            $crate::__test_cases!(
                $setup_store,
                delete_draft_schedule_success,
                error_when_delete_not_existing_draft_schedule,
                delete_draft_template_schedule_success,
                error_when_delete_not_existing_draft_template_schedule,
                delete_draft_template_train_path_success,
                error_when_delete_not_existing_draft_template_train_path,
                delete_template_schedule_success,
                error_when_delete_not_existing_template_schedule,
                delete_template_train_path_success,
                error_when_delete_not_existing_template_train_path,
                delete_schedule_at_every_version,
                delete_schedule_success,
                error_when_delete_not_existing_schedule,
            );
        }

        #[cfg(test)]
        mod test_load {
            use super::*;
            use $crate::test_materials::cases::load::*;

            $crate::__test_cases!(
                $setup_store,
                // schedule
                does_not_load_archived_schedule,
                error_when_load_not_existing_schedule,
                load_latest_version_schedule,
                load_schedule_success,
                // schedule_force
                error_when_load_schedule_with_not_existing_id,
                error_when_load_schedule_with_not_existing_version,
                load_schedule_force_with_version_success,
                load_schedule_force_without_version_success,
                // template_schedule
                error_when_load_not_existing_template_schedule,
                load_template_schedule_success,
                // template_train_path
                error_when_load_not_existing_template_train_path,
                load_template_train_path_success,
                // draft_schedule
                error_when_load_not_existing_draft_schedule,
                load_draft_schedule_success,
                // draft_template_schedule
                error_when_load_not_existing_draft_template_schedule,
                load_draft_template_schedule_success,
                // draft_template_train_path
                error_when_load_not_existing_draft_template_train_path,
                load_draft_template_train_path_success,
                // schedule_list
                load_schedule_list_works,
                return_empty_list_when_no_schedules,
                return_latest_version_schedules_only_in_list,
                return_not_archived_schedules_only_in_list,
                // template_schedule_list
                load_template_schedule_list_works,
                return_empty_list_when_no_template_schedules,
                // template_train_path_list
                load_template_train_path_list_works,
                return_empty_list_when_no_template_train_paths,
                // draft_schedule_list
                load_draft_schedule_list_works,
                return_empty_list_when_no_draft_schedules,
                // draft_template_schedule_list
                load_draft_template_schedule_list_works,
                return_empty_list_when_no_draft_template_schedules,
                // draft_template_train_path_list
                load_draft_template_train_path_list_works,
                return_empty_list_when_no_draft_template_train_paths,
                // execution_meta_vec
                load_execution_metas_in_range,
                load_execution_metas_should_sorted_by_started_at,
                // schedule_execution_by_execution_id
                load_all_execution_events_by_execution_id,
                // schedule_execution_by_schedule_id
                load_all_execution_events_by_schedule_id,
                load_latest_without_version_specified,
            );
        }

        #[cfg(test)]
        mod test_schedule_is_editing {

            use super::*;
            use $crate::test_materials::cases::schedule_is_editing::*;

            $crate::__test_cases!(
                $setup_store,
                return_draft_id_when_draft_schedule_with_specified_id_is_existing,
                return_none_when_draft_schedule_with_specified_id_is_not_existing,
            );
        }

        #[cfg(test)]
        mod test_template_train_path_is_editing {

            use super::*;
            use $crate::test_materials::cases::template_train_path_is_editing::*;

            $crate::__test_cases!(
                $setup_store,
                return_draft_id_when_draft_template_train_path_with_specified_id_is_existing,
                return_none_when_draft_template_train_path_with_specified_id_is_not_existing,
            );
        }
    };
}
