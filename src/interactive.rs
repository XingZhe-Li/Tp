use crate::error::Result;
use crate::store::Store;
use fuzzy_matcher::skim::SkimMatcherV2;
use fuzzy_matcher::FuzzyMatcher;

pub fn pick_mark(store: &Store, query: Option<&str>) -> Result<Option<String>> {
    let marks: Vec<_> = store.list_marks().into_iter().map(|(k, _)| k.clone()).collect();

    if marks.is_empty() {
        eprintln!("No marks found. Add one with 'tp add <name>'");
        return Ok(None);
    }

    match query {
        Some(q) if !q.is_empty() => {
            let matcher = SkimMatcherV2::default();
            let mut matched: Vec<_> = marks
                .iter()
                .filter_map(|name| {
                    matcher.fuzzy_match(name, q).map(|score| (name.clone(), score))
                })
                .collect();
            matched.sort_by(|a, b| b.1.cmp(&a.1));

            if matched.is_empty() {
                eprintln!("No matching marks found for '{}'", q);
                return Ok(None);
            }

            // Print matches to stderr
            eprintln!("\n  Matches for '{}':", q);
            for (i, (name, _)) in matched.iter().enumerate() {
                eprintln!("  {}. {}", i + 1, name);
            }
            eprintln!();

            // For simplicity, just pick the first match
            Ok(Some(matched[0].0.clone()))
        }
        _ => {
            // List all marks to stderr
            eprintln!("\n  Available marks:");
            for (i, (name, mark)) in store.list_marks().iter().enumerate() {
                let path = crate::config::contract_path(&mark.path);
                eprintln!("  {}. {} -> {}", i + 1, name, path);
            }
            eprintln!();

            // For now, just pick the first one (interactive selection can be enhanced later)
            Ok(marks.first().cloned())
        }
    }
}
