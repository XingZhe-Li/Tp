use thiserror::Error;
use std::path::PathBuf;

#[derive(Error, Debug)]
pub enum TpError {
    #[error("mark '{0}' not found")]
    MarkNotFound(String),

    #[error("mark '{0}' already exists")]
    MarkAlreadyExists(String),

    #[error("invalid mark name '{0}': must contain only letters, numbers, and underscores")]
    InvalidMarkName(String),

    #[error("path not found: {0}")]
    PathNotFound(PathBuf),

    #[error("path is not a directory: {0}")]
    PathNotDirectory(PathBuf),

    #[error("failed to read config: {0}")]
    ConfigReadError(String),

    #[error("failed to write config: {0}")]
    ConfigWriteError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("no history: use 'tp go' first before using 'tp back'")]
    NoHistoryError,

    #[error("file manager not found")]
    FileManagerNotFound,

    #[error("serialization error: {0}")]
    SerializationError(String),
}

impl From<toml::ser::Error> for TpError {
    fn from(e: toml::ser::Error) -> Self {
       TpError::SerializationError(e.to_string())
    }
}

impl From<toml::de::Error> for TpError {
    fn from(e: toml::de::Error) -> Self {
       TpError::SerializationError(e.to_string())
    }
}

impl From<anyhow::Error> for TpError {
    fn from(e: anyhow::Error) -> Self {
       TpError::SerializationError(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T,TpError>;
