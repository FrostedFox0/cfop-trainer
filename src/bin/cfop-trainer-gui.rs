//! Desktop window version of CFOP Trainer.
//!
//! Same core library as the terminal app, so solves and trainer progress
//! are shared between the two. Built with egui because it compiles to one
//! binary on Windows/macOS/Linux without a web view.
#![cfg_attr(windows, windows_subsystem = "windows")]

use cfop_trainer::algs::{self, Case};
use cfop_trainer::cube::{self, Cube, Rng};
use cfop_trainer::store::{self, format_time, format_timestamp, Penalty, Store};
use eframe::egui;
use std::time::{Duration, Instant};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const RED: egui::Color32 = egui::Color32::from_rgb(220, 38, 60);
const GREEN: egui::Color32 = egui::Color32::from_rgb(52, 199, 123);
const AMBER: egui::Color32 = egui::Color32::from_rgb(255, 196, 0);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Timer,
    Trainer,
    Stats,
    Scrambles,
    Help,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Ready,
    Inspecting,
    Holding,
    Running,
    Finished,
}

struct GuiApp {
    store: Store,
    rng: Rng,
    tab: Tab,
    note: String,

    // timer tab
    scramble: String,
    phase: Phase,
    inspection_on: bool,
    inspection_started: Option<Instant>,
    held_since: Option<Instant>,
    held_from_inspection: bool,
    held_with_mouse: bool,
    started: Option<Instant>,
    auto_penalty: Penalty,
    last_solve: Option<usize>,

    // trainer tab
    group: &'static str,
    case: &'static Case,
    revealed: bool,
    drill_started: Option<Instant>,
    drill_last: Option<u64>,

    // scrambles tab
    spare_scramble: String,
}

impl GuiApp {
    fn new() -> Self {
        let mut rng = Rng::new();
        let store = Store::load();
        let case = algs::cases_in_group("2-Look OLL")[0];
        let mut app = GuiApp {
            scramble: cube::scramble(&mut rng),
            spare_scramble: cube::scramble(&mut rng),
            store,
            rng,
            // handy for screenshots/testing: CFOP_GUI_TAB=trainer etc.
            tab: match std::env::var("CFOP_GUI_TAB").as_deref() {
                Ok("trainer") => Tab::Trainer,
                Ok("stats") => Tab::Stats,
                Ok("scrambles") => Tab::Scrambles,
                Ok("help") => Tab::Help,
                _ => Tab::Timer,
            },
            note: String::new(),
            phase: Phase::Ready,
            inspection_on: false,
            inspection_started: None,
            held_since: None,
            held_from_inspection: false,
            held_with_mouse: false,
            started: None,
            auto_penalty: Penalty::None,
            last_solve: None,
            group: "2-Look OLL",
            case,
            revealed: false,
            drill_started: None,
            drill_last: None,
        };
        app.case = app.pick_case(None);
        app
    }

    fn fresh_scramble(&mut self) {
        self.scramble = cube::scramble(&mut self.rng);
        self.phase = Phase::Ready;
        self.inspection_started = None;
        self.held_since = None;
        self.started = None;
        self.auto_penalty = Penalty::None;
        self.last_solve = None;
        self.note.clear();
    }

    fn begin_hold(&mut self, from_inspection: bool, with_mouse: bool) {
        self.phase = Phase::Holding;
        self.held_since = Some(Instant::now());
        self.held_from_inspection = from_inspection;
        self.held_with_mouse = with_mouse;
    }

    fn release_hold(&mut self) {
        let held_long_enough = self
            .held_since
            .map(|t| t.elapsed() >= Duration::from_millis(300))
            .unwrap_or(false);
        if !held_long_enough {
            self.phase = if self.held_from_inspection {
                Phase::Inspecting
            } else {
                Phase::Ready
            };
            self.held_since = None;
            self.note = "Hold it a touch longer, then let go.".into();
            return;
        }
        // WCA inspection penalties, same as the terminal version.
        self.auto_penalty = if self.held_from_inspection {
            let waited = self
                .inspection_started
                .map(|t| t.elapsed())
                .unwrap_or_default();
            if waited > Duration::from_secs(17) {
                Penalty::Dnf
            } else if waited > Duration::from_secs(15) {
                Penalty::Plus2
            } else {
                Penalty::None
            }
        } else {
            Penalty::None
        };
        self.phase = Phase::Running;
        self.started = Some(Instant::now());
        self.held_since = None;
        self.note.clear();
    }

