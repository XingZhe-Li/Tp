use crate::error::Result;
use crate::store::Store;

pub fn remove_mark(store: &mut Store, name: &str, force: bool) -> Result<()> {
    // Check if mark exists first
    let _ = store.get_mark(name)?;

    if !force {
        print!("Remove mark '{}'? [y/N] ", name);
        std::io::Write::flush(&mut std::io::stdout()).ok();

        let mut input = String::new();
        if std::io::stdin().read_line(&mut input).is_ok() {
            let input = input.trim().to_lowercase();
            if input != "y" && input != "yes" {
                println!("Aborted.");
                return Ok(());
            }
        }
    }

    store.remove_mark(name)?;
    println!("Removed mark '{}'", name);
    Ok(())
}
