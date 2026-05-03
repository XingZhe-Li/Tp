use crate::error::{Result, TpError};
use crate::store::Store;
use std::fs;

pub fn export_marks(store: &Store, path: Option<&str>) -> Result<()> {
    let content = serde_json::to_string_pretty(store.get_marks())
        .map_err(|e| TpError::SerializationError(e.to_string()))?;

    match path {
        Some(p) => {
            fs::write(p, &content)?;
            println!("Exported {} marks to '{}'", store.marks_count(), p);
        }
        None => {
            println!("{}", content);
        }
    }

    Ok(())
}
