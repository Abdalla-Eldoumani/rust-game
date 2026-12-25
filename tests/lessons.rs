//! Plays the whole game through the command line, the way a player does, with its data in a temporary folder.

use std::{fs, path::Path, process::Command};

use rust_game::exercise;

/// Runs `rust-game` and returns everything it printed, and whether it succeeded.
fn play(data: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_rust-game"))
        .args(args)
        .env("RUSTLEARN_DIR", data)
        .env_remove("RUST_GAME_FORCE")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    let text = [out.stdout, out.stderr].map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
    (out.status.success(), text.concat())
}

#[test]
fn every_lesson_opens_in_turn_fails_untouched_and_passes_with_its_solution() {
    let data = tempfile::tempdir().unwrap();
    let lessons = exercise::load_all(concat!(env!("CARGO_MANIFEST_DIR"), "/lessons")).unwrap();
    assert_eq!(lessons.len(), 23);

    // The time limit has its own test, and a busy machine shouldn't fail this one.
    let check = |id: &str| play(data.path(), &["check", id, "--timeout", "120"]).1;
    for (i, lesson) in lessons.iter().enumerate() {
        let id = lesson.meta.id.as_str();
        let (started, said) = play(data.path(), &["start", id]);
        assert!(started, "{id} can't be started: {said}");

        let said = check(id);
        assert!(said.contains("Some tests failed"), "{id} passes before anything is written: {said}");

        let next = lessons.get(i + 1).filter(|next| next.meta.difficulty == lesson.meta.difficulty);
        if let Some(next) = next {
            let (started, said) = play(data.path(), &["start", &next.meta.id]);
            assert!(!started && said.contains("locked"), "{} opened before {id} was done", next.meta.id);
        }

        let solution = lesson.solution_rs.as_ref().unwrap_or_else(|| panic!("{id} has no solution"));
        let mine = data.path().join("work").join(id.replace('/', "_")).join("lib.rs");
        fs::write(mine, fs::read(solution).unwrap()).unwrap();
        let said = check(id);
        assert!(said.contains("All tests passed"), "the solution for {id} fails: {said}");
    }

    // 13 beginner lessons at 10 points, 6 intermediate at 25 and 4 advanced at 50.
    let (_, said) = play(data.path(), &["progress"]);
    assert!(said.contains("480 points"), "{said}");
}

#[test]
fn a_damaged_progress_file_is_left_alone() {
    let data = tempfile::tempdir().unwrap();
    let progress = data.path().join("progress.json");
    fs::write(&progress, "{\"exercises\": {").unwrap();

    let (started, said) = play(data.path(), &["start", "intro/variables"]);
    assert!(!started && said.contains("progress.json is damaged"), "{said}");
    assert_eq!(fs::read_to_string(&progress).unwrap(), "{\"exercises\": {");
}

#[test]
fn reset_only_deletes_the_lesson_it_was_given() {
    let data = tempfile::tempdir().unwrap();
    let mine = data.path().join("work/intro_variables/lib.rs");
    play(data.path(), &["start", "intro/variables"]);

    let (reset, _) = play(data.path(), &["reset", ""]);
    assert!(!reset && mine.exists());

    let (reset, _) = play(data.path(), &["reset", "intro/variables"]);
    assert!(reset && !mine.exists());
}
