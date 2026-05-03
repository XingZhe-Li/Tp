use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mark {
    pub path: PathBuf,
    #[serde(with = "chrono::serde::ts_seconds")]
    pub created_at: DateTime<Utc>,
    #[serde(default, with = "chrono::serde::ts_seconds_option")]
    pub last_used: Option<DateTime<Utc>>,
    pub use_count: u64,
}

impl Mark {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            created_at: Utc::now(),
            last_used: None,
            use_count: 0,
        }
    }

    pub fn touch(&mut self) {
        self.last_used = Some(Utc::now());
        self.use_count += 1;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarkStore {
    pub version: String,
    pub marks: HashMap<String, Mark>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub history: Option<History>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct History {
    pub last_from: Option<PathBuf>,
}

impl MarkStore {
    pub fn new() -> Self {
        Self {
            version: "1.0".to_string(),
            marks: HashMap::new(),
            history: None,
        }
    }
}

impl Default for MarkStore {
    fn default() -> Self {
        Self::new()
    }
}
