//! The window: lessons on the left, the picked lesson and its test output on the right.

use anyhow::Result;
use eframe::egui::{self, Color32, RichText};
use rust_game::{
    engine::{self, CheckReport, Command},
    exercise::{self, Exercise},
    persistence::{self, Progress},
    quiz::{self, QuizConfig},
    storage, util,
};
use std::{
    collections::HashMap,
    fs,
    path::Path,
    sync::mpsc::{self, Receiver},
    thread,
};

const THEMES: [&str; 3] = ["Dark", "Light", "Ocean"];
const RESOURCES: [(&str, &str); 10] = [
    ("Rust Book", "https://doc.rust-lang.org/book/"),
    ("Rust by Example", "https://doc.rust-lang.org/rust-by-example/"),
    ("Rustlings", "https://github.com/rust-lang/rustlings"),
    ("Exercism", "https://exercism.org/tracks/rust"),
    ("Cheats.rs", "https://cheats.rs/"),
    ("Rust Design Patterns", "https://rust-unofficial.github.io/patterns/"),
    ("Awesome Rust", "https://github.com/rust-unofficial/awesome-rust"),
    ("Tokio", "https://tokio.rs/"),
    ("Bevy", "https://bevyengine.org/"),
    ("Rust Course", "https://www.youtube.com/watch?v=rQ_J9WH6CGk"),
];

struct GuiApp {
    lessons_root: String,
    lessons: Vec<Exercise>,
    progress: Progress,
    selected: Option<String>,
    quiz: Option<QuizConfig>,
    /// The option picked for each quiz question.
    quiz_picks: HashMap<usize, usize>,
    output: String,
    /// A check that is still running, on its own thread so the window keeps responding.
    checking: Option<Receiver<Result<CheckReport>>>,
    filter: String,
    only_incomplete: bool,
    username: String,
    password: String,
    show_password: bool,
    confirm_clear: bool,
}

