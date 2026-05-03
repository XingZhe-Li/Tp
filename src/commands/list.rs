use crate::config::contract_path;
use crate::store::Store;

pub fn list_marks(store: &Store) {
    let marks: Vec<_> = store.list_marks();

    if marks.is_empty() {
        println!("No marks found. Add one with 'tp add <name>'");
        return;
    }

    println!("\n  NAME     PATH                            USES");
    println!("  ----     ----                            ----");

    for (name, mark) in marks {
        let path = contract_path(&mark.path);
        let uses = mark.use_count;
        println!("  {:7}  {:30}  {:>4}", name, path, uses);
    }
    println!();
}
