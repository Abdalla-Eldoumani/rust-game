//! Utilities: data dir resolution, editor launching.

use anyhow::{Context, Result};
use std::{env, path::{Path, PathBuf}, process::{Child, Command}};

/// `~/.rustlearn`, or wherever RUSTLEARN_DIR points.
pub fn data_dir() -> Result<PathBuf> {
    if let Some(dir) = env::var_os("RUSTLEARN_DIR") {
        return Ok(dir.into());
    }
    let base = dirs::home_dir().context("home dir not found")?;
    Ok(base.join(".rustlearn"))
}

/// Starts `$EDITOR`, or the system's choice for the file, and doesn't wait for it.
pub fn open_in_editor(path: &Path) -> Result<Child> {
    let editor = env::var("EDITOR").unwrap_or_default();
    let mut words = editor.split_whitespace();

    // On Windows `code` is a .cmd file, and only cmd finds those.
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut command = Command::new("cmd");
        command.arg("/C");
        match words.next() {
            Some(program) => command.arg(program),
            // `start` takes its first quoted argument as a window title, so give it an empty one.
            None => command.args(["start", ""]),
        };
        command
    };
    #[cfg(target_os = "macos")]
    let mut command = Command::new(words.next().unwrap_or("open"));
    #[cfg(target_os = "linux")]
    let mut command = Command::new(words.next().unwrap_or("xdg-open"));

    command.args(words).arg(path).spawn().with_context(|| {
        format!("No editor started. Set EDITOR, or open {} yourself", path.display())
    })
}

pub fn reveal_in_file_manager(path: &Path) -> Result<()> {
    #[cfg(target_os = "windows")]
    {
        let arg = format!("/select,{}", path.display());
        Command::new("explorer").arg(arg).spawn()?;
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open").arg("-R").arg(path).spawn()?;
    }
    #[cfg(target_os = "linux")]
    {
        let dir = if path.is_file() { path.parent().unwrap_or(Path::new(".")) } else { path };
        Command::new("xdg-open").arg(dir).spawn()?;
    }
    Ok(())
}