impl GuiApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut app = Self {
            lessons_root: "lessons".to_string(),
            lessons: Vec::new(),
            progress: Progress::default(),
            selected: None,
            quiz: None,
            quiz_picks: HashMap::new(),
            output: String::new(),
            checking: None,
            filter: String::new(),
            only_incomplete: false,
            username: String::new(),
            password: String::new(),
            show_password: false,
            confirm_clear: false,
        };
        app.reload();

        let mut style = (*cc.egui_ctx.style()).clone();
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(10.0, 6.0);
        // As tall as a button, so labels next to buttons line up with them.
        style.spacing.interact_size.y = 26.0;
        cc.egui_ctx.set_style(style);
        cc.egui_ctx.set_visuals(visuals(app.progress.theme.as_deref().unwrap_or("Dark")));
        cc.egui_ctx.set_zoom_factor(app.progress.text_scale.unwrap_or(1.0));
        app
    }

    /// Reads the lessons and the progress from disk again.
    fn reload(&mut self) {
        if self.lessons.is_empty() {
            self.output.clear();
        }
        match exercise::load_all(&self.lessons_root) {
            Ok(lessons) => {
                if lessons.is_empty() {
                    self.output = format!("There are no lessons in \"{}\". Set the folder at the bottom left.", self.lessons_root);
                }
                self.lessons = lessons;
            }
            Err(e) => self.output = format!("{e:#}"),
        }
        match persistence::load() {
            Ok(progress) => self.progress = progress,
            Err(e) => self.output = format!("{e:#}"),
        }
        if self.selected_lesson().is_none() {
            self.pick_first_open();
        }
    }

    fn change_progress(&mut self, change: impl FnOnce(&mut Progress)) {
        match persistence::update(change).and_then(|()| persistence::load()) {
            Ok(progress) => self.progress = progress,
            Err(e) => self.output = format!("{e:#}"),
        }
    }

    fn is_open(&self, ex: &Exercise) -> bool {
        exercise::is_unlocked(&self.lessons, &self.progress, &ex.meta.id)
    }

    fn is_done(&self, ex: &Exercise) -> bool {
        self.progress.is_completed(&ex.meta.id)
    }

    fn selected_lesson(&self) -> Option<&Exercise> {
        self.lessons.iter().find(|ex| Some(&ex.meta.id) == self.selected.as_ref())
    }

    fn pick(&mut self, id: Option<String>) {
        self.selected = id;
        self.quiz_picks.clear();
        self.quiz = self.selected_lesson().and_then(|ex| quiz::load_quiz(&ex.root).ok().flatten());
    }

    fn pick_first_open(&mut self) {
        self.pick(self.lessons.iter().find(|ex| self.is_open(ex) && !self.is_done(ex)).map(|ex| ex.meta.id.clone()));
    }

    fn next_open(&self) -> Option<&Exercise> {
        exercise::next_open(&self.lessons, &self.progress, self.selected.as_ref()?)
    }

    /// Runs a command and says how it went. Returns whether it worked.
    fn run(&mut self, command: Command, done: &str) -> bool {
        let result = engine::run(self.lessons_root.clone(), command);
        self.reload_progress();
        self.output = match &result {
            Ok(()) => done.to_string(),
            Err(e) => format!("{e:#}"),
        };
        result.is_ok()
    }

    fn reload_progress(&mut self) {
        if let Ok(progress) = persistence::load() {
            self.progress = progress;
        }
    }

    /// Hands the lesson's file to another program, the learner's editor or the file manager.
    fn hand_over<T>(&mut self, ex: &Exercise, open: impl FnOnce(&Path) -> Result<T>) {
        if let Err(e) = ex.working_file().and_then(|file| open(&file)) {
            self.output = format!("{e:#}");
        }
    }

    fn start_check(&mut self, ctx: &egui::Context, id: String) {
        let (send, receive) = mpsc::channel();
        let (lessons_root, ctx) = (self.lessons_root.clone(), ctx.clone());
        thread::spawn(move || {
            let _ = send.send(engine::check(&lessons_root, &id, None));
            ctx.request_repaint();
        });
        self.checking = Some(receive);
        self.output = "Running the tests...".to_string();
    }

    fn finish_check(&mut self, result: Result<CheckReport>) {
        self.reload_progress();
        match result {
            Ok(report) if report.passed => {
                self.output = "All tests passed.".to_string();
                if report.points > 0 {
                    self.output += &format!(" You got {} points.", report.points);
                }
                if let Some(next) = self.next_open() {
                    let (id, title) = (next.meta.id.clone(), next.meta.title.clone());
                    self.output += &format!("\nNext is {title}.");
                    self.pick(Some(id));
                }
            }
            Ok(report) => self.output = report.output,
            Err(e) => self.output = format!("{e:#}"),
        }
    }

    fn log_in(&mut self, register: bool) {
        let user = if register {
            storage::register_user(&self.username, &self.password).map(Some)
        } else {
            storage::authenticate(&self.username, &self.password)
        };
        self.password.clear();
        match user {
            Ok(Some(user)) => {
                self.output = format!("Logged in as {}.", user.username);
                self.change_progress(|p| {
                    p.current_user_id = Some(user.id);
                    p.current_username = Some(user.username);
                });
            }
            Ok(None) => self.output = "Wrong username or password.".to_string(),
            Err(e) => self.output = format!("{e:#}"),
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading("RustLearn");
            ui.menu_button("Resources", |ui| {
                for (name, url) in RESOURCES {
                    if ui.button(name).clicked() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                        ui.close_menu();
                    }
                }
            });

            let theme = self.progress.theme.clone().unwrap_or_else(|| "Dark".to_string());
            egui::ComboBox::from_id_source("theme").selected_text(&theme).show_ui(ui, |ui| {
                for name in THEMES {
                    if ui.selectable_label(theme == name, name).clicked() {
                        ui.ctx().set_visuals(visuals(name));
                        self.change_progress(|p| p.theme = Some(name.to_string()));
                    }
                }
            });
            for (label, step) in [("A-", -0.1), ("A+", 0.1)] {
                if ui.button(label).on_hover_text("Text size").clicked() {
                    let zoom = (ui.ctx().zoom_factor() + step).clamp(0.8, 1.6);
                    ui.ctx().set_zoom_factor(zoom);
                    self.change_progress(|p| p.text_scale = Some(zoom));
                }
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                match self.progress.current_username.clone() {
                    Some(name) => {
                        let mut open = false;
                        ui.menu_button(name, |ui| {
                            open = true;
                            self.account_menu(ui);
                        });
                        self.confirm_clear &= open;
                    }
                    None => {
                        ui.menu_button("Log in", |ui| self.login_form(ui));
                    }
                }
            });
        });
    }

    fn login_form(&mut self, ui: &mut egui::Ui) {
        ui.set_min_width(300.0);
        ui.label("The account stays on this computer.");
        ui.horizontal(|ui| {
            ui.label("Username");
            ui.text_edit_singleline(&mut self.username);
        });
        ui.horizontal(|ui| {
            ui.label("Password");
            ui.add(egui::TextEdit::singleline(&mut self.password).password(!self.show_password));
            ui.checkbox(&mut self.show_password, "Show");
        });
        let filled = !self.username.is_empty() && !self.password.is_empty();
        ui.horizontal(|ui| {
            for (label, register) in [("Log in", false), ("Register", true)] {
                if ui.add_enabled(filled, egui::Button::new(label)).clicked() {
                    self.log_in(register);
                    ui.close_menu();
                }
            }
        });
    }

    fn account_menu(&mut self, ui: &mut egui::Ui) {
        ui.set_min_width(240.0);
        if ui.button("Log out").clicked() {
            self.change_progress(|p| {
                p.current_user_id = None;
                p.current_username = None;
            });
            ui.close_menu();
        }
        let label = if self.confirm_clear { "Yes, delete my solutions and points" } else { "Start over from lesson one" };
        if ui.button(label).clicked() {
            if self.confirm_clear {
                self.run(Command::ClearAll, "Everything is back to the start.");
                self.pick_first_open();
                ui.close_menu();
            }
            self.confirm_clear = !self.confirm_clear;
        }
    }

    fn lesson_list(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.filter).hint_text("Search lessons").desired_width(150.0));
            ui.checkbox(&mut self.only_incomplete, "Hide finished");
        });
        ui.separator();

        let query = self.filter.to_lowercase();
        let mut clicked = None;
        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            let mut tier = "";
            for ex in &self.lessons {
                let (done, open) = (self.is_done(ex), self.is_open(ex));
                let found = ex.meta.id.contains(&query) || ex.meta.title.to_lowercase().contains(&query);
                if !found || (done && self.only_incomplete) {
                    continue;
                }
                if tier != ex.meta.difficulty {
                    tier = &ex.meta.difficulty;
                    ui.add_space(6.0);
                    ui.label(RichText::new(tier).strong());
                }
                let mut text = RichText::new(format!("{}  {}", if done { "✔" } else if open { "•" } else { "🔒" }, ex.meta.title));
                if done {
                    text = text.color(green(ui));
                } else if !open {
                    text = text.color(ui.visuals().text_color());
                }
                if ui.selectable_label(self.selected.as_ref() == Some(&ex.meta.id), text).clicked() {
                    clicked = Some((ex.meta.id.clone(), open));
                }
            }
        });
        match clicked {
            Some((id, true)) => {
                self.pick(Some(id));
                self.output.clear();
            }
            Some((_, false)) => self.output = "That one is locked. Finish the lesson above it first.".to_string(),
            None => {}
        }
    }

    fn lessons_folder(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Lessons folder");
            let field = ui.add(egui::TextEdit::singleline(&mut self.lessons_root).desired_width(110.0));
            if ui.button("Reload").on_hover_text("F5").clicked() || field.lost_focus() {
                self.reload();
            }
        });
    }

    fn actions(&mut self, ui: &mut egui::Ui) {
        let Some(ex) = self.selected_lesson().cloned() else { return };
        let id = ex.meta.id.clone();
        let started = ex.working_file().is_ok_and(|file| file.exists());
        let attempted = self.progress.exercises.get(&id).is_some_and(|entry| entry.attempts > 0);
        let logged_in = self.progress.current_user_id.is_some();
        let idle = self.checking.is_none();

        if !logged_in {
            ui.label("Log in or register at the top right to start a lesson.");
        }
        ui.horizontal_wrapped(|ui| {
            let button = |ui: &mut egui::Ui, enabled: bool, label: &str| ui.add_enabled(enabled, egui::Button::new(label)).clicked();

            if !started
                && button(ui, logged_in, "Start")
                && self.run(Command::Start { id: id.clone() }, "Your file is open. Change it, save it, then press Check.")
            {
                self.hand_over(&ex, util::open_in_editor);
            }
            if started && button(ui, logged_in, "Open in editor") {
                self.hand_over(&ex, util::open_in_editor);
            }
            if button(ui, started && logged_in && idle, "Check") {
                self.start_check(ui.ctx(), id.clone());
            }
            if button(ui, true, "Hint") {
                self.output = ex.meta.hint.clone().unwrap_or_else(|| "This lesson has no hint.".to_string());
            }
            for (label, file) in [("Explanation", &ex.explanation_md), ("Solution", &ex.solution_rs)] {
                let Some(file) = file else { continue };
                let show = ui.add_enabled(attempted, egui::Button::new(label));
                if show.on_disabled_hover_text("Opens after your first Check").clicked() {
                    self.output = fs::read_to_string(file).unwrap_or_else(|e| format!("{e:#}"));
                }
            }
            if started && button(ui, logged_in, "Show in folder") {
                self.hand_over(&ex, util::reveal_in_file_manager);
            }
            if button(ui, started && logged_in && idle, "Start over") {
                let mine = ex.working_file().ok().and_then(|file| fs::read_to_string(file).ok()).unwrap_or_default();
                if self.run(Command::Reset { id: id.clone() }, "") {
                    let done = format!("Your file is back to how the lesson starts. This is what you had:\n\n{mine}");
                    self.run(Command::Start { id: id.clone() }, &done);
                }
            }
            if button(ui, self.next_open().is_some(), "Next ▶") {
                let next = self.next_open().map(|ex| ex.meta.id.clone());
                self.pick(next);
                self.output.clear();
            }
        });
    }

    fn lesson(&mut self, ui: &mut egui::Ui) {
        let lesson = self.selected_lesson().cloned();
        if let Some(ex) = &lesson {
            ui.heading(&ex.meta.title);
            let mut facts = ex.meta.difficulty.clone();
            if let Some(entry) = self.progress.exercises.get(&ex.meta.id).filter(|entry| entry.attempts > 0) {
                facts += &format!(", checked {} time{}", entry.attempts, if entry.attempts == 1 { "" } else { "s" });
                if entry.completed {
                    facts += &format!(", {} points", entry.points_earned);
                }
                if let Some(best) = entry.best_duration_secs {
                    facts += &format!(", best time {}:{:02}", best / 60, best % 60);
                }
            }
            ui.label(facts);
        }
        if !self.output.is_empty() {
            ui.add_space(6.0);
            read_only(ui, self.output.trim());
        }
        if let Some(ex) = &lesson {
            ui.add_space(6.0);
            let mine = ex.working_file().ok().filter(|file| file.exists());
            match &mine {
                Some(file) => ui.label(format!("Your file, {}", file.display())),
                None => ui.label("How it starts"),
            };
            let code = fs::read_to_string(mine.as_ref().unwrap_or(&ex.starter_rs)).unwrap_or_default();
            read_only(ui, code.trim_end());
            self.quiz(ui, &ex.meta.id);
        }
    }

    fn quiz(&mut self, ui: &mut egui::Ui, id: &str) {
        let Some(quiz) = &self.quiz else { return };
        ui.add_space(6.0);
        ui.label(RichText::new(&quiz.title).strong());
        for (number, question) in quiz.questions.iter().enumerate() {
            ui.label(&question.prompt);
            ui.horizontal_wrapped(|ui| {
                let pick = self.quiz_picks.get(&number).copied();
                for (i, option) in question.options.iter().enumerate() {
                    if ui.radio(pick == Some(i), option).clicked() {
                        self.quiz_picks.insert(number, i);
                    }
                }
                match pick {
                    Some(i) if i == question.answer_index => ui.label(RichText::new("✔ Right").color(green(ui))),
                    Some(_) => ui.label("Not that one."),
                    None => ui.label(""),
                }
            });
        }
        let all_right = quiz.questions.iter().enumerate().all(|(number, q)| self.quiz_picks.get(&number) == Some(&q.answer_index));
        let recorded = self.progress.exercises.get(id).is_some_and(|entry| entry.quiz_completed);
        if all_right && !recorded {
            self.change_progress(|p| p.exercises.entry(id.to_string()).or_default().quiz_completed = true);
        }
    }

    fn footer(&self, ui: &mut egui::Ui) {
        let done = self.lessons.iter().filter(|ex| self.is_done(ex)).count();
        let rank = match done * 100 / self.lessons.len().max(1) {
            0..=24 => "Novice",
            25..=49 => "Bronze",
            50..=74 => "Silver",
            75..=99 => "Gold",
            _ => "Platinum",
        };
        let mut text = format!("{done} of {} lessons done, {} points, {rank}", self.lessons.len(), self.progress.total_points);
        if !self.progress.badges.is_empty() {
            text += &format!(". Badges: {}", self.progress.badges.join(", "));
        }
        ui.label(text);
    }
}

