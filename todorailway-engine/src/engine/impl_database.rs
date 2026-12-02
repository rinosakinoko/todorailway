use todorailway_contracts::{
    self as cont, ScheduleList, TemplateScheduleList, TemplateTrainPathList,
};
use todorailway_io::DeleteOpType;

use uuid::Uuid;

use crate::adapter::{
    draft_schedule_io_to_contract_view, draft_template_train_path_io_to_contract_view,
    schedule_io_to_contract_view, template_train_path_io_to_contract_view,
    try_draft_schedule_list_io_to_contract, try_draft_template_schedule_list_io_to_contract,
    try_draft_template_train_path_list_io_to_contract, try_schedule_list_io_to_contract,
    try_template_schedule_list_io_to_contract, try_template_train_path_list_io_to_contract,
};

use super::*;

impl TodorailwayEngine {
    #[instrument(level = tracing::Level::INFO, name = "engine.apply_schedule_database_command.requested", skip(self), fields( command = %command.kind_str(), layer = "engine"))]
    pub async fn apply_schedule_database_command(
        &mut self,
        command: cont::ScheduleDatabaseCommand,
    ) -> Result<ScheduleList, EngineError> {
        type C = cont::ScheduleDatabaseCommand;
        let op = EngineOp::ScheduleDatabaseCommand;

        // side effect
        match command {
            // 不変操作
            C::FetchAllAvailable => {}
        };

        let io_list = self
            .store
            .load_schedule_list()
            .await
            .map_err_into_engine(op)?;
        try_schedule_list_io_to_contract(io_list)
    }

    // #[instrument(level = tracing::Level::INFO, name = "engine.load_schedule.requested", skip(self), fields( schedule_id = %schedule_id, layer = "engine"))]
    // pub async fn load_schedule(
    //     &mut self,
    //     schedule_id: ScheduleId,
    // ) -> Result<cont::ScheduleView, EngineError> {
    //     let op = EngineOp::LoadSchedule;
    //     let io_schedule = self
    //         .store
    //         .load_schedule(&schedule_id.to_string())
    //         .await
    //         .map_err_into_engine(op)?;
    //     Ok(io_schedule)
    // }

    #[instrument(level = tracing::Level::INFO, name = "engine.apply_template_schedule_database_command.requested", skip(self), fields( command = %command.kind_str(), layer = "engine"))]
    pub async fn apply_template_schedule_database_command(
        &mut self,
        command: cont::TemplateScheduleDatabaseCommand,
    ) -> Result<TemplateScheduleList, EngineError> {
        type C = cont::TemplateScheduleDatabaseCommand;
        let op = EngineOp::TemplateScheduleDatabaseCommand;

        // side effect
        match command {
            // 不変操作
            C::FetchAll => {}

            // 変更操作(sessionが存在する場合はエラー)
            C::Delete {
                template_schedule_id,
            } => {
                check_if_db_is_mutable(&self.session, op)?;
                self.store
                    .delete(DeleteOpType::TemplateSchedule {
                        template_schedule_id: template_schedule_id.to_string(),
                    })
                    .await
                    .map_err_into_engine(op)?;
            }
        };
        let io_list = self
            .store
            .load_template_schedule_list()
            .await
            .map_err_into_engine(op)?;
        try_template_schedule_list_io_to_contract(io_list)
    }

    #[instrument(level = tracing::Level::INFO, name = "engine.apply_template_train_path_database_command.requested", skip(self), fields( command = %command.kind_str(), layer = "engine"))]
    pub async fn apply_template_train_path_database_command(
        &mut self,
        command: cont::TemplateTrainPathDatabaseCommand,
    ) -> Result<TemplateTrainPathList, EngineError> {
        type C = cont::TemplateTrainPathDatabaseCommand;
        let op = EngineOp::TemplateTrainPathDatabaseCommand;

        // side effect
        match command {
            // 不変操作
            C::FetchAll => {}
            // 変更操作(sessionが存在する場合はエラー)
            C::Delete {
                template_train_path_id,
            } => {
                check_if_db_is_mutable(&self.session, op)?;
                self.store
                    .delete(DeleteOpType::TemplateTrainPath {
                        template_train_path_id: template_train_path_id.to_string(),
                    })
                    .await
                    .map_err_into_engine(op)?;
            }
        };
        let io_list = self
            .store
            .load_template_train_path_list()
            .await
            .map_err_into_engine(op)?;
        try_template_train_path_list_io_to_contract(io_list)
    }

