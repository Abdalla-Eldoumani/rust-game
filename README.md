# Rust Game

A small desktop app for learning Rust. You pick a lesson, fix the code in your own editor, and it runs the tests and shows you what's still wrong.

![A lesson in the window, with the code on the right and the test that fails above it](docs/window.png)

## Run it

You need Rust 1.89 or newer.

```bash
git clone https://github.com/Abdalla-Eldoumani/rust-game.git
cd rust-game
cargo run
```

Register at the top right first. The account stays on your computer. Then press Start, and your copy of the lesson opens in `$EDITOR`, or in whatever your system opens `.rs` files with. Change it, save it, and press Check.

Passing a lesson opens the next one in its tier. The first lesson of each tier is always open.

You can play from the terminal too, and there you don't need an account:

```bash
cargo run --bin rust-game -- list
cargo run --bin rust-game -- start intro/variables
cargo run --bin rust-game -- check intro/variables
```

## Checking the lessons

There are 23 lessons, and `cargo test` plays all of them in order. Each one has to open, fail the way it's handed to you, and pass with its own solution.

## How it checks your code

`src/grader.rs` puts your file and the lesson's tests in a small Cargo project of their own, builds it, and runs the tests. The tests get a time limit, 15 seconds unless the lesson says otherwise. If your code never finishes, they're stopped and you're told.

The build isn't part of the limit. Two of the lessons use a crate, `thiserror` and `tokio`, and they need the internet the first time you check them. The rest work offline.

## Where your things are

Everything is in `.rustlearn` in your home folder, or wherever you point `RUSTLEARN_DIR`.

- `work/` has your copy of each lesson you've started.
- `progress.json` has your attempts, points and badges.
- `app.db` has the accounts, with bcrypt hashes for the passwords, and every attempt you made while logged in.
- `sandboxes/` has the small Cargo projects. You can delete it.

## Writing a lesson

1. Make a folder under `lessons/<tier>/<name>/`, for example `lessons/intro/variables/`.
2. Add three files.
   - `exercise.toml`, shown below.
   - `starter.rs`, the code the player gets. It should fail the tests.
   - `tests.rs`, with `#[test]` functions that import from `crate::`.
3. Add `solution.rs`, and `explanation.md` or `quiz.toml` if you want them.

```toml
title = "Intro: Variables"
difficulty = "beginner"      # beginner, intermediate or advanced
hint = "Use `let` and return 42."
timeout_secs = 15            # optional
```

A lesson that needs a crate lists it under `[dependencies]` in the same file, the way Cargo.toml does. A new lesson goes to the end of its tier, and `ORDER` in `src/exercise.rs` is where you move it.

Keep the tests fast and the same every time, and write failure messages that teach something.

## What it doesn't do yet

- Everybody who logs in on the same computer shares one set of progress. The account only keeps a history of attempts.
- Only the first lesson has a quiz.
- You write the code in your own editor. The window only shows it.

## License

MIT. See [LICENSE](LICENSE).