    fn stop_timer(&mut self) {
        let Some(started) = self.started else { return };
        let millis = started.elapsed().as_millis() as u64;
        let old_pb = store::best(&self.store.solves);
        let penalty = self.auto_penalty;
        match self.store.add_solve(millis, penalty, self.scramble.clone()) {
            Ok(()) => {
                self.last_solve = Some(self.store.solves.len() - 1);
                let effective = millis + if penalty == Penalty::Plus2 { 2000 } else { 0 };
                self.note = if penalty == Penalty::Dnf {
                    "DNF - inspection ran over 17s. Shake it off.".into()
                } else if old_pb.map_or(false, |pb| effective < pb) {
                    "New PB!".into()
                } else if self.store.solves.len() % 5 == 0 {
                    match store::average_of_last(&self.store.solves, 5) {
                        Some(ao5) => format!("ao5: {}", format_time(ao5)),
                        None => String::new(),
                    }
                } else {
                    String::new()
                };
            }
            Err(e) => {
                self.note = format!("Solve not saved: {e}");
                self.last_solve = None;
            }
        }
        self.phase = Phase::Finished;
        self.started = None;
    }

    fn tweak_last_solve(&mut self, penalty: Penalty) {
        if let Some(i) = self.last_solve {
            if let Some(solve) = self.store.solves.get_mut(i) {
                solve.penalty = if solve.penalty == penalty {
                    Penalty::None
                } else {
                    penalty
                };
            }
            let _ = self.store.save_solves();
        }
    }

    // Weighted pick: cases rated hard have bigger weights, so they show
    // up more. Avoids repeating the case you just did when possible.
    fn pick_case(&mut self, avoid: Option<&str>) -> &'static Case {
        let cases = algs::cases_in_group(self.group);
        for _ in 0..8 {
            let total: u32 = cases
                .iter()
                .map(|c| self.store.case_stat(c.id).weight)
                .sum();
            let mut roll = self.rng.below(total.max(1) as usize) as u32;
            let mut chosen = cases[0];
            for case in &cases {
                let weight = self.store.case_stat(case.id).weight;
                if roll < weight {
                    chosen = case;
                    break;
                }
                roll -= weight;
            }
            if cases.len() == 1 || Some(chosen.id) != avoid {
                return chosen;
            }
        }
        cases[0]
    }

    fn next_case(&mut self) {
        self.case = self.pick_case(Some(self.case.id));
        self.revealed = false;
        self.drill_started = None;
        self.drill_last = None;
    }

    fn space_pressed(&mut self) {
        match self.tab {
            Tab::Timer => match self.phase {
                Phase::Ready => self.begin_hold(false, false),
                Phase::Inspecting => self.begin_hold(true, false),
                Phase::Running => self.stop_timer(),
                Phase::Finished => self.fresh_scramble(),
                Phase::Holding => {}
            },
            Tab::Trainer => {
                if self.drill_started.is_some() {
                    self.stop_drill();
                } else if !self.revealed {
                    self.revealed = true;
                }
            }
            _ => {}
        }
    }

    fn space_released(&mut self) {
        if self.tab == Tab::Timer && self.phase == Phase::Holding {
            self.release_hold();
        }
    }

    fn stop_drill(&mut self) {
        if let Some(started) = self.drill_started.take() {
            let millis = started.elapsed().as_millis() as u64;
            self.drill_last = Some(millis);
            self.note = match self.store.record_drill(self.case.id, millis) {
                Ok(true) => "New best drill!".into(),
                Ok(false) => String::new(),
                Err(e) => format!("Could not save: {e}"),
            };
        }
    }
}

fn show_time(value: Option<u64>) -> String {
    value.map(format_time).unwrap_or_else(|| "-".into())
}

