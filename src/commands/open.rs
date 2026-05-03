use crate::error::{Result, TpError};
use crate::shell::open_directory;
use crate::store::Store;

pub fn open_in_filemanager(store: &Store, name: Option<&str>) -> Result<()> {
    let path = match name {
        Some(n) => {
            let mark = store.get_mark(n)?;
            if !mark.path.exists() {
                return Err(TpError::PathNotFound(mark.path));
            }
            mark.path
        }
        None => {
            std::env::current_dir()
                .map_err(|e| TpError::IoError(e))?
        }
    };

    open_directory(&path)
        .map_err(|_| TpError::FileManagerNotFound)?;

    println!("Opened '{}' in file manager", path.display());
    Ok(())
}
