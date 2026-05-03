use crate::error::{Result, TpError};
use crate::store::Store;
use crate::config::expand_path;
use std::path::PathBuf;

pub fn add_mark(store: &mut Store, name: &str, path: Option<&str>) -> Result<()> {
    // Validate name
    if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return Err(TpError::InvalidMarkName(name.to_string()));
    }

    let target_path = match path {
        Some(p) => expand_path(p),
        None => std::env::current_dir()
            .map_err(|e| TpError::IoError(e))?,
    };

    // Verify path exists and is a directory
    if !target_path.exists() {
        return Err(TpError::PathNotFound(target_path));
    }
    if !target_path.is_dir() {
        return Err(TpError::PathNotDirectory(target_path));
    }

    // Convert to absolute path
    let absolute_path = if target_path.is_absolute() {
        target_path
    } else {
        std::env::current_dir()
            .map_err(|e| TpError::IoError(e))?
            .join(target_path)
    };

    store.add_mark(name.to_string(), absolute_path.clone())?;
    println!("Added mark '{}' for '{}'", name, contract_path(&absolute_path));
    Ok(())
}

fn contract_path(path: &PathBuf) -> String {
    crate::config::contract_path(path)
}
