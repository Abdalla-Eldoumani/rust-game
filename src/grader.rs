//! Compile-and-test grader with timeout.

use crate::exercise::Exercise;
use crate::util;
use anyhow::{Context, Result};
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Duration,
};
use wait_timeout::ChildExt;

pub struct GradeOutcome {
    pub passed: bool,
    pub output: String,
}

pub fn sandboxes_dir() -> Result<PathBuf> {
    Ok(util::data_dir()?.join("sandboxes"))
}

pub fn grade(ex: &Exercise, user_src: &Path, timeout_secs: u64) -> Result<GradeOutcome> {
    grade_in(&sandboxes_dir()?, ex, user_src, timeout_secs)
}

/// Puts your file and the lesson's tests in a small Cargo project under `sandboxes`, builds it,
/// then runs the tests with a time limit.
pub fn grade_in(sandboxes: &Path, ex: &Exercise, user_src: &Path, timeout_secs: u64) -> Result<GradeOutcome> {
    let proj = sandboxes.join(ex.meta.id.replace('/', "_"));
    fs::create_dir_all(proj.join("src"))?;
    fs::create_dir_all(proj.join("tests"))?;

    fs::write(proj.join("Cargo.toml"), cargo_toml(ex)?)?;
    // Not fs::copy: on Windows it keeps the old timestamp, and cargo would skip the rebuild.
    let code = fs::read(user_src).with_context(|| format!("read {}", user_src.display()))?;
    fs::write(proj.join("src").join("lib.rs"), code)?;
    let tests = fs::read_to_string(&ex.tests_rs)?.replace("crate::", "exercise_sandbox::");
    fs::write(proj.join("tests").join("exercise.rs"), tests)?;

    // Building isn't on the clock. The first build of a lesson can have crates to fetch.
    let build = Command::new("cargo")
        .args(["test", "--quiet", "--no-run", "--test", "exercise", "--message-format=json-render-diagnostics"])
        // Every lesson's crate has the same name, so in a shared CARGO_TARGET_DIR one would run another's tests.
        .args(["--target-dir", "target"])
        .env("CARGO_TERM_COLOR", "never")
        .current_dir(&proj)
        .output()
        .context("run cargo")?;
    if !build.status.success() {
        return Ok(GradeOutcome { passed: false, output: String::from_utf8_lossy(&build.stderr).into_owned() });
    }

    // Run the test program itself. Killing `cargo test` on a timeout would leave it running.
    let log_path = proj.join("output.txt");
    let log = fs::File::create(&log_path)?;
    let mut child = Command::new(test_program(&build.stdout)?)
        .current_dir(&proj)
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log)
        .spawn()
        .context("start the tests")?;
    let Some(status) = child.wait_timeout(Duration::from_secs(timeout_secs))? else {
        child.kill()?;
        child.wait()?;
        return Ok(GradeOutcome { passed: false, output: format!("Timed out after {}s", timeout_secs) });
    };
    let output = String::from_utf8_lossy(&fs::read(&log_path)?).into_owned();
    Ok(GradeOutcome { passed: status.success(), output })
}

/// Cargo lists what it built as one JSON object a line.
fn test_program(cargo_stdout: &[u8]) -> Result<PathBuf> {
    String::from_utf8_lossy(cargo_stdout)
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|message| message["target"]["name"] == "exercise")
        .find_map(|message| message["executable"].as_str().map(PathBuf::from))
        .context("cargo built the tests but didn't say where")
}

fn cargo_toml(ex: &Exercise) -> Result<String> {
    let mut manifest = toml::toml! {
        [package]
        name = "exercise_sandbox"
        version = "0.1.0"
        edition = "2024"
    };
    manifest.insert("dependencies".to_string(), ex.meta.dependencies.clone().into());
    Ok(toml::to_string(&manifest)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn make_ex(tmp: &std::path::Path, code: &str, tests: &str) -> Exercise {
        let root = tmp.join("lesson");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("starter.rs"), code).unwrap();
        fs::write(root.join("tests.rs"), tests).unwrap();
        fs::write(root.join("exercise.toml"), r#"
title = "x"
difficulty = "beginner"
"#).unwrap();

        Exercise {
            meta: serde_json::from_value(serde_json::json!({
              "id": "x/y",
              "title": "x",
              "difficulty": "beginner",
              "hint": null,
              "timeout_secs": 2u64
            })).unwrap(),
            root: root.clone(),
            starter_rs: root.join("starter.rs"),
            tests_rs: root.join("tests.rs"),
            solution_rs: None,
            explanation_md: None,
        }
    }

    #[test]
    fn passes_and_fails() {
        let tmp = tempdir().unwrap();
        let sandboxes = tmp.path().join("sandboxes");
        let ex = make_ex(tmp.path(), "pub fn add(a:i32,b:i32)->i32{a+b}\n",
            r#"
#[test] fn ok(){ assert_eq!(crate::add(1,2),3); }
#[test] fn no(){ assert_ne!(crate::add(1,2),4); }
"#);
        let user = tmp.path().join("user.rs");
        fs::write(&user, "pub fn add(a:i32,b:i32)->i32{a+b}\n").unwrap();

        let out = grade_in(&sandboxes, &ex, &user, 60).unwrap();
        assert!(out.passed, "{}", out.output);

        fs::write(&user, "pub fn add(_a:i32,_b:i32)->i32{41}\n").unwrap();
        let out = grade_in(&sandboxes, &ex, &user, 60).unwrap();
        assert!(!out.passed);
        assert!(out.output.contains("left: 41"), "{}", out.output);
    }

    #[test]
    fn a_loop_that_never_ends_is_stopped() {
        let tmp = tempdir().unwrap();
        let sandboxes = tmp.path().join("sandboxes");
        let ex = make_ex(tmp.path(), "", "#[test] fn spins(){ crate::spin(); }\n");
        let user = tmp.path().join("user.rs");
        fs::write(&user, r#"
            pub fn spin() {
                loop {
                    std::fs::write("alive", "").unwrap();
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
            }
        "#).unwrap();

        let out = grade_in(&sandboxes, &ex, &user, 1).unwrap();
        assert!(!out.passed);

        let alive = sandboxes.join("x_y").join("alive");
        fs::remove_file(&alive).unwrap();
        std::thread::sleep(Duration::from_millis(300));
        assert!(!alive.exists(), "the test program is still running after the time limit");
    }
}
