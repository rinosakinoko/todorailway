use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use uuid::Uuid;

use crate::commands::type_schedule_manager::{SegmentStatus, TaskStatus, TypeName};

// ==========================================================
// 1. マスターレイヤー
// ==========================================================

#[derive(Debug, Clone)]
pub struct MasterSchedule {
    pub id: Uuid,
    pub schedule_name: String,
    pub note: Option<String>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub struct MasterStaff {
    pub id: Uuid,
    pub staff_name: String,
    pub type_name: TypeName,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub struct MasterSegment {
    pub id: Uuid,
    pub segment_name: String,
    pub note: Option<String>,
    pub start_time: Option<NaiveTime>, // Masterの計画段階ではNativeTime
    pub end_time: Option<NaiveTime>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub struct MasterScheduleStaffLink {
    pub id: Uuid,
    pub schedule_id: Uuid,
    pub staff_id: Uuid,
    pub display_order: i32,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub struct MasterStaffSegmentLink {
    pub id: Uuid,
    pub staff_id: Uuid,
    pub segment_id: Uuid,
    pub display_order: i32,
    pub updated_at: Option<DateTime<Utc>>,
}

// ==========================================================
// 2. インスタンスレイヤー
// ==========================================================

#[derive(Debug, Clone)]
pub struct InstanceSchedule {
    pub id: Uuid,
    pub schedule_name: String,
    pub note: Option<String>,
    pub active_date: NaiveDate,
    pub is_archived: bool,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub struct InstanceStaff {
    pub id: Uuid,
    pub staff_name: String,
    pub type_name: TypeName,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub struct InstanceSegment {
    pub id: Uuid,
    pub segment_name: String,
    pub note: Option<String>,
    pub planned_start_time: Option<DateTime<Utc>>,
    pub planned_end_time: Option<DateTime<Utc>>,
    pub actual_start_time: Option<DateTime<Utc>>,
    pub actual_end_time: Option<DateTime<Utc>>,
    pub delay_minutes: i32,
    pub delay_reason: Option<String>,
    pub segment_status: SegmentStatus,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub struct InstanceTask {
    pub id: Uuid,
    pub active_segment_id: Uuid,
    pub title: String,
    pub note: Option<String>,
    pub task_status: TaskStatus,
    pub category_tag: Option<i32>, // 準備工事
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub struct InstanceScheduleStaffLink {
    pub id: Uuid,
    pub schedule_id: Uuid,
    pub staff_id: Uuid,
    pub display_order: i32,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub struct InstanceStaffSegmentLink {
    pub id: Uuid,
    pub staff_id: Uuid,
    pub segment_id: Uuid,
    pub display_order: i32,
    pub updated_at: Option<DateTime<Utc>>,
}
