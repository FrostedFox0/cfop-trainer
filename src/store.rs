//! Persistence and statistics. Data lives in plain TSV files so it is easy
//! to back up, inspect, or rescue by hand if anything ever goes wrong.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Penalty {
    None,
    Plus2,
    Dnf,
}

impl Penalty {
    pub fn as_str(self) -> &'static str {
        match self {
            Penalty::None => "",
            Penalty::Plus2 => "+2",
            Penalty::Dnf => "DNF",
        }
    }

    fn from_str(s: &str) -> Penalty {
        match s {
            "+2" => Penalty::Plus2,
            "DNF" => Penalty::Dnf,
            _ => Penalty::None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Solve {
    pub timestamp: u64,
    pub millis: u64,
    pub penalty: Penalty,
    pub scramble: String,
}

impl Solve {
    /// Effective time after penalties; `None` for a DNF.
    pub fn effective_millis(&self) -> Option<u64> {
        match self.penalty {
            Penalty::None => Some(self.millis),
            Penalty::Plus2 => Some(self.millis + 2000),
            Penalty::Dnf => None,
        }
    }

    pub fn display(&self) -> String {
        match self.penalty {
            Penalty::Dnf => format!("DNF({})", format_time(self.millis)),
            Penalty::Plus2 => format!("{}+", format_time(self.millis + 2000)),
            Penalty::None => format_time(self.millis),
        }
    }
}

/// Spaced-repetition state for one algorithm case.
#[derive(Clone, Copy, Debug)]
pub struct CaseStat {
    /// Higher = shown more often.
    pub weight: u32,
    pub reps: u32,
    pub best_drill_millis: Option<u64>,
}

impl Default for CaseStat {
    fn default() -> Self {
        CaseStat { weight: 4, reps: 0, best_drill_millis: None }
    }
}

pub struct Store {
    pub dir: PathBuf,
    pub solves: Vec<Solve>,
    pub cases: HashMap<String, CaseStat>,
}

pub fn data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("CFOP_TRAINER_DATA") {
        if !dir.is_empty() {
            return PathBuf::from(dir);
        }
    }
    #[cfg(windows)]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            return PathBuf::from(appdata).join("cfop-trainer");
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home)
                .join("Library/Application Support/cfop-trainer");
        }
    }
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("cfop-trainer");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join(".local/share/cfop-trainer");
    }
    PathBuf::from(".cfop-trainer")
}

impl Store {
    pub fn load() -> Store {
        let dir = data_dir();
        let mut store = Store { dir, solves: Vec::new(), cases: HashMap::new() };

        if let Ok(text) = fs::read_to_string(store.dir.join("solves.tsv")) {
            for line in text.lines() {
                let mut parts = line.splitn(4, '\t');
                let (Some(ts), Some(ms), Some(pen), Some(scramble)) =
                    (parts.next(), parts.next(), parts.next(), parts.next())
                else {
                    continue; // skip corrupt lines rather than dying
                };
                if let (Ok(timestamp), Ok(millis)) = (ts.parse(), ms.parse()) {
                    store.solves.push(Solve {
                        timestamp,
                        millis,
                        penalty: Penalty::from_str(pen),
                        scramble: scramble.to_string(),
                    });
                }
            }
        }

        if let Ok(text) = fs::read_to_string(store.dir.join("trainer.tsv")) {
            for line in text.lines() {
                let mut parts = line.split('\t');
                let (Some(id), Some(weight), Some(reps), best) =
                    (parts.next(), parts.next(), parts.next(), parts.next())
                else {
                    continue;
                };
                if let (Ok(weight), Ok(reps)) = (weight.parse(), reps.parse()) {
                    store.cases.insert(
                        id.to_string(),
                        CaseStat {
                            weight,
                            reps,
                            best_drill_millis: best.and_then(|b| b.parse().ok()),
                        },
                    );
                }
            }
        }
        store
    }

    fn write_file(&self, name: &str, contents: &str) -> io::Result<()> {
        fs::create_dir_all(&self.dir)?;
        // Write-then-rename so a crash mid-save cannot corrupt your history.
        let tmp = self.dir.join(format!("{name}.tmp"));
        fs::write(&tmp, contents)?;
        fs::rename(&tmp, self.dir.join(name))
    }

    pub fn save_solves(&self) -> io::Result<()> {
        let mut out = String::new();
        for s in &self.solves {
            out.push_str(&format!(
                "{}\t{}\t{}\t{}\n",
                s.timestamp,
                s.millis,
                s.penalty.as_str(),
                s.scramble
            ));
        }
        self.write_file("solves.tsv", &out)
    }

    pub fn save_cases(&self) -> io::Result<()> {
        let mut ids: Vec<&String> = self.cases.keys().collect();
        ids.sort();
        let mut out = String::new();
        for id in ids {
            let c = &self.cases[id];
            out.push_str(&format!(
                "{}\t{}\t{}\t{}\n",
                id,
                c.weight,
                c.reps,
                c.best_drill_millis.map(|b| b.to_string()).unwrap_or_default()
            ));
        }
        self.write_file("trainer.tsv", &out)
    }

    pub fn add_solve(&mut self, millis: u64, penalty: Penalty, scramble: String) -> io::Result<()> {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        self.solves.push(Solve { timestamp, millis, penalty, scramble });
        self.save_solves()
    }

    pub fn case_stat(&self, id: &str) -> CaseStat {
        self.cases.get(id).copied().unwrap_or_default()
    }

