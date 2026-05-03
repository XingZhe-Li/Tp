use crate::config::get_config_file;
use anyhow::Result;
use std::env;
use std::process::Command;

pub fn edit_config() -> Result<()> {
    let config_path = get_config_file().unwrap_or_else(|| "marks.toml".into());

    // Determine editor
    let editor = env::var("EDITOR")
        .or_else(|_| env::var("VISUAL"))
        .unwrap_or_else(|_| {
            if cfg!(windows) {
                "notepad".to_string()
            } else {
                "vi".to_string()
            }
        });

    // Check if config exists, if not create it
    if !config_path.exists() {
        if let Some(parent) = config_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&config_path, "# tp marks configuration\n\nversion = \"1.0\"\n\n[marks]\n")?;
    }

    Command::new(&editor)
        .arg(&config_path)
        .status()?;

    println!("Edited configuration at '{}'", config_path.display());
    Ok(())
}
