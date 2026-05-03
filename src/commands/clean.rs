use crate::error::Result;
use crate::store::Store;

pub fn clean_marks(store: &mut Store, dry_run: bool) -> Result<()> {
    let marks: Vec<_> = store.list_marks()
        .into_iter()
        .map(|(name, mark)| (name.clone(), mark.path.clone()))
        .collect();

    let invalid: Vec<_> = marks.iter()
        .filter(|(_, path)| !path.exists())
        .collect();

    if invalid.is_empty() {
        println!("All marks point to valid directories.");
        return Ok(());
    }

    println!("Invalid marks (paths no longer exist):");
    for (_, path) in &invalid {
        println!("  - {}", path.display());
    }
    println!();

    if dry_run {
        println!("Dry run: {} marks would be removed.", invalid.len());
        return Ok(());
    }

    print!("Remove {} invalid marks? [y/N] ", invalid.len());
    std::io::Write::flush(&mut std::io::stdout()).ok();

    let mut input = String::new();
    if std::io::stdin().read_line(&mut input).is_ok() {
        let input = input.trim().to_lowercase();
        if input == "y" || input == "yes" {
            for (name, _) in &invalid {
                store.remove_mark(name)?;
            }
            println!("Removed {} invalid marks.", invalid.len());
        } else {
            println!("Aborted.");
        }
    }

    Ok(())
}
