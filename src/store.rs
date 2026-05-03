use crate::config::{ensure_config_dir, get_config_file};
use crate::error::{Result, TpError};
use crate::mark::{History, Mark, MarkStore};
use std::path::PathBuf;
use std::fs;

pub struct Store {
    marks: MarkStore,
    config_path: PathBuf,
}

impl Store {
    pub fn load() -> Result<Self> {
        let config_path = get_config_file().unwrap_or_else(|| PathBuf::from("marks.toml"));

        let marks = if config_path.exists() {
            let content = fs::read_to_string(&config_path)
                .map_err(|e| TpError::ConfigReadError(e.to_string()))?;
            toml::from_str(&content)
                .map_err(|e| TpError::ConfigReadError(e.to_string()))?
        } else {
            MarkStore::new()
        };

        Ok(Self { marks, config_path })
    }

    pub fn save(&self) -> Result<()> {
        ensure_config_dir()?;
        let content = toml::to_string_pretty(&self.marks)
            .map_err(|e| TpError::ConfigWriteError(e.to_string()))?;
        fs::write(&self.config_path, content)
            .map_err(|e| TpError::ConfigWriteError(e.to_string()))?;
        Ok(())
    }

    pub fn add_mark(&mut self, name: String, path: PathBuf) -> Result<()> {
        if self.marks.marks.contains_key(&name) {
            return Err(TpError::MarkAlreadyExists(name));
        }
        self.marks.marks.insert(name, Mark::new(path));
        self.save()
    }

    pub fn get_mark(&self, name: &str) -> Result<Mark> {
        self.marks.marks
            .get(name)
            .cloned()
            .ok_or_else(|| TpError::MarkNotFound(name.to_string()))
    }

    pub fn remove_mark(&mut self, name: &str) -> Result<()> {
        self.marks.marks
            .remove(name)
            .ok_or_else(|| TpError::MarkNotFound(name.to_string()))?;
        self.save()
    }

    pub fn list_marks(&self) -> Vec<(&String, &Mark)> {
        let mut marks: Vec<_> = self.marks.marks.iter().collect();
        marks.sort_by(|a, b| a.0.cmp(b.0));
        marks
    }

    pub fn touch_mark(&mut self, name: &str) -> Result<()> {
        if let Some(mark) = self.marks.marks.get_mut(name) {
            mark.touch();
            self.save()
        } else {
            Err(TpError::MarkNotFound(name.to_string()))
        }
    }

    pub fn update_history(&mut self, from: PathBuf) -> Result<()> {
        self.marks.history = Some(History { last_from: Some(from) });
        self.save()
    }

    pub fn get_last_from(&self) -> Result<PathBuf> {
        Ok(self.marks.history
            .as_ref()
            .and_then(|h| h.last_from.clone())
            .ok_or(TpError::NoHistoryError)?)
    }

    pub fn marks_count(&self) -> usize {
        self.marks.marks.len()
    }

    pub fn get_marks(&self) -> &MarkStore {
        &self.marks
    }
}
