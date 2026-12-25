//! Progress tracking in ~/.rustlearn/progress.json

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, path::PathBuf};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    pub exercises: HashMap<String, ExerciseProgress>,
    pub total_points: u32,
    pub badges: Vec<String>,
    pub theme: Option<String>,
    pub text_scale: Option<f32>,
    pub current_user_id: Option<i64>,
    pub current_username: Option<String>,
}

impl Progress {
    pub fn is_completed(&self, id: &str) -> bool {
        self.exercises.get(id).is_some_and(|e| e.completed)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ExerciseProgress {
    pub attempts: u32,
    pub completed: bool,
    pub quiz_completed: bool,
    pub first_started_at: Option<i64>,
    pub last_started_at: Option<i64>,
    pub completed_at: Option<i64>,
    pub best_duration_secs: Option<u64>,
    pub last_duration_secs: Option<u64>,
    pub points_earned: u32,
}

pub fn progress_path() -> Result<PathBuf> {
    let dir = crate::util::data_dir()?;
    std::fs::create_dir_all(&dir).ok();
    Ok(dir.join("progress.json"))
}

pub fn load() -> Result<Progress> {
    let p = progress_path()?;
    if !p.exists() { return Ok(Progress::default()); }
    let data = fs::read_to_string(&p)?;
    serde_json::from_str(&data).with_context(|| format!("{} is damaged, so nothing was written over it", p.display()))
}

fn save(progress: &Progress) -> Result<()> {
    let p = progress_path()?;
    let data = serde_json::to_string_pretty(progress)?;
    fs::write(p, data)?;
    Ok(())
}

/// Loads the progress, changes it and saves it. A file that can't be read is an error here,
/// so it never gets replaced by an empty one.
pub fn update<T>(change: impl FnOnce(&mut Progress) -> T) -> Result<T> {
    let mut progress = load()?;
    let result = change(&mut progress);
    save(&progress)?;
    Ok(result)
}