    #[instrument(level = tracing::Level::INFO, name = "engine.apply_draft_schedule_database_command.requested", skip(self), fields( command = %command.kind_str(), layer = "engine"))]
    pub async fn apply_draft_schedule_database_command(
        &mut self,
        command: cont::DraftScheduleDatabaseCommand,
    ) -> Result<cont::DraftScheduleList, EngineError> {
        type C = cont::DraftScheduleDatabaseCommand;
        let op = EngineOp::DraftScheduleDatabaseCommand;

        // side effect
        match command {
            // 不変操作
            C::FetchAll => {}
            // 変更操作(sessionが存在する場合はエラー)
            C::Delete { draft_schedule_id } => {
                check_if_db_is_mutable(&self.session, op)?;
                self.store
                    .delete(DeleteOpType::DraftSchedule {
                        draft_schedule_id: draft_schedule_id.to_string(),
                    })
                    .await
                    .map_err_into_engine(op)?;
            }
        };
        let io_list = self
            .store
            .load_draft_schedule_list()
            .await
            .map_err_into_engine(op)?;
        try_draft_schedule_list_io_to_contract(io_list)
    }

    #[instrument(level = tracing::Level::INFO, name = "engine.apply_draft_template_schedule_database_command.requested", skip(self), fields( command = %command.kind_str(), layer = "engine"))]
    pub async fn apply_draft_template_schedule_database_command(
        &mut self,
        command: cont::DraftTemplateScheduleDatabaseCommand,
    ) -> Result<cont::DraftTemplateScheduleList, EngineError> {
        type C = cont::DraftTemplateScheduleDatabaseCommand;
        let op = EngineOp::DraftTemplateScheduleDatabaseCommand;

        // side effect
        match command {
            // 不変操作
            C::FetchAll => {}
            // 変更操作(sessionが存在する場合はエラー)
            C::Delete {
                draft_template_schedule_id,
            } => {
                check_if_db_is_mutable(&self.session, op)?;
                self.store
                    .delete(DeleteOpType::DraftTemplateSchedule {
                        draft_template_schedule_id: draft_template_schedule_id.to_string(),
                    })
                    .await
                    .map_err_into_engine(op)?;
            }
        };
        let io_list = self
            .store
            .load_draft_template_schedule_list()
            .await
            .map_err_into_engine(op)?;
        try_draft_template_schedule_list_io_to_contract(io_list)
    }

    #[instrument(level = tracing::Level::INFO, name = "engine.apply_draft_template_train_path_database_command.requested", skip(self), fields( command = %command.kind_str(), layer = "engine"))]
    pub async fn apply_draft_template_train_path_database_command(
        &mut self,
        command: cont::DraftTemplateTrainPathDatabaseCommand,
    ) -> Result<cont::DraftTemplateTrainPathList, EngineError> {
        type C = cont::DraftTemplateTrainPathDatabaseCommand;
        let op = EngineOp::DraftTemplateTrainPathDatabaseCommand;

        // side effect
        match command {
            // 不変操作
            C::FetchAll => {}
            // 変更操作(sessionが存在する場合はエラー)
            C::Delete {
                draft_template_train_path_id,
            } => {
                check_if_db_is_mutable(&self.session, op)?;
                self.store
                    .delete(DeleteOpType::DraftTemplateTrainPath {
                        draft_template_train_path_id: draft_template_train_path_id.to_string(),
                    })
                    .await
                    .map_err_into_engine(op)?;
            }
        };
        let io_list = self
            .store
            .load_draft_template_train_path_list()
            .await
            .map_err_into_engine(op)?;
        try_draft_template_train_path_list_io_to_contract(io_list)
    }

