use crate::error::{Result, TpError};
use crate::store::Store;
use std::fs;
use std::path::Path;

pub fn import_marks(store: &mut Store, path: &str) -> Result<()> {
    let path = Path::new(path);

    if !path.exists() {
        return Err(TpError::PathNotFound(path.to_path_buf()));
    }

    let content = fs::read_to_string(path)
        .map_err(|e| TpError::IoError(e))?;

    // Try TOML first
    let imported: crate::mark::MarkStore = toml::from_str(&content)
        .or_else(|_| {
            // Try JSON
            serde_json::from_str(&content)
                .map_err(|e| TpError::SerializationError(e.to_string()))
        })?;

    let count = imported.marks.len();
    for (name, mark) in imported.marks {
        store.add_mark(name, mark.path)?;
    }

    println!("Imported {} marks from '{}'", count, path.display());
    Ok(())
}