fn draw_net(ui: &mut egui::Ui, scramble: &str, cell: f32) {
    let mut cube = Cube::solved();
    cube.apply(scramble);
    let rows = cube.net_colors();
    let width = 12.0 * cell;
    let height = 9.0 * cell;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    for (r, row) in rows.iter().enumerate() {
        for (c, sticker) in row.iter().enumerate() {
            if let Some(color) = sticker {
                let (red, green, blue) = color.rgb();
                let min = rect.min + egui::vec2(c as f32 * cell, r as f32 * cell);
                let sticker_rect =
                    egui::Rect::from_min_size(min, egui::vec2(cell - 1.5, cell - 1.5));
                painter.rect_filled(
                    sticker_rect,
                    2.0,
                    egui::Color32::from_rgb(red, green, blue),
                );
            }
        }
    }
}

impl GuiApp {
    fn timer_tab(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(6.0);
            ui.label(egui::RichText::new(&self.scramble).size(21.0).strong());
            ui.add_space(8.0);
            if matches!(self.phase, Phase::Ready | Phase::Inspecting) {
                draw_net(ui, &self.scramble.clone(), 17.0);
                ui.add_space(6.0);
            }

            let (text, colour) = match self.phase {
                Phase::Ready => ("0.00".to_string(), egui::Color32::WHITE),
                Phase::Inspecting => {
                    let waited = self
                        .inspection_started
                        .map(|t| t.elapsed().as_secs_f64())
                        .unwrap_or(0.0);
                    if waited < 15.0 {
                        (format!("{:.1}", 15.0 - waited), AMBER)
                    } else if waited < 17.0 {
                        ("+2".into(), AMBER)
                    } else {
                        ("DNF".into(), RED)
                    }
                }
                Phase::Holding => {
                    let armed = self
                        .held_since
                        .map(|t| t.elapsed() >= Duration::from_millis(300))
                        .unwrap_or(false);
                    ("0.00".into(), if armed { GREEN } else { AMBER })
                }
                Phase::Running => {
                    let millis = self
                        .started
                        .map(|t| t.elapsed().as_millis() as u64)
                        .unwrap_or(0);
                    (format_time(millis), egui::Color32::WHITE)
                }
                Phase::Finished => {
                    let text = self
                        .last_solve
                        .and_then(|i| self.store.solves.get(i))
                        .map(|s| s.display())
                        .unwrap_or_else(|| "0.00".into());
                    (text, GREEN)
                }
            };
            ui.label(egui::RichText::new(text).size(92.0).strong().color(colour));

            if !self.note.is_empty() {
                ui.label(egui::RichText::new(&self.note).color(AMBER).size(16.0));
            }
            ui.add_space(8.0);

            // Big hold button for mouse users; space works too.
            let button_text = match self.phase {
                Phase::Ready | Phase::Inspecting => "Hold, then release to start",
                Phase::Holding => "Release!",
                Phase::Running => "Stop",
                Phase::Finished => "Next scramble",
            };
            let button = egui::Button::new(egui::RichText::new(button_text).size(20.0))
                .min_size(egui::vec2(340.0, 56.0));
            let response = ui.add(button);
            match self.phase {
                Phase::Ready | Phase::Inspecting => {
                    if response.is_pointer_button_down_on() && self.phase != Phase::Holding {
                        let from_inspection = self.phase == Phase::Inspecting;
                        self.begin_hold(from_inspection, true);
                    }
                }
                Phase::Holding => {
                    if self.held_with_mouse && !response.is_pointer_button_down_on() {
                        self.release_hold();
                    }
                }
                Phase::Running => {
                    if response.clicked() {
                        self.stop_timer();
                    }
                }
                Phase::Finished => {
                    if response.clicked() {
                        self.fresh_scramble();
                    }
                }
            }

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                let row_width = if self.phase == Phase::Finished { 520.0 } else { 300.0 };
                ui.add_space(((ui.available_width() - row_width) / 2.0).max(0.0));
                ui.checkbox(&mut self.inspection_on, "15s inspection");
                if self.inspection_on
                    && self.phase == Phase::Ready
                    && ui.button("Start inspection").clicked()
                {
                    self.phase = Phase::Inspecting;
                    self.inspection_started = Some(Instant::now());
                }
                if ui.button("New scramble").clicked() {
                    self.fresh_scramble();
                }
                if self.phase == Phase::Finished {
                    if ui.button("+2").clicked() {
                        self.tweak_last_solve(Penalty::Plus2);
                    }
                    if ui.button("DNF").clicked() {
                        self.tweak_last_solve(Penalty::Dnf);
                    }
                    if ui.button("Undo solve").clicked() {
                        if let Some(i) = self.last_solve {
                            if i < self.store.solves.len() {
                                self.store.solves.remove(i);
                                let _ = self.store.save_solves();
                            }
                        }
                        self.fresh_scramble();
                        self.note = "Solve deleted.".into();
                    }
                }
            });

            ui.add_space(12.0);
            let solves = &self.store.solves;
            ui.label(
                egui::RichText::new(format!(
                    "{} solves   ·   PB {}   ·   ao5 {}   ·   ao12 {}",
                    solves.len(),
                    show_time(store::best(solves)),
                    show_time(store::average_of_last(solves, 5)),
                    show_time(store::average_of_last(solves, 12)),
                ))
                .size(16.0),
            );
            ui.label(
                egui::RichText::new("Tip: hold SPACE and release to start, SPACE to stop.")
                    .weak(),
            );
        });
    }

    fn trainer_tab(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for group in algs::GROUPS {
                if ui.selectable_label(self.group == group, group).clicked()
                    && self.group != group
                {
                    self.group = group;
                    self.next_case();
                }
            }
        });
        ui.add_space(16.0);
        let stat = self.store.case_stat(self.case.id);
        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new(format!("{} · {} reps", self.case.group, stat.reps))
                    .weak(),
            );
            ui.label(egui::RichText::new(self.case.name).size(34.0).strong());
            ui.add_space(6.0);
            ui.label(egui::RichText::new(self.case.recognition).size(16.0));
            ui.add_space(22.0);
            if self.revealed {
                ui.label(
                    egui::RichText::new(self.case.alg)
                        .size(28.0)
                        .strong()
                        .color(GREEN),
                );
            } else {
                ui.label(egui::RichText::new("· · ·  algorithm hidden  · · ·").weak().size(18.0));
            }
            ui.add_space(22.0);

            if let Some(started) = self.drill_started {
                ui.label(
                    egui::RichText::new(format!(
                        "Drill: {}",
                        format_time(started.elapsed().as_millis() as u64)
                    ))
                    .size(26.0)
                    .strong(),
                );
            } else if let Some(last) = self.drill_last {
                ui.label(format!(
                    "Last drill: {} · best: {}",
                    format_time(last),
                    show_time(stat.best_drill_millis)
                ));
            } else if let Some(best) = stat.best_drill_millis {
                ui.label(egui::RichText::new(format!("Best drill: {}", format_time(best))).weak());
            }
            if !self.note.is_empty() {
                ui.label(egui::RichText::new(&self.note).color(AMBER));
            }
            ui.add_space(14.0);

            ui.horizontal(|ui| {
                ui.add_space(((ui.available_width() - 340.0) / 2.0).max(0.0));
                if !self.revealed && ui.button("Reveal (Space)").clicked() {
                    self.revealed = true;
                }
                if self.drill_started.is_some() {
                    if ui.button("Stop drill (Space)").clicked() {
                        self.stop_drill();
                    }
                } else if ui.button("Drill execution").clicked() {
                    self.revealed = true;
                    self.drill_started = Some(Instant::now());
                    self.note.clear();
                }
                if ui.button("Skip case").clicked() {
                    self.next_case();
                }
            });

            if self.revealed && self.drill_started.is_none() {
                ui.add_space(10.0);
                ui.label("How well did you know it?");
                ui.horizontal(|ui| {
                    ui.add_space(((ui.available_width() - 380.0) / 2.0).max(0.0));
                    for (rating, label) in
                        [(1, "1 · Again"), (2, "2 · Hard"), (3, "3 · Good"), (4, "4 · Easy")]
                    {
                        if ui.button(label).clicked() {
                            if let Err(e) = self.store.rate_case(self.case.id, rating) {
                                self.note = format!("Could not save: {e}");
                            }
                            self.next_case();
                        }
                    }
                });
            }
        });
    }

    fn stats_tab(&mut self, ui: &mut egui::Ui) {
        let solves = &self.store.solves;
        egui::Grid::new("summary").num_columns(2).spacing([24.0, 6.0]).show(ui, |ui| {
            ui.label("Solves");
            ui.label(solves.len().to_string());
            ui.end_row();
            ui.label("PB (single)");
            ui.label(show_time(store::best(solves)));
            ui.end_row();
            ui.label("Mean");
            ui.label(show_time(store::mean(solves)));
            ui.end_row();
            ui.label("Current ao5 / best ao5");
            ui.label(format!(
                "{} / {}",
                show_time(store::average_of_last(solves, 5)),
                show_time(store::best_average(solves, 5))
            ));
            ui.end_row();
            ui.label("Current ao12 / best ao12");
            ui.label(format!(
                "{} / {}",
                show_time(store::average_of_last(solves, 12)),
                show_time(store::best_average(solves, 12))
            ));
            ui.end_row();
        });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if ui.button("Export CSV").clicked() {
                let path = std::env::current_dir()
                    .unwrap_or_else(|_| ".".into())
                    .join("cfop-solves.csv");
                self.note = match std::fs::write(&path, self.store.export_csv()) {
                    Ok(()) => format!("Exported to {}", path.display()),
                    Err(e) => format!("Export failed: {e}"),
                };
            }
            if ui.button("Delete last solve").clicked() {
                if self.store.solves.pop().is_some() {
                    self.note = match self.store.save_solves() {
                        Ok(()) => "Deleted last solve.".into(),
                        Err(e) => format!("Could not save: {e}"),
                    };
                }
            }
        });
        if !self.note.is_empty() {
            ui.label(egui::RichText::new(&self.note).color(AMBER));
        }
        ui.add_space(10.0);
        ui.heading("Recent solves");
        egui::ScrollArea::vertical().show(ui, |ui| {
            egui::Grid::new("history").num_columns(4).striped(true).spacing([18.0, 4.0]).show(
                ui,
                |ui| {
                    let total = self.store.solves.len();
                    for (offset, solve) in self.store.solves.iter().rev().enumerate() {
                        ui.label(format!("#{}", total - offset));
                        ui.label(egui::RichText::new(solve.display()).strong());
                        ui.label(format_timestamp(solve.timestamp));
                        ui.label(egui::RichText::new(&solve.scramble).weak());
                        ui.end_row();
                    }
                },
            );
            if self.store.solves.is_empty() {
                ui.label("No solves yet. Hit the timer!");
            }
        });
    }

    fn scrambles_tab(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(8.0);
            ui.label(egui::RichText::new(&self.spare_scramble).size(22.0).strong());
            ui.add_space(14.0);
            draw_net(ui, &self.spare_scramble.clone(), 20.0);
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                if ui.button("New scramble").clicked() {
                    self.spare_scramble = cube::scramble(&mut self.rng);
                    self.note.clear();
                }
                if ui.button("Copy scramble").clicked() {
                    ui.ctx().copy_text(self.spare_scramble.clone());
                    self.note = "Copied.".into();
                }
                if ui.button("Use in timer").clicked() {
                    self.scramble = self.spare_scramble.clone();
                    self.phase = Phase::Ready;
                    self.tab = Tab::Timer;
                }
            });
            if !self.note.is_empty() {
                ui.label(egui::RichText::new(&self.note).color(AMBER));
            }
        });
    }

    fn help_tab(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.heading("How to use");
            ui.label("Timer: hold SPACE (or hold the big button) until it turns green, release to start, press SPACE to stop. Solves save automatically. Turn on 15s inspection for WCA-style countdown with automatic +2/DNF.");
            ui.add_space(6.0);
            ui.label("Algorithm Trainer: recall the algorithm from the case name and recognition tip, reveal it, then rate yourself 1-4. Hard cases come back more often. Drill mode times your execution.");
            ui.add_space(6.0);
            ui.label("Stats: PB, mean, ao5/ao12 with WCA trimming, full history and CSV export. The GUI and terminal versions share the same saved data.");
            ui.add_space(12.0);
            ui.heading("Common problems");
            ui.label("• Window too small: drag it bigger; the cube preview needs room.");
            ui.label("• SPACE does nothing: click inside the window first so it has keyboard focus.");
            ui.label("• Solves not saving: check the data folder below is writable, or set CFOP_TRAINER_DATA.");
            ui.label("• Windows SmartScreen / macOS Gatekeeper: the binaries are unsigned; see the README in the repo for the exact clicks.");
            ui.add_space(12.0);
            ui.label(format!("Data folder: {}", self.store.dir.display()));
            ui.label(format!("Version: {VERSION}"));
            ui.hyperlink_to(
                "Terms and Conditions",
                "https://github.com/FrostedFox0/cfop-trainer/blob/main/TERMS.md",
            );
            ui.hyperlink_to(
                "Privacy Policy (collects nothing, everything stays local)",
                "https://github.com/FrostedFox0/cfop-trainer/blob/main/PRIVACY.md",
            );
            ui.hyperlink_to(
                "Source code and releases",
                "https://github.com/FrostedFox0/cfop-trainer",
            );
        });
    }
}

