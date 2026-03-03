// pub struct DispatcherInfoBuilder {
//     schedule_id: Option<uuid::Uuid>,
//     schedule_name: Option<String>,
//     train_paths: Vec<TrainPathInfo>,
//     tasks: Vec<TaskInfo>,
// }

// impl DispatcherInfoBuilder {
//     pub fn new() -> Self {
//         Self {
//             schedule_id: None,
//             schedule_name: None,
//             train_paths: Vec::new(),
//             tasks: Vec::new(),
//         }
//     }

//     pub fn with_schedule_id(mut self, schedule_id: uuid::Uuid) -> Self {
//         self.schedule_id = Some(schedule_id);
//         self
//     }

//     pub fn with_schedule_name(mut self, schedule_name: String) -> Self {
//         self.schedule_name = Some(schedule_name);
//         self
//     }

//     pub fn with_train_paths(mut self, train_paths: Vec<TrainPathInfo>) -> Self {
//         self.train_paths = train_paths;
//         self
//     }

//     pub fn with_tasks(mut self, tasks: Vec<TaskInfo>) -> Self {
//         self.tasks = tasks;
//         self
//     }
// }

// impl Default for DispatcherInfoBuilder {
//     fn default() -> Self {
//         Self::new()
//     }
// }
