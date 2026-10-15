use todorailway_contracts::{
    self as cont, ScheduleList, TemplateScheduleList, TemplateTrainPathList,
};
use todorailway_io::DeleteOpType;
use todorailway_types::ScheduleId;

use crate::adapter::{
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
}

fn check_if_db_is_mutable(session: &Option<Session>, op: EngineOp) -> Result<(), EngineError> {
    if session.is_some() {
        return Err(InvalidSequenceError::DBMutationBlockedBySession.into_engine_error(op));
    }
    Ok(())
}