impl eframe::App for GuiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Ctrl+1..5 jumps between tabs
        if ctx.input(|i| i.modifiers.ctrl) {
            for (key, tab) in [
                (egui::Key::Num1, Tab::Timer),
                (egui::Key::Num2, Tab::Trainer),
                (egui::Key::Num3, Tab::Stats),
                (egui::Key::Num4, Tab::Scrambles),
                (egui::Key::Num5, Tab::Help),
            ] {
                if ctx.input(|i| i.key_pressed(key)) {
                    self.tab = tab;
                }
            }
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Space)) {
            self.space_pressed();
        }
        if ctx.input(|i| i.key_released(egui::Key::Space)) {
            self.space_released();
        }
        if self.tab == Tab::Trainer && self.revealed && self.drill_started.is_none() {
            for (key, rating) in [
                (egui::Key::Num1, 1),
                (egui::Key::Num2, 2),
                (egui::Key::Num3, 3),
                (egui::Key::Num4, 4),
            ] {
                if ctx.input(|i| i.key_pressed(key)) {
                    if let Err(e) = self.store.rate_case(self.case.id, rating) {
                        self.note = format!("Could not save: {e}");
                    }
                    self.next_case();
                }
            }
        }
        // Keep the clock smooth while anything is counting.
        if matches!(self.phase, Phase::Running | Phase::Inspecting | Phase::Holding)
            || self.drill_started.is_some()
        {
            ctx.request_repaint_after(Duration::from_millis(16));
        }

        egui::TopBottomPanel::top("tabs").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("■").color(RED).size(18.0));
                ui.label(egui::RichText::new("CFOP Trainer").strong().size(18.0));
                ui.separator();
                for (tab, label) in [
                    (Tab::Timer, "Timer"),
                    (Tab::Trainer, "Algorithm Trainer"),
                    (Tab::Stats, "Stats"),
                    (Tab::Scrambles, "Scrambles"),
                    (Tab::Help, "Help"),
                ] {
                    if ui.selectable_label(self.tab == tab, label).clicked() {
                        self.tab = tab;
                        self.note.clear();
                    }
                }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| match self.tab {
            Tab::Timer => self.timer_tab(ui),
            Tab::Trainer => self.trainer_tab(ui),
            Tab::Stats => self.stats_tab(ui),
            Tab::Scrambles => self.scrambles_tab(ui),
            Tab::Help => self.help_tab(ui),
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("CFOP Trainer")
            .with_inner_size([980.0, 720.0])
            .with_min_inner_size([760.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "CFOP Trainer",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(GuiApp::new()))
        }),
    )
}
