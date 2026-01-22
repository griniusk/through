use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ChapterState {
    Draft,
    Active,
    Ended,
    Committed,
    Completed,
    Discarded,
}

impl ChapterState {
    pub fn to_db(&self) -> &'static str {
        match self {
            ChapterState::Draft => "draft",
            ChapterState::Active => "active",
            ChapterState::Ended => "ended",
            ChapterState::Committed => "committed",
            ChapterState::Completed => "completed",
            ChapterState::Discarded => "discarded",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "draft" => ChapterState::Draft,
            "active" => ChapterState::Active,
            "ended" => ChapterState::Ended,
            "committed" => ChapterState::Committed,
            "completed" => ChapterState::Completed,
            "discarded" => ChapterState::Discarded,
            _ => ChapterState::Draft,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ReflectionKind {
    Daily,
    EndOfChapter,
}

impl ReflectionKind {
    pub fn to_db(&self) -> &'static str {
        match self {
            ReflectionKind::Daily => "daily",
            ReflectionKind::EndOfChapter => "end_of_chapter",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "end_of_chapter" => ReflectionKind::EndOfChapter,
            _ => ReflectionKind::Daily,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ReflectionSignal {
    Some,
    None,
}

impl ReflectionSignal {
    pub fn to_db(&self) -> &'static str {
        match self {
            ReflectionSignal::Some => "some",
            ReflectionSignal::None => "none",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "none" => ReflectionSignal::None,
            _ => ReflectionSignal::Some,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum NotificationKind {
    DailyPrimer,
    EodReflection,
    EndChapterPrompt,
}

impl NotificationKind {
    pub fn to_db(&self) -> &'static str {
        match self {
            NotificationKind::DailyPrimer => "daily_primer",
            NotificationKind::EodReflection => "eod_reflection",
            NotificationKind::EndChapterPrompt => "end_chapter_prompt",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "daily_primer" => NotificationKind::DailyPrimer,
            "eod_reflection" => NotificationKind::EodReflection,
            "end_chapter_prompt" => NotificationKind::EndChapterPrompt,
            _ => NotificationKind::DailyPrimer,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum NotificationStatus {
    Pending,
    Sent,
    Canceled,
}

impl NotificationStatus {
    pub fn to_db(&self) -> &'static str {
        match self {
            NotificationStatus::Pending => "pending",
            NotificationStatus::Sent => "sent",
            NotificationStatus::Canceled => "canceled",
        }
    }
}