    #[instrument(level = tracing::Level::INFO, name = "engine.load_schedule.requested", skip(self), fields( schedule_id = %schedule_id, layer = "engine"))]
    pub async fn load_schedule(
        &mut self,
        schedule_id: Uuid,
    ) -> Result<cont::ScheduleView, EngineError> {
        let op = EngineOp::LoadSchedule;
        let io_schedule = self
            .store
            .load_schedule(&schedule_id.to_string())
            .await
            .map_err_into_engine(op)?;

        schedule_io_to_contract_view(io_schedule)
    }

    #[instrument(level = tracing::Level::INFO, name = "engine.load_draft_schedule.requested", skip(self), fields( draft_schedule_id = %draft_schedule_id, layer = "engine"))]
    pub async fn load_draft_schedule(
        &mut self,
        draft_schedule_id: Uuid,
    ) -> Result<cont::DraftScheduleView, EngineError> {
        let op = EngineOp::LoadDraftSchedule;
        let io = self
            .store
            .load_draft_schedule(&draft_schedule_id.to_string())
            .await
            .map_err_into_engine(op)?;

        draft_schedule_io_to_contract_view(io)
    }

    #[instrument(level = tracing::Level::INFO, name = "engine.load_template_train_path.requested", skip(self), fields( template_train_path_id = %template_train_path_id, layer = "engine"))]
    pub async fn load_template_train_path(
        &mut self,
        template_train_path_id: Uuid,
    ) -> Result<cont::TemplateTrainPathView, EngineError> {
        let op = EngineOp::LoadTemplateTrainPath;
        let io = self
            .store
            .load_template_train_path(&template_train_path_id.to_string())
            .await
            .map_err_into_engine(op)?;

        template_train_path_io_to_contract_view(io)
    }

    #[instrument(level = tracing::Level::INFO, name = "engine.load_draft_template_train_path.requested", skip(self), fields( draft_template_train_path_id = %draft_template_train_path_id, layer = "engine"))]
    pub async fn load_draft_template_train_path(
        &mut self,
        draft_template_train_path_id: Uuid,
    ) -> Result<cont::DraftTemplateTrainPathView, EngineError> {
        let op = EngineOp::LoadTemplateTrainPath;
        let io = self
            .store
            .load_draft_template_train_path(&draft_template_train_path_id.to_string())
            .await
            .map_err_into_engine(op)?;
        draft_template_train_path_io_to_contract_view(io)
    }
    // #[instrument(level = tracing::Level::INFO, name = "engine.load_execution_meta_vec.requested", skip(self), fields( search_start_unix_ms = %search_start_unix_ms, search_end_unix_ms = %search_end_unix_ms, layer = "engine"))]
    // pub async fn load_execution_meta_vec(
    //     &mut self,
    //     search_start_unix_ms: i64,
    //     search_end_unix_ms: i64,
    // ) -> Result<Vec<(cont::ScheduleExecutionMeta, cont::ScheduleView)>, EngineError> {
    //     let op = EngineOp::LoadExecutionMetaVec;
    //     let io_vec = self
    //         .store
    //         .load_schedule_execution_meta_vec(search_start_unix_ms, search_end_unix_ms)
    //         .await
    //         .map_err_into_engine(op)?;

    //     let mut result = Vec::new();
    //     for (io_meta, io_schedule) in io_vec {
    //         let meta = try_io_execution_into_core(io_meta.0, io_meta.1).map_err_into_engine(op)?;
    //         let schedule = try_io_schedule_into_mapping(io_schedule).map_err_into_engine(op)?;
    //         let meta_contract = cont::ScheduleExecutionMeta {
    //             schedule_id: meta.schedule_id,
    //             state: meta.state,
    //             started_at_unix_ms: meta.started_at_unix_ms,
    //             finished_at_unix_ms: meta.finished_at_unix_ms,
    //         };
    //         let schedule_contract =
    //             schedule_io_to_contract_view(schedule).map_err_into_engine(op)?;
    //         result.push((meta_contract, schedule_contract));
    //     }
    //     Ok(result)
    // }
}

fn check_if_db_is_mutable(session: &Option<Session>, op: EngineOp) -> Result<(), EngineError> {
    if session.is_some() {
        return Err(InvalidSequenceError::DBMutationBlockedBySession.into_engine_error(op));
    }
    Ok(())
}
