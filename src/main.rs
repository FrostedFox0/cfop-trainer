//! CFOP Trainer — a fast, open-source, multi-purpose speedcubing trainer.
//!
//! Run with no arguments for the interactive trainer, or use the CLI:
//! `scramble`, `algs`, `stats`, `export`, `add`. See `--help`.

mod algs;
mod cube;
mod store;

use algs::Case;
use cube::{Cube, Rng};
use std::io::{self, IsTerminal, Write};
use std::time::{Duration, Instant};
use store::{format_time, format_timestamp, Penalty, Store};

use crossterm::event::{
    self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers,
    KeyboardEnhancementFlags, PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use crossterm::terminal;
use crossterm::{cursor, execute};

const VERSION: &str = env!("CARGO_PKG_VERSION");

// ---------- small ANSI helpers ----------

fn bold(s: &str) -> String {
    format!("\x1b[1m{s}\x1b[0m")
}
fn dim(s: &str) -> String {
    format!("\x1b[2m{s}\x1b[0m")
}
fn coloured(code: u8, s: &str) -> String {
    format!("\x1b[38;5;{code}m{s}\x1b[0m")
}
fn accent(s: &str) -> String {
    coloured(196, s) // cube red, the app accent
}
fn green(s: &str) -> String {
    coloured(40, s)
}
fn yellow(s: &str) -> String {
    coloured(226, s)
}

fn visible_width(s: &str) -> usize {
    let mut width = 0;
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            for c in chars.by_ref() {
                if c == 'm' {
                    break;
                }
            }
        } else {
            width += 1;
        }
    }
    width
}

fn centre(s: &str, width: usize) -> String {
    let w = visible_width(s);
    if w >= width {
        s.to_string()
    } else {
        format!("{}{}", " ".repeat((width - w) / 2), s)
    }
}

/// Big block-digit rendering for the timer, e.g. `40.00`.
fn big_text(text: &str) -> Vec<String> {
    fn glyph(c: char) -> [&'static str; 5] {
        match c {
            '0' => ["###", "# #", "# #", "# #", "###"],
            '1' => [" # ", "## ", " # ", " # ", "###"],
            '2' => ["###", "  #", "###", "#  ", "###"],
            '3' => ["###", "  #", " ##", "  #", "###"],
            '4' => ["# #", "# #", "###", "  #", "  #"],
            '5' => ["###", "#  ", "###", "  #", "###"],
            '6' => ["###", "#  ", "###", "# #", "###"],
            '7' => ["###", "  #", " # ", " # ", " # "],
            '8' => ["###", "# #", "###", "# #", "###"],
            '9' => ["###", "# #", "###", "  #", "###"],
            ':' => ["   ", " # ", "   ", " # ", "   "],
            '.' => ["   ", "   ", "   ", "   ", " # "],
            _ => ["   ", "   ", "   ", "   ", "   "],
        }
    }
    let mut rows = vec![String::new(); 5];
    for (i, c) in text.chars().enumerate() {
        let g = glyph(c);
        for (row, pattern) in rows.iter_mut().zip(g.iter()) {
            if i > 0 {
                row.push_str("  ");
            }
            for p in pattern.chars() {
                row.push_str(if p == '#' { "██" } else { "  " });
            }
        }
    }
    rows
}

