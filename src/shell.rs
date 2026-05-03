use std::path::Path;
use std::process::Command;

#[cfg(windows)]
pub fn open_directory(path: &Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        Command::new("explorer.exe")
            .arg(path)
            .spawn()
            .map_err(|e| format!("failed to open explorer: {}", e))?;
        Ok(())
    }
}

#[cfg(unix)]
pub fn open_directory(path: &Path) -> Result<(), String> {
    use std::env;

    let path_str = path.to_string_lossy();

    // Try xdg-open as the most universal fallback
    if let Ok(_) = Command::new("xdg-open").arg(&path_str).spawn() {
        return Ok(());
    }

    // Check for specific desktop environments and file managers
    let desktop = env::var("XDG_CURRENT_DESKTOP")
        .or_else(|_| env::var("DESKTOP_SESSION"))
        .unwrap_or_default()
        .to_lowercase();

    // GNOME
    if desktop.contains("gnome") || desktop.contains("unity") || desktop.contains("ubuntu") {
        if Command::new("nautilus").arg(&path_str).spawn().is_ok() {
            return Ok(());
        }
    }

    // KDE
    if desktop.contains("kde") {
        if Command::new("dolphin").arg(&path_str).spawn().is_ok() {
            return Ok(());
        }
    }

    // XFCE
    if desktop.contains("xfce") {
        if Command::new("thunar").arg(&path_str).spawn().is_ok() {
            return Ok(());
        }
    }

    // LXDE/LXQt
    if desktop.contains("lxde") || desktop.contains("lxqt") {
        if Command::new("pcmanfm").arg(&path_str).spawn().is_ok() {
            return Ok(());
        }
    }

    // Deepin
    if env::var("DEEPIN_DESKTOP").is_ok() {
        if Command::new("dired").arg(&path_str).spawn().is_ok() {
            return Ok(());
        }
    }

    // Try common file managers directly
    let managers = ["nautilus", "dolphin", "thunar", "pcmanfm", "dired", "nemo", "caja"];
    for manager in &managers {
        if Command::new(manager).arg(&path_str).spawn().is_ok() {
            return Ok(());
        }
    }

    Err("no file manager found".to_string())
}

pub fn get_current_dir() -> Option<std::path::PathBuf> {
    std::env::current_dir().ok()
}
