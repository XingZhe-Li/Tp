use crate::error::{Result, TpError};
use crate::interactive::pick_mark;
use crate::shell::get_current_dir;
use crate::store::Store;

pub fn go_to_mark(store: &mut Store, name: Option<&str>) -> Result<()> {
    let current = get_current_dir()
        .ok_or_else(|| TpError::IoError(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "current directory not found"
        )))?;

    let target_name = match name {
        Some(n) => n.to_string(),
        None => {
            let picked = pick_mark(store, None)?;
            match picked {
                Some(n) => n,
                None => return Ok(()),
            }
        }
    };

    let mark = store.get_mark(&target_name)?;

    // Verify path still exists
    if !mark.path.exists() {
        eprintln!("Warning: path '{}' no longer exists", mark.path.display());
        return Err(TpError::PathNotFound(mark.path));
    }

    // Record history before jumping
    store.update_history(current)?;

    // Touch the mark to update usage stats
    store.touch_mark(&target_name)?;

    // Output the target path to stdout (for `for /f` capture in CMD)
    println!("{}", mark.path.display());
    Ok(())
}
