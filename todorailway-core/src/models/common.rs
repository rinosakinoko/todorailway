#[derive(Debug, Clone)]
pub enum TrainType {
    LimitedExpress,
    RapidExpress,
    Express,
    SemiExpress,
    Local,
    Extra,
}

#[derive(Debug, Clone)]
pub enum TimelineElementStatus {
    Idle,
    Running,
    Completed,
    Canceled,
}

#[derive(Debug, Clone)]
pub enum TaskStatus {
    Idle,
    Completed,
    Canceled,
}
