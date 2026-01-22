use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::types::{ChapterState, NotificationKind, ReflectionKind, ReflectionSignal};

#[derive(Debug, Serialize, Deserialize)]
pub struct User {
    pub id: Uuid,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NarrativeOption {
    pub id: Uuid,
    pub lens_id: Uuid,
    pub idx: i32,
    pub narrative: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LensChapter {
    pub id: Uuid,
    pub user_id: Uuid,
    pub lens_id: Option<Uuid>,
    pub narrative_option_id: Option<Uuid>,
    pub narrative: String,
    pub duration_days: i32,
    pub state: ChapterState,
    pub committed_at: Option<DateTime<Utc>>,
    pub starts_at: Option<DateTime<Utc>>,
    pub ends_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Stance {
    pub id: Uuid,
    pub lens_chapter_id: Uuid,
    pub idx: i32,
    pub text: String,
    pub riddle: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Reflection {
    pub id: Uuid,
    pub chapter_id: Uuid,
    pub kind: ReflectionKind,
    pub tested: bool,
    pub note: Option<String>,
    pub tags: Option<Vec<String>>,
    pub signal: Option<ReflectionSignal>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Notification {
    pub id: Uuid,
    pub user_id: Uuid,
    pub lens_chapter_id: Option<Uuid>,
    pub kind: NotificationKind,
    pub due_at: DateTime<Utc>,
    pub status: String,
    pub payload: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Manifesto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub text: String,
    pub lines: Vec<String>,
    pub generated_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Seek {
    pub id: Uuid,
    pub user_id: Uuid,
    pub text: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub consumed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NotificationOutbox {
    pub id: Uuid,
    pub notification_id: Uuid,
    pub user_id: Uuid,
    pub kind: String,
    pub payload: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SummaryDoc {
    pub id: Uuid,
    pub chapter_id: Uuid,
    pub content: String,
    pub created_at: DateTime<Utc>,
}