fn base64(data: &[u8]) -> String {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        out.push(TABLE[(b[0] >> 2) as usize] as char);
        out.push(TABLE[(((b[0] & 3) << 4) | (b[1] >> 4)) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[(((b[1] & 15) << 2) | (b[2] >> 6)) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(b[2] & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

// ---------- app state ----------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Menu,
    Timer,
    TrainerSelect,
    Trainer,
    Stats,
    Scramble,
    Help,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TimerPhase {
    Ready,
    Inspecting,
    Holding,
    Running,
    Finished,
}

struct Timer {
    scramble: String,
    phase: TimerPhase,
    inspection_enabled: bool,
    inspect_start: Option<Instant>,
    hold_start: Option<Instant>,
    hold_from_inspection: bool,
    start: Option<Instant>,
    auto_penalty: Penalty,
    last_index: Option<usize>,
    message: String,
}

impl Timer {
    fn new(rng: &mut Rng) -> Self {
        Timer {
            scramble: cube::scramble(rng),
            phase: TimerPhase::Ready,
            inspection_enabled: false,
            inspect_start: None,
            hold_start: None,
            hold_from_inspection: false,
            start: None,
            auto_penalty: Penalty::None,
            last_index: None,
            message: String::new(),
        }
    }

    fn next_scramble(&mut self, rng: &mut Rng) {
        self.scramble = cube::scramble(rng);
        self.phase = TimerPhase::Ready;
        self.inspect_start = None;
        self.hold_start = None;
        self.start = None;
        self.auto_penalty = Penalty::None;
        self.last_index = None;
        self.message.clear();
    }
}

struct Trainer {
    group: &'static str,
    case: &'static Case,
    revealed: bool,
    drill_start: Option<Instant>,
    drill_last: Option<u64>,
    message: String,
}

struct App {
    store: Store,
    rng: Rng,
    screen: Screen,
    menu_index: usize,
    trainer_select_index: usize,
    timer: Timer,
    trainer: Option<Trainer>,
    scramble_text: String,
    stats_scroll: usize,
    message: String,
    release_events_seen: bool,
    should_quit: bool,
}

const MENU: [(&str, &str); 6] = [
    ("Timer", "Scramble, inspection, hold-space timer, +2 / DNF, PBs and averages"),
    ("Algorithm Trainer", "2-look OLL, full PLL and F2L triggers with spaced repetition"),
    ("Stats & History", "PB, ao5, ao12, every solve, CSV export"),
    ("Scramble Generator", "Fresh scrambles with a coloured cube preview"),
    ("Help / How to Use", "Controls, tips and fixes for common problems"),
    ("Quit", "Your solves are saved automatically"),
];

impl App {
    fn new() -> App {
        let mut rng = Rng::new();
        let timer = Timer::new(&mut rng);
        let scramble_text = cube::scramble(&mut rng);
        App {
            store: Store::load(),
            rng,
            screen: Screen::Menu,
            menu_index: 0,
            trainer_select_index: 0,
            timer,
            trainer: None,
            scramble_text,
            stats_scroll: 0,
            message: String::new(),
            release_events_seen: false,
            should_quit: false,
        }
    }

    fn pick_case(&mut self, group: &'static str, avoid: Option<&str>) -> &'static Case {
        let cases = algs::cases_in_group(group);
        for _ in 0..8 {
            let total: u32 = cases.iter().map(|c| self.store.case_stat(c.id).weight).sum();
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

    fn open_trainer(&mut self, group: &'static str) {
        let case = self.pick_case(group, None);
        self.trainer = Some(Trainer {
            group,
            case,
            revealed: false,
            drill_start: None,
            drill_last: None,
            message: String::new(),
        });
        self.screen = Screen::Trainer;
    }

    fn next_case(&mut self) {
        if let Some(trainer) = &self.trainer {
            let (group, avoid) = (trainer.group, trainer.case.id);
            let case = self.pick_case(group, Some(avoid));
            if let Some(trainer) = &mut self.trainer {
                trainer.case = case;
                trainer.revealed = false;
                trainer.drill_start = None;
                trainer.drill_last = None;
            }
        }
    }
}

// ---------- stats summary (shared by TUI and CLI) ----------

fn opt_time(value: Option<u64>) -> String {
    value.map(format_time).unwrap_or_else(|| "-".to_string())
}

fn summary_lines(store: &Store) -> Vec<String> {
    let solves = &store.solves;
    vec![
        format!("Solves:        {}", solves.len()),
        format!("PB (single):   {}", opt_time(store::best(solves))),
        format!("Mean:          {}", opt_time(store::mean(solves))),
        format!(
            "Current ao5:   {}    Best ao5:  {}",
            opt_time(store::average_of_last(solves, 5)),
            opt_time(store::best_average(solves, 5))
        ),
        format!(
            "Current ao12:  {}    Best ao12: {}",
            opt_time(store::average_of_last(solves, 12)),
            opt_time(store::best_average(solves, 12))
        ),
    ]
}

// ---------- drawing ----------

fn header(width: usize) -> Vec<String> {
    vec![
        centre(&format!("{}  {}", accent("■"), bold("CFOP TRAINER")), width),
        centre(&dim(&format!("v{VERSION} · timer · algorithms · stats")), width),
        String::new(),
    ]
}

fn draw(app: &App, width: usize, height: usize) -> Vec<String> {
    if width < 64 || height < 20 {
        return vec![
            String::new(),
            centre(&bold("Terminal too small"), width),
            centre("Make the window bigger (at least 64 x 20),", width),
            centre("or press Ctrl+C to quit.", width),
        ];
    }
    let mut lines = header(width);
    match app.screen {
        Screen::Menu => {
            for (i, (title, desc)) in MENU.iter().enumerate() {
                let marker = if i == app.menu_index { accent("▶") } else { " ".to_string() };
                let title = if i == app.menu_index { bold(title) } else { title.to_string() };
                lines.push(format!("  {marker} {}. {title}", i + 1));
                lines.push(format!("       {}", dim(desc)));
            }
            lines.push(String::new());
            let solves = &app.store.solves;
            lines.push(centre(
                &format!(
                    "{} {} · PB {} · ao5 {}",
                    solves.len(),
                    if solves.len() == 1 { "solve" } else { "solves" },
                    opt_time(store::best(solves)),
                    opt_time(store::average_of_last(solves, 5))
                ),
                width,
            ));
            lines.push(String::new());
            lines.push(centre(&dim("↑/↓ or j/k to move · Enter to open · q to quit"), width));
        }
        Screen::Timer => draw_timer(app, width, height, &mut lines),
        Screen::TrainerSelect => {
            lines.push(format!("  {}", bold("What do you want to train?")));
            lines.push(String::new());
            for (i, group) in algs::GROUPS.iter().enumerate() {
                let count = algs::cases_in_group(group).len();
                let marker = if i == app.trainer_select_index { accent("▶") } else { " ".into() };
                let name = if i == app.trainer_select_index { bold(group) } else { group.to_string() };
                lines.push(format!("  {marker} {}. {name}  {}", i + 1, dim(&format!("({count} cases)"))));
            }
            lines.push(String::new());
            lines.push(centre(
                &dim("Cases you rate hard come back more often. Esc to go back."),
                width,
            ));
        }
        Screen::Trainer => draw_trainer(app, width, &mut lines),
        Screen::Stats => {
            for line in summary_lines(&app.store) {
                lines.push(format!("  {line}"));
            }
            lines.push(String::new());
            lines.push(format!("  {}", bold("Recent solves (newest first)")));
            let solves = &app.store.solves;
            if solves.is_empty() {
                lines.push(format!("  {}", dim("No solves yet. Hit the timer!")));
            }
            let room = height.saturating_sub(lines.len() + 4);
            for (offset, solve) in solves.iter().rev().skip(app.stats_scroll).take(room).enumerate() {
                let number = solves.len() - app.stats_scroll - offset;
                lines.push(format!(
                    "  #{:<4} {:>10}  {}  {}",
                    number,
                    solve.display(),
                    dim(&format_timestamp(solve.timestamp)),
                    dim(&solve.scramble.chars().take(28).collect::<String>())
                ));
            }
            lines.push(String::new());
            lines.push(centre(
                &dim("j/k scroll · e export CSV · u delete last solve · Esc back"),
                width,
            ));
        }
        Screen::Scramble => {
            lines.push(centre(&bold(&app.scramble_text), width));
            lines.push(String::new());
            let mut cube = Cube::solved();
            cube.apply(&app.scramble_text);
            for line in cube.net_lines() {
                lines.push(centre(&line, width));
            }
            lines.push(String::new());
            lines.push(centre(
                &dim("Space / n: new scramble · c: copy scramble · Esc: back"),
                width,
            ));
        }
        Screen::Help => {
            let help = [
                ("Timer", "Hold SPACE until it turns green, release to start."),
                ("", "Press SPACE (or any key) to stop. Solves save automatically."),
                ("", "After a solve: 2 = +2 penalty, d = DNF, u = undo, Enter = next."),
                ("", "Press i to toggle 15s WCA inspection, Enter to start it."),
                ("Trainer", "Try to recall the algorithm, SPACE reveals it."),
                ("", "Rate yourself 1-4. Hard cases come back more often."),
                ("", "Press t to drill execution speed against the clock."),
                ("CLI", "cfop-trainer scramble 5 | algs pll | stats | export | add 12.34"),
                ("Data", "Saved automatically. Run `stats` to see where."),
                ("", "Set CFOP_TRAINER_DATA to use a different folder."),
                ("Fixes", "Space not starting? Press SPACE again instead of releasing."),
                ("", "No colours? Use Windows Terminal / a modern terminal."),
                ("", "Window too small? Resize to at least 64 x 20."),
            ];
            for (label, text) in help {
                lines.push(format!("  {:<8} {text}", bold(label)));
            }
            lines.push(String::new());
            lines.push(centre(&dim("Esc to go back"), width));
        }
    }
    if !app.message.is_empty() {
        lines.push(String::new());
        lines.push(centre(&yellow(&app.message), width));
    }
    lines
}

fn draw_timer(app: &App, width: usize, height: usize, lines: &mut Vec<String>) {
    let timer = &app.timer;
    // Scramble wrapped over two lines.
    let moves: Vec<&str> = timer.scramble.split_whitespace().collect();
    let half = moves.len() / 2;
    lines.push(centre(&bold(&moves[..half].join(" ")), width));
    lines.push(centre(&bold(&moves[half..].join(" ")), width));
    lines.push(String::new());

    if height >= 30 && matches!(timer.phase, TimerPhase::Ready | TimerPhase::Inspecting) {
        let mut cube = Cube::solved();
        cube.apply(&timer.scramble);
        for line in cube.net_lines() {
            lines.push(centre(&line, width));
        }
        lines.push(String::new());
    }

    let (display, colour): (String, fn(&str) -> String) = match timer.phase {
        TimerPhase::Ready => ("0.00".into(), |s| s.to_string()),
        TimerPhase::Inspecting => {
            let elapsed = timer.inspect_start.map(|t| t.elapsed()).unwrap_or_default();
            let remaining = 15.0 - elapsed.as_secs_f64();
            if remaining >= 0.0 {
                (format!("{remaining:.1}"), yellow)
            } else if elapsed.as_secs() < 17 {
                ("+2".into(), yellow)
            } else {
                ("DNF".into(), accent)
            }
        }
        TimerPhase::Holding => {
            let held = timer.hold_start.map(|t| t.elapsed()).unwrap_or_default();
            if held >= Duration::from_millis(300) {
                ("0.00".into(), green)
            } else {
                ("0.00".into(), yellow)
            }
        }
        TimerPhase::Running => {
            let elapsed = timer.start.map(|t| t.elapsed()).unwrap_or_default();
            (format_time(elapsed.as_millis() as u64), |s| s.to_string())
        }
        TimerPhase::Finished => {
            let text = timer
                .last_index
                .and_then(|i| app.store.solves.get(i))
                .map(|s| s.display())
                .unwrap_or_else(|| "0.00".into());
            (text, green)
        }
    };
    // Big digits only handle digits/:/. — strip penalty decorations.
    let big_source: String = display
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == ':' || *c == '.')
        .collect();
    if big_source.is_empty() || display == "DNF" || display == "+2" {
        lines.push(String::new());
        lines.push(centre(&bold(&colour(&display)), width));
        lines.push(String::new());
        lines.push(String::new());
        lines.push(String::new());
    } else {
        for row in big_text(&big_source) {
            lines.push(centre(&colour(&row), width));
        }
    }
    lines.push(String::new());

    if !timer.message.is_empty() {
        lines.push(centre(&yellow(&timer.message), width));
    }

    let hint = match timer.phase {
        TimerPhase::Ready => {
            if timer.inspection_enabled {
                "Enter: start inspection · hold SPACE: start solve · n: new scramble · i: inspection off · Esc: menu"
            } else {
                "Hold SPACE, release to start · n: new scramble · i: inspection on · Esc: menu"
            }
        }
        TimerPhase::Inspecting => "Hold SPACE, release to start · Esc: cancel inspection",
        TimerPhase::Holding => {
            let held = timer.hold_start.map(|t| t.elapsed()).unwrap_or_default();
            if held >= Duration::from_millis(300) {
                "Release SPACE to go!"
            } else {
                "Keep holding..."
            }
        }
        TimerPhase::Running => "Press SPACE to stop",
        TimerPhase::Finished => "Enter: next scramble · 2: +2 · d: DNF · u: undo · Esc: menu",
    };
    lines.push(centre(&dim(hint), width));

    let solves = &app.store.solves;
    lines.push(centre(
        &format!(
            "{} {} · PB {} · ao5 {} · ao12 {}",
            solves.len(),
            if solves.len() == 1 { "solve" } else { "solves" },
            opt_time(store::best(solves)),
            opt_time(store::average_of_last(solves, 5)),
            opt_time(store::average_of_last(solves, 12))
        ),
        width,
    ));
}

fn draw_trainer(app: &App, width: usize, lines: &mut Vec<String>) {
    let Some(trainer) = &app.trainer else { return };
    let case = trainer.case;
    let stat = app.store.case_stat(case.id);
    lines.push(centre(&dim(&format!("{} · {} reps", case.group, stat.reps)), width));
    lines.push(String::new());
    lines.push(centre(&bold(case.name), width));
    lines.push(String::new());
    lines.push(centre(case.recognition, width));
    lines.push(String::new());
    lines.push(String::new());
    if trainer.revealed {
        lines.push(centre(&green(&bold(case.alg)), width));
    } else {
        lines.push(centre(&dim("· · ·  algorithm hidden  · · ·"), width));
    }
    lines.push(String::new());
    lines.push(String::new());

    if let Some(start) = trainer.drill_start {
        let elapsed = start.elapsed().as_millis() as u64;
        lines.push(centre(&bold(&format!("Drill: {}", format_time(elapsed))), width));
    } else if let Some(last) = trainer.drill_last {
        let best = stat.best_drill_millis.map(format_time).unwrap_or_else(|| "-".into());
        lines.push(centre(
            &format!("Last drill: {} · best: {}", format_time(last), best),
            width,
        ));
    } else if let Some(best) = stat.best_drill_millis {
        lines.push(centre(&dim(&format!("Best drill: {}", format_time(best))), width));
    }
    if !trainer.message.is_empty() {
        lines.push(centre(&yellow(&trainer.message), width));
    }
    lines.push(String::new());
    let hint = if trainer.drill_start.is_some() {
        "SPACE: stop drill"
    } else if trainer.revealed {
        "Rate: 1 again · 2 hard · 3 good · 4 easy · t: drill · n: skip · Esc: back"
    } else {
        "SPACE: reveal algorithm · t: drill · n: skip · Esc: back"
    };
    lines.push(centre(&dim(hint), width));
}

// ---------- input handling ----------

fn is_press(key: &KeyEvent) -> bool {
    key.kind == KeyEventKind::Press
}

fn handle_key(app: &mut App, key: KeyEvent) {
    if key.kind == KeyEventKind::Release {
        app.release_events_seen = true;
    }
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
        app.should_quit = true;
        return;
    }
    match app.screen {
        Screen::Menu => {
            if !is_press(&key) {
                return;
            }
            match key.code {
                KeyCode::Up | KeyCode::Char('k') => {
                    app.menu_index = (app.menu_index + MENU.len() - 1) % MENU.len();
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    app.menu_index = (app.menu_index + 1) % MENU.len();
                }
                KeyCode::Char('q') | KeyCode::Esc => app.should_quit = true,
                KeyCode::Char(c) if ('1'..='6').contains(&c) => {
                    app.menu_index = c as usize - '1' as usize;
                    open_menu_item(app);
                }
                KeyCode::Enter => open_menu_item(app),
                _ => {}
            }
        }
        Screen::Timer => handle_timer_key(app, key),
        Screen::TrainerSelect => {
            if !is_press(&key) {
                return;
            }
            match key.code {
                KeyCode::Up | KeyCode::Char('k') => {
                    app.trainer_select_index =
                        (app.trainer_select_index + algs::GROUPS.len() - 1) % algs::GROUPS.len();
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    app.trainer_select_index =
                        (app.trainer_select_index + 1) % algs::GROUPS.len();
                }
                KeyCode::Esc | KeyCode::Char('q') => app.screen = Screen::Menu,
                KeyCode::Char(c) if ('1'..='4').contains(&c) => {
                    app.open_trainer(algs::GROUPS[c as usize - '1' as usize]);
                }
                KeyCode::Enter => app.open_trainer(algs::GROUPS[app.trainer_select_index]),
                _ => {}
            }
        }
        Screen::Trainer => handle_trainer_key(app, key),
        Screen::Stats => {
            if !is_press(&key) {
                return;
            }
            match key.code {
                KeyCode::Esc | KeyCode::Char('q') => app.screen = Screen::Menu,
                KeyCode::Down | KeyCode::Char('j') => {
                    let max = app.store.solves.len().saturating_sub(1);
                    app.stats_scroll = (app.stats_scroll + 1).min(max);
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    app.stats_scroll = app.stats_scroll.saturating_sub(1);
                }
                KeyCode::Char('u') => {
                    if app.store.solves.pop().is_some() {
                        app.message = match app.store.save_solves() {
                            Ok(()) => "Deleted last solve.".into(),
                            Err(e) => format!("Could not save: {e}"),
                        };
                    }
                }
                KeyCode::Char('e') => {
                    let path = std::env::current_dir()
                        .unwrap_or_else(|_| ".".into())
                        .join("cfop-solves.csv");
                    app.message = match std::fs::write(&path, app.store.export_csv()) {
                        Ok(()) => format!("Exported to {}", path.display()),
                        Err(e) => format!("Export failed: {e}"),
                    };
                }
                _ => {}
            }
        }
        Screen::Scramble => {
            if !is_press(&key) {
                return;
            }
            match key.code {
                KeyCode::Esc | KeyCode::Char('q') => app.screen = Screen::Menu,
                KeyCode::Char(' ') | KeyCode::Char('n') | KeyCode::Enter => {
                    app.scramble_text = cube::scramble(&mut app.rng);
                    app.message.clear();
                }
                KeyCode::Char('c') => {
                    // OSC 52 clipboard copy; harmless if unsupported.
                    print!("\x1b]52;c;{}\x07", base64(app.scramble_text.as_bytes()));
                    let _ = io::stdout().flush();
                    app.message = "Scramble copied (if your terminal supports it).".into();
                }
                _ => {}
            }
        }
        Screen::Help => {
            if is_press(&key) && matches!(key.code, KeyCode::Esc | KeyCode::Char('q') | KeyCode::Enter) {
                app.screen = Screen::Menu;
            }
        }
    }
}

fn open_menu_item(app: &mut App) {
    app.message.clear();
    match app.menu_index {
        0 => app.screen = Screen::Timer,
        1 => app.screen = Screen::TrainerSelect,
        2 => {
            app.stats_scroll = 0;
            app.screen = Screen::Stats;
        }
        3 => app.screen = Screen::Scramble,
        4 => app.screen = Screen::Help,
        _ => app.should_quit = true,
    }
}

fn start_run(app: &mut App) {
    let timer = &mut app.timer;
    timer.auto_penalty = if timer.hold_from_inspection {
        let elapsed = timer.inspect_start.map(|t| t.elapsed()).unwrap_or_default();
        if elapsed > Duration::from_secs(17) {
            Penalty::Dnf
        } else if elapsed > Duration::from_secs(15) {
            Penalty::Plus2
        } else {
            Penalty::None
        }
    } else {
        Penalty::None
    };
    timer.phase = TimerPhase::Running;
    timer.start = Some(Instant::now());
    timer.hold_start = None;
    timer.message.clear();
}

fn stop_run(app: &mut App) {
    let Some(start) = app.timer.start else { return };
    let millis = start.elapsed().as_millis() as u64;
    let previous_best = store::best(&app.store.solves);
    let penalty = app.timer.auto_penalty;
    let scramble = app.timer.scramble.clone();
    match app.store.add_solve(millis, penalty, scramble) {
        Ok(()) => {
            app.timer.last_index = Some(app.store.solves.len() - 1);
            app.timer.message = if penalty == Penalty::Dnf {
                "DNF — inspection ran over 17s. Shake it off.".into()
            } else if previous_best.map_or(app.store.solves.len() > 1, |pb| {
                millis + if penalty == Penalty::Plus2 { 2000 } else { 0 } < pb
            }) {
                "New PB!".into()
            } else if let Some(ao5) = store::average_of_last(&app.store.solves, 5) {
                if app.store.solves.len() % 5 == 0 {
                    format!("ao5: {}", format_time(ao5))
                } else {
                    String::new()
                }
            } else {
                String::new()
            };
        }
        Err(e) => {
            app.timer.message = format!("Solve not saved: {e}");
            app.timer.last_index = None;
        }
    }
    app.timer.phase = TimerPhase::Finished;
    app.timer.start = None;
}

fn handle_timer_key(app: &mut App, key: KeyEvent) {
    match app.timer.phase {
        TimerPhase::Ready => {
            if !is_press(&key) {
                return;
            }
            match key.code {
                KeyCode::Char(' ') => {
                    app.timer.phase = TimerPhase::Holding;
                    app.timer.hold_start = Some(Instant::now());
                    app.timer.hold_from_inspection = false;
                }
                KeyCode::Enter => {
                    if app.timer.inspection_enabled {
                        app.timer.phase = TimerPhase::Inspecting;
                        app.timer.inspect_start = Some(Instant::now());
                    } else {
                        app.timer.message =
                            "Inspection is off — press i to turn it on, or hold SPACE.".into();
                    }
                }
                KeyCode::Char('i') => {
                    app.timer.inspection_enabled = !app.timer.inspection_enabled;
                    app.timer.message = if app.timer.inspection_enabled {
                        "Inspection on: Enter starts the 15s countdown.".into()
                    } else {
                        "Inspection off.".into()
                    };
                }
                KeyCode::Char('n') => app.timer.next_scramble(&mut app.rng),
                KeyCode::Esc | KeyCode::Char('q') => app.screen = Screen::Menu,
                _ => {}
            }
        }
        TimerPhase::Inspecting => {
            if !is_press(&key) {
                return;
            }
            match key.code {
                KeyCode::Char(' ') => {
                    app.timer.phase = TimerPhase::Holding;
                    app.timer.hold_start = Some(Instant::now());
                    app.timer.hold_from_inspection = true;
                }
                KeyCode::Esc => {
                    app.timer.phase = TimerPhase::Ready;
                    app.timer.inspect_start = None;
                }
                _ => {}
            }
        }
        TimerPhase::Holding => {
            let held = app.timer.hold_start.map(|t| t.elapsed()).unwrap_or_default();
            let armed = held >= Duration::from_millis(300);
            if key.code == KeyCode::Char(' ') && key.kind == KeyEventKind::Release {
                if armed {
                    start_run(app);
                } else {
                    app.timer.phase = if app.timer.hold_from_inspection {
                        TimerPhase::Inspecting
                    } else {
                        TimerPhase::Ready
                    };
                    app.timer.hold_start = None;
                    app.timer.message = "Hold a touch longer, then release.".into();
                }
            } else if is_press(&key) && key.code == KeyCode::Enter && armed {
                start_run(app);
            } else if is_press(&key)
                && key.code == KeyCode::Char(' ')
                && armed
                && !app.release_events_seen
            {
                // Terminals without key-release events repeat the press
                // while held; treat that as the start signal.
                start_run(app);
            } else if is_press(&key) && key.code == KeyCode::Esc {
                app.timer.phase = TimerPhase::Ready;
                app.timer.hold_start = None;
                app.timer.inspect_start = None;
            }
        }
        TimerPhase::Running => {
            if !is_press(&key) {
                return;
            }
            if key.code == KeyCode::Esc {
                app.timer.next_scramble(&mut app.rng);
                app.timer.message = "Solve cancelled, not saved.".into();
            } else {
                stop_run(app);
            }
        }
        TimerPhase::Finished => {
            if !is_press(&key) {
                return;
            }
            match key.code {
                KeyCode::Enter | KeyCode::Char('n') | KeyCode::Char(' ') => {
                    app.timer.next_scramble(&mut app.rng);
                }
                KeyCode::Char('2') => {
                    if let Some(i) = app.timer.last_index {
                        if let Some(solve) = app.store.solves.get_mut(i) {
                            solve.penalty = if solve.penalty == Penalty::Plus2 {
                                Penalty::None
                            } else {
                                Penalty::Plus2
                            };
                        }
                        let _ = app.store.save_solves();
                    }
                }
                KeyCode::Char('d') => {
                    if let Some(i) = app.timer.last_index {
                        if let Some(solve) = app.store.solves.get_mut(i) {
                            solve.penalty = if solve.penalty == Penalty::Dnf {
                                Penalty::None
                            } else {
                                Penalty::Dnf
                            };
                        }
                        let _ = app.store.save_solves();
                    }
                }
                KeyCode::Char('u') => {
                    if let Some(i) = app.timer.last_index {
                        if i < app.store.solves.len() {
                            app.store.solves.remove(i);
                            let _ = app.store.save_solves();
                        }
                    }
                    app.timer.next_scramble(&mut app.rng);
                    app.timer.message = "Solve deleted.".into();
                }
                KeyCode::Esc | KeyCode::Char('q') => app.screen = Screen::Menu,
                _ => {}
            }
        }
    }
}

fn handle_trainer_key(app: &mut App, key: KeyEvent) {
    if !is_press(&key) {
        return;
    }
    let Some(trainer) = &app.trainer else {
        app.screen = Screen::TrainerSelect;
        return;
    };
    // Drill stop takes priority over everything except Esc.
    if trainer.drill_start.is_some() && key.code != KeyCode::Esc {
        let start = trainer.drill_start.unwrap();
        let millis = start.elapsed().as_millis() as u64;
        let id = trainer.case.id;
        let message = match app.store.record_drill(id, millis) {
            Ok(true) => "New best drill!".to_string(),
            Ok(false) => String::new(),
            Err(e) => format!("Could not save: {e}"),
        };
        if let Some(trainer) = &mut app.trainer {
            trainer.drill_start = None;
            trainer.drill_last = Some(millis);
            trainer.message = message;
        }
        return;
    }
    match key.code {
        KeyCode::Esc | KeyCode::Char('q') => app.screen = Screen::TrainerSelect,
        KeyCode::Char(' ') | KeyCode::Enter => {
            if let Some(trainer) = &mut app.trainer {
                if !trainer.revealed {
                    trainer.revealed = true;
                }
            }
        }
        KeyCode::Char('t') => {
            if let Some(trainer) = &mut app.trainer {
                trainer.revealed = true;
                trainer.drill_start = Some(Instant::now());
                trainer.message.clear();
            }
        }
        KeyCode::Char('n') => app.next_case(),
        KeyCode::Char(c @ '1'..='4') => {
            let revealed = app.trainer.as_ref().map(|t| t.revealed).unwrap_or(false);
            if revealed {
                let id = app.trainer.as_ref().unwrap().case.id;
                let rating = c as u32 - '0' as u32;
                if let Err(e) = app.store.rate_case(id, rating) {
                    if let Some(trainer) = &mut app.trainer {
                        trainer.message = format!("Could not save: {e}");
                    }
                }
                app.next_case();
            }
        }
        _ => {}
    }
}

// ---------- TUI loop ----------

fn restore_terminal() {
    let _ = execute!(
        io::stdout(),
        PopKeyboardEnhancementFlags,
        cursor::Show,
        terminal::LeaveAlternateScreen
    );
    let _ = terminal::disable_raw_mode();
}

fn run_tui() -> io::Result<()> {
    let mut app = App::new();
    terminal::enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, terminal::EnterAlternateScreen, cursor::Hide)?;
    // Ask for key-release events where supported (kitty protocol);
    // harmless elsewhere, and the timer has a fallback.
    let _ = execute!(
        stdout,
        PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::REPORT_EVENT_TYPES)
    );
    std::panic::set_hook(Box::new(|info| {
        restore_terminal();
        eprintln!("{info}");
    }));

    let mut last_frame = String::new();
    while !app.should_quit {
        let (width, height) = terminal::size().unwrap_or((80, 24));
        let lines = draw(&app, width as usize, height as usize);
        let frame = lines.join("\r\n");
        if frame != last_frame {
            let mut out = String::from("\x1b[H");
            for (i, line) in lines.iter().enumerate() {
                if i > 0 {
                    out.push_str("\r\n");
                }
                out.push_str("\x1b[2K");
                out.push_str(line);
            }
            out.push_str("\x1b[J");
            stdout.write_all(out.as_bytes())?;
            stdout.flush()?;
            last_frame = frame;
        }
        if event::poll(Duration::from_millis(16))? {
            if let Event::Key(key) = event::read()? {
                handle_key(&mut app, key);
            }
        }
    }
    restore_terminal();
    Ok(())
}

// ---------- CLI ----------

fn print_help() {
    println!(
        "CFOP Trainer v{VERSION} — fast, open-source, multi-purpose speedcubing trainer\n\
         \n\
         USAGE:\n\
         \x20 cfop-trainer              Open the interactive trainer (timer, algorithms, stats)\n\
         \x20 cfop-trainer scramble [n] Print n scrambles (default 1)\n\
         \x20 cfop-trainer algs [oll|pll|f2l|all]\n\
         \x20                           List algorithms\n\
         \x20 cfop-trainer stats        Show PB, averages and recent solves\n\
         \x20 cfop-trainer export [file.csv]\n\
         \x20                           Export solves to CSV\n\
         \x20 cfop-trainer add <seconds> [scramble]\n\
         \x20                           Add a solve manually, e.g. add 12.34\n\
         \x20 cfop-trainer --help       This help\n\
         \x20 cfop-trainer --version    Version\n\
         \n\
         DATA: solves are saved automatically in {}\n\
         Set CFOP_TRAINER_DATA to use a different folder.\n\
         \n\
         CONTROLS (interactive): hold SPACE and release to start the timer,\n\
         SPACE to stop, 2 = +2, d = DNF, i = inspection, Esc = back.",
        store::data_dir().display()
    );
}

fn run_cli(args: &[String]) -> i32 {
    match args.first().map(|s| s.as_str()) {
        None => {
            if io::stdout().is_terminal() {
                match run_tui() {
                    Ok(()) => 0,
                    Err(e) => {
                        restore_terminal();
                        eprintln!("Terminal error: {e}");
                        eprintln!("Fix: run it in a real terminal (Windows Terminal, Terminal.app, or your Linux terminal), not an output pane.");
                        1
                    }
                }
            } else {
                print_help();
                0
            }
        }
        Some("scramble") => {
            let count: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
            let mut rng = Rng::new();
            for _ in 0..count.min(1000) {
                println!("{}", cube::scramble(&mut rng));
            }
            0
        }
        Some("algs") => {
            let group = match args.get(1).map(|s| s.to_lowercase()).as_deref() {
                Some("oll") => "2-Look OLL",
                Some("pll") => "PLL",
                Some("f2l") => "F2L Triggers",
                _ => "All",
            };
            let mut current_group = "";
            for case in algs::cases_in_group(group) {
                if case.group != current_group {
                    current_group = case.group;
                    println!("\n== {current_group} ==");
                }
                println!("{:<28} {}", case.name, case.alg);
            }
            0
        }
        Some("stats") => {
            let store = Store::load();
            for line in summary_lines(&store) {
                println!("{line}");
            }
            println!("\nRecent solves:");
            for solve in store.solves.iter().rev().take(10) {
                println!(
                    "  {:>10}  {}  {}",
                    solve.display(),
                    format_timestamp(solve.timestamp),
                    solve.scramble
                );
            }
            println!("\nData folder: {}", store.dir.display());
            0
        }
        Some("export") => {
            let store = Store::load();
            let path = args.get(1).cloned().unwrap_or_else(|| "cfop-solves.csv".into());
            match std::fs::write(&path, store.export_csv()) {
                Ok(()) => {
                    println!("Exported {} solves to {path}", store.solves.len());
                    0
                }
                Err(e) => {
                    eprintln!("Export failed: {e}");
                    eprintln!("Fix: check the folder exists and you can write to it, or pass a different path.");
                    1
                }
            }
        }
        Some("add") => {
            let Some(seconds) = args.get(1).and_then(|s| s.parse::<f64>().ok()) else {
                eprintln!("Usage: cfop-trainer add <seconds> [scramble]   e.g. add 12.34");
                return 2;
            };
            if !(0.0..=3600.0).contains(&seconds) {
                eprintln!("That time looks wrong: {seconds}s. Use seconds, e.g. 12.34 or 65.2 for 1:05.20.");
                return 2;
            }
            let scramble = if args.len() > 2 {
                args[2..].join(" ")
            } else {
                "(manual entry)".to_string()
            };
            let mut store = Store::load();
            match store.add_solve((seconds * 1000.0).round() as u64, Penalty::None, scramble) {
                Ok(()) => {
                    println!("Added {}. PB is now {}.", format_time((seconds * 1000.0) as u64), opt_time(store::best(&store.solves)));
                    0
                }
                Err(e) => {
                    eprintln!("Could not save: {e}");
                    eprintln!("Fix: check permissions on {}", store.dir.display());
                    1
                }
            }
        }
        Some("--help") | Some("-h") | Some("help") => {
            print_help();
            0
        }
        Some("--version") | Some("-V") | Some("version") => {
            println!("cfop-trainer {VERSION}");
            0
        }
        Some(other) => {
            eprintln!("Unknown command: {other}\n");
            print_help();
            2
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(run_cli(&args));
}
