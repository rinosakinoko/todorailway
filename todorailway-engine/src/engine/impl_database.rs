use todorailway_contracts::{
    self as cont, ScheduleList, TemplateScheduleList, TemplateTrainPathList,
};
use todorailway_io::DeleteOpType;

use crate::adapter::{
    try_schedule_list_io_to_contract, try_template_schedule_list_io_to_contract,
    try_template_train_path_list_io_to_contract,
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
            C::FetchAllAvailable => {}
        };

        let io_list = self
            .store
            .load_schedule_list()
            .await
            .map_err_into_engine(op)?;
        try_schedule_list_io_to_contract(io_list)
    }

    #[instrument(level = tracing::Level::INFO, name = "engine.apply_template_schedule_database_command.requested", skip(self), fields( command = %command.kind_str(), layer = "engine"))]
    pub async fn apply_template_schedule_database_command(
        &mut self,
        command: cont::TemplateScheduleDatabaseCommand,
    ) -> Result<TemplateScheduleList, EngineError> {
        type C = cont::TemplateScheduleDatabaseCommand;
        let op = EngineOp::TemplateScheduleDatabaseCommand;

        // side effect
        match command {
            C::FetchAll => {}
            C::Delete {
                template_schedule_id,
            } => {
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
            C::FetchAll => {}
            C::Delete {
                template_train_path_id,
            } => {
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
}
