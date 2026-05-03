use crate::error::Result;
use crate::store::Store;

pub fn go_back(store: &Store) -> Result<()> {
    let last_from = store.get_last_from()?;
    println!("{}", last_from.display());
    Ok(())
}