/// Text in a frame that can be selected and copied but not changed.
fn read_only(ui: &mut egui::Ui, mut text: &str) {
    egui::Frame::none().fill(ui.visuals().extreme_bg_color).rounding(4.0).inner_margin(6.0).show(ui, |ui| {
        ui.add(egui::TextEdit::multiline(&mut text).code_editor().frame(false).desired_rows(1).desired_width(f32::INFINITY));
    });
}

fn green(ui: &egui::Ui) -> Color32 {
    if ui.visuals().dark_mode { Color32::from_rgb(80, 200, 120) } else { Color32::from_rgb(20, 115, 60) }
}

fn visuals(theme: &str) -> egui::Visuals {
    match theme {
        "Light" => egui::Visuals::light(),
        "Ocean" => egui::Visuals {
            override_text_color: Some(Color32::from_rgb(208, 230, 255)),
            panel_fill: Color32::from_rgb(10, 25, 47),
            window_fill: Color32::from_rgb(16, 36, 64),
            extreme_bg_color: Color32::from_rgb(6, 16, 31),
            ..egui::Visuals::dark()
        },
        _ => egui::Visuals { panel_fill: Color32::from_rgb(22, 24, 28), ..egui::Visuals::dark() },
    }
}

impl eframe::App for GuiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.key_pressed(egui::Key::F5)) {
            self.reload();
        }
        if let Some(result) = self.checking.as_ref().and_then(|check| check.try_recv().ok()) {
            self.checking = None;
            self.finish_check(result);
        }

        egui::TopBottomPanel::top("top").show(ctx, |ui| self.top_bar(ui));
        egui::TopBottomPanel::bottom("footer").show(ctx, |ui| self.footer(ui));
        egui::SidePanel::left("lessons").min_width(280.0).show(ctx, |ui| {
            egui::TopBottomPanel::bottom("folder").show_inside(ui, |ui| self.lessons_folder(ui));
            self.lesson_list(ui);
        });
        egui::TopBottomPanel::bottom("actions").show(ctx, |ui| self.actions(ui));
        egui::CentralPanel::default().show(ctx, |ui| {
            // A new message starts at the top again.
            let id = (&self.selected, &self.output);
            egui::ScrollArea::vertical().id_source(id).auto_shrink([false; 2]).show(ui, |ui| self.lesson(ui));
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1000.0, 720.0]),
        ..Default::default()
    };
    eframe::run_native("RustLearn", options, Box::new(|cc| Box::new(GuiApp::new(cc))))
}