    /// Rate a case 1 (again) .. 4 (easy); adjusts how often it comes back.
    pub fn rate_case(&mut self, id: &str, rating: u32) -> io::Result<()> {
        let stat = self.cases.entry(id.to_string()).or_default();
        stat.reps += 1;
        stat.weight = match rating {
            1 => (stat.weight * 2).min(64),
            2 => (stat.weight + 2).min(64),
            3 => stat.weight.saturating_sub(1).max(1),
            _ => (stat.weight / 2).max(1),
        };
        self.save_cases()
    }

    pub fn record_drill(&mut self, id: &str, millis: u64) -> io::Result<bool> {
        let stat = self.cases.entry(id.to_string()).or_default();
        let is_best = stat.best_drill_millis.map_or(true, |b| millis < b);
        if is_best {
            stat.best_drill_millis = Some(millis);
        }
        self.save_cases()?;
        Ok(is_best)
    }

    pub fn export_csv(&self) -> String {
        let mut out = String::from("timestamp_utc,time_seconds,penalty,scramble\n");
        for s in &self.solves {
            out.push_str(&format!(
                "{},{:.2},{},{}\n",
                format_timestamp(s.timestamp),
                s.millis as f64 / 1000.0,
                s.penalty.as_str(),
                s.scramble
            ));
        }
        out
    }
}

/// `12.34`, or `1:02.34` once you are over a minute.
pub fn format_time(millis: u64) -> String {
    let total_centis = millis / 10;
    let centis = total_centis % 100;
    let seconds = total_centis / 100;
    if seconds >= 60 {
        format!("{}:{:02}.{:02}", seconds / 60, seconds % 60, centis)
    } else {
        format!("{}.{:02}", seconds, centis)
    }
}

/// UTC `YYYY-MM-DD HH:MM` from a Unix timestamp (civil-date algorithm,
/// no date crate needed).
pub fn format_timestamp(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let (hour, minute) = (rem / 3600, (rem % 3600) / 60);
    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02} {hour:02}:{minute:02}")
}

pub fn best(solves: &[Solve]) -> Option<u64> {
    solves.iter().filter_map(|s| s.effective_millis()).min()
}

pub fn mean(solves: &[Solve]) -> Option<u64> {
    let times: Vec<u64> = solves.iter().filter_map(|s| s.effective_millis()).collect();
    if times.is_empty() {
        None
    } else {
        Some(times.iter().sum::<u64>() / times.len() as u64)
    }
}

/// WCA average of the last `n` solves: drop best and worst, average the
/// rest. One DNF counts as the worst and gets dropped; two DNFs make the
/// whole average a DNF (`None` here also means "not enough solves yet",
/// callers distinguish by count).
pub fn average_of_last(solves: &[Solve], n: usize) -> Option<u64> {
    if solves.len() < n || n < 3 {
        return None;
    }
    average_of(&solves[solves.len() - n..])
}

fn average_of(window: &[Solve]) -> Option<u64> {
    let mut times: Vec<Option<u64>> =
        window.iter().map(|s| s.effective_millis()).collect();
    let dnfs = times.iter().filter(|t| t.is_none()).count();
    if dnfs >= 2 {
        return None;
    }
    // DNF sorts as worst.
    times.sort_by_key(|t| t.unwrap_or(u64::MAX));
    let trimmed = &times[1..times.len() - 1];
    let sum: u64 = trimmed.iter().map(|t| t.unwrap_or(0)).sum();
    Some(sum / trimmed.len() as u64)
}

pub fn best_average(solves: &[Solve], n: usize) -> Option<u64> {
    if solves.len() < n {
        return None;
    }
    (0..=solves.len() - n)
        .filter_map(|i| average_of(&solves[i..i + n]))
        .min()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solve(millis: u64, penalty: Penalty) -> Solve {
        Solve { timestamp: 0, millis, penalty, scramble: String::new() }
    }

    #[test]
    fn formats_times() {
        assert_eq!(format_time(12_340), "12.34");
        assert_eq!(format_time(62_340), "1:02.34");
        assert_eq!(format_time(9_990), "9.99");
        assert_eq!(format_time(40_000), "40.00");
    }

    #[test]
    fn ao5_trims_best_and_worst() {
        let solves: Vec<Solve> = [10_000, 12_000, 14_000, 16_000, 30_000]
            .iter()
            .map(|&m| solve(m, Penalty::None))
            .collect();
        assert_eq!(average_of_last(&solves, 5), Some(14_000));
    }

    #[test]
    fn ao5_with_one_dnf_drops_it() {
        let mut solves: Vec<Solve> = [10_000, 12_000, 14_000, 16_000]
            .iter()
            .map(|&m| solve(m, Penalty::None))
            .collect();
        solves.push(solve(9_000, Penalty::Dnf));
        assert_eq!(average_of_last(&solves, 5), Some(14_000));
        solves[0].penalty = Penalty::Dnf;
        assert_eq!(average_of_last(&solves, 5), None);
    }

    #[test]
    fn plus2_counts_towards_average() {
        let solves: Vec<Solve> = [10_000, 12_000, 14_000, 16_000, 18_000]
            .iter()
            .map(|&m| solve(m, Penalty::None))
            .collect();
        let mut with_plus2 = solves.clone();
        with_plus2[2].penalty = Penalty::Plus2; // 14 -> 16, trimmed mean rises
        assert_eq!(average_of_last(&with_plus2, 5), Some(14_666));
    }

    #[test]
    fn timestamp_formatting() {
        assert_eq!(format_timestamp(0), "1970-01-01 00:00");
        assert_eq!(format_timestamp(1_700_000_000), "2023-11-14 22:13");
    }
}
