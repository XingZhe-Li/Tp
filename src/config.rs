use std::path::PathBuf;

#[cfg(windows)]
pub fn get_config_dir() -> Option<PathBuf> {
    std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("HOME"))
        .ok()
        .map(|home| PathBuf::from(home).join(".tp"))
}

#[cfg(not(windows))]
pub fn get_config_dir() -> Option<PathBuf> {
    std::env::var("HOME")
        .ok()
        .map(|home| {
            let mut path = PathBuf::from(home);
            path.push(".config/tp");
            path
        })
}

pub fn get_config_file() -> Option<PathBuf> {
    get_config_dir().map(|dir| dir.join("marks.toml"))
}

pub fn ensure_config_dir() -> std::io::Result<PathBuf> {
    let config_dir = get_config_dir().unwrap_or_else(|| {
        std::env::current_dir().unwrap_or_default()
    });
    std::fs::create_dir_all(&config_dir)?;
    Ok(config_dir)
}

pub fn expand_path(path: &str) -> PathBuf {
    if path.starts_with("~") {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(path.replace("~", &home));
        }
        if let Ok(userprofile) = std::env::var("USERPROFILE") {
            return PathBuf::from(path.replace("~", &userprofile));
        }
    }
    PathBuf::from(path)
}

pub fn contract_path(path: &PathBuf) -> String {
    let home = std::env::var("HOME").ok()
        .or_else(|| std::env::var("USERPROFILE").ok());

    if let Some(home_dir) = home {
        let home_path = PathBuf::from(&home_dir);
        if path.starts_with(&home_path) {
            let relative = path.strip_prefix(&home_path).unwrap_or(path);
            return format!("~/{}", relative.display());
        }
    }
    path.display().to_string()
}
