//! What earlier benchmarks measured, and how the newest stands against them.
//!
//! The reports themselves are what is kept: every one goes into one folder
//! that outlives the unpacking of a new version ([`folder`]), and any report
//! laid in there by hand counts too. Those that the owner sent are built in.
//!
//! Two runs of one and the same build differ by some hundredths, and now and
//! then by far more. So a change is only called one if it is greater than
//! that: greater than what runs of one build have differed by on this very
//! card ([`Ledger::wobble`]).

use crate::benchmark::{PARTS, SIZE};
use std::path::{Path, PathBuf};

/// Reports from before there was a folder for them.
const BUILT_IN: [(&str, &str); 4] = [
    (
        "2026-12-23-1446-0.16.1",
        include_str!("../../../docs/benchmarks/2026-12-23-1446-0.16.1.txt"),
    ),
    (
        "2026-12-23-1904-0.21.1",
        include_str!("../../../docs/benchmarks/2026-12-23-1904-0.21.1.txt"),
    ),
    (
        "2026-12-23-1943-0.21.1",
        include_str!("../../../docs/benchmarks/2026-12-23-1943-0.21.1.txt"),
    ),
    (
        "2026-12-26-1509-0.41.0",
        include_str!("../../../docs/benchmarks/2026-12-26-1509-0.41.0.txt"),
    ),
];

/// By how much two runs of one build are taken to differ while it is not
/// known: what the two of 0.21.1 did under Direct3D 12.
const USUAL: f32 = 0.13;
/// And at the least: nobody sees less.
const LEAST: f32 = 0.05;

/// One part of the journey, under one graphics system.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Part {
    /// Milliseconds a frame, and those of the slowest hundredth.
    pub frame: f32,
    pub slow: f32,
    /// Of a hundred frames, those whose ground was late.
    pub late: f32,
}

impl Part {
    pub fn pictures(&self) -> f32 {
        1000.0 / self.frame.max(1.0e-3)
    }
}

/// One graphics system's part of a report.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// When, as the file's name begins; it sorts by that.
    pub when: String,
    pub version: String,
    pub build: String,
    pub system: String,
    pub card: String,
    pub driver: String,
    pub size: String,
    /// In the order of [`PARTS`]; none where that part was not measured.
    pub parts: Vec<Option<Part>>,
    pub memory: String,
}

impl Entry {
    /// "26 Dec 15:09", from the name of its file.
    pub fn day(&self) -> String {
        let n: Vec<&str> = self.when.split('-').collect();
        let months = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        match n[..] {
            [_, month, day, clock, ..] if clock.len() >= 4 && clock.is_ascii() => {
                let month = month.parse::<usize>().unwrap_or(1).clamp(1, 12);
                format!(
                    "{day} {} {}:{}",
                    months[month - 1],
                    &clock[..2],
                    &clock[2..4]
                )
            }
            _ => self.when.clone(),
        }
    }

    /// Whether the two can be held against each other at all.
    fn alike(&self, other: &Self) -> bool {
        self.system == other.system && self.card == other.card && self.size == other.size
    }

    fn same_build(&self, other: &Self) -> bool {
        // ("by hand": it may have been changed in between.)
        self.version == other.version && self.build == other.build && self.build != "by"
    }
}

/// The report alone, without what a result file says before it.
fn alone(text: &str) -> &str {
    match text.find("\nTerraCognita ") {
        Some(at) if !text.starts_with("TerraCognita ") => &text[at + 1..],
        _ => text,
    }
}

/// Reads a report, as `benchmark::run_all` writes it or ever wrote it.
pub fn read(when: &str, report: &str) -> Vec<Entry> {
    let mut lines = alone(report).lines();
    let version = lines
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .unwrap_or("?")
        .to_string();
    let mut build = String::new();
    let mut out: Vec<Entry> = Vec::new();
    let mut part: Option<usize> = None;
    // The number that follows a word.
    let after = |line: &str, word: &str| -> Option<f32> {
        let rest = &line[line.find(word)? + word.len()..];
        rest.split_whitespace().next()?.parse().ok()
    };
    // The lines under a system's name: its card, its driver, its size.
    let mut head = 9;
    for line in lines {
        if let Some(b) = line.strip_prefix("Build ") {
            build = b.split([',', ' ']).next().unwrap_or("").to_string();
            continue;
        }
        if !line.starts_with(' ') && !line.trim().is_empty() {
            out.push(Entry {
                when: when.into(),
                version: version.clone(),
                build: build.clone(),
                system: line.trim().into(),
                card: String::new(),
                driver: String::new(),
                size: String::new(),
                parts: vec![None; PARTS.len()],
                memory: String::new(),
            });
            (part, head) = (None, 0);
            continue;
        }
        let Some(own) = out.last_mut() else { continue };
        match head {
            0 => own.card = line.trim().into(),
            1 => own.driver = line.trim().into(),
            2 => {
                let (size, memory) = line.trim().split_once(", memory: ").unwrap_or((line, ""));
                own.size = size.trim().into();
                own.memory = memory.into();
            }
            _ => {}
        }
        head += 1;
        if let Some(k) = PARTS.iter().position(|p| p.0 == line.trim()) {
            part = Some(k);
        } else if !line.starts_with("    ") {
            part = if head > 3 { None } else { part };
        } else if let Some(k) = part {
            if line.contains("Whole frame") {
                own.parts[k] = after(line, "average").map(|frame| Part {
                    frame,
                    slow: after(line, "slowest 1%").unwrap_or(frame),
                    late: 0.0,
                });
            } else if let (Some(late), Some(all), Some(p)) = (
                after(line, "late in"),
                after(line, " of "),
                &mut own.parts[k],
            ) {
                p.late = 100.0 * late / all.max(1.0);
            }
        }
    }
    out.retain(|e| e.parts.iter().any(|p| p.is_some()));
    out
}

/// What became of a number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Better,
    Worse,
    /// No more than two runs of one build differ by.
    Same,
}

impl Verdict {
    fn of(was: f32, now: f32, wobble: f32) -> Self {
        // (Ratios, so that twice and half are as far off as each other.)
        let change = (now / was.max(1.0e-3)).max(1.0e-3).ln();
        match () {
            () if change < -(1.0 + wobble).ln() => Self::Better,
            () if change > (1.0 + wobble).ln() => Self::Worse,
            () => Self::Same,
        }
    }

    pub fn says(self) -> &'static str {
        match self {
            Self::Better => "faster",
            Self::Worse => "SLOWER",
            Self::Same => "the same",
        }
    }
}

/// One part, against the last run and the best ever.
pub struct Line {
    pub part: &'static str,
    pub was: Part,
    pub now: Part,
    pub best: (f32, String),
    pub wobble: f32,
    pub verdict: Verdict,
}

/// Every run there is, the oldest first.
#[derive(Default)]
pub struct Ledger(pub Vec<Entry>);

impl Ledger {
    /// The built-in ones, and all in the folder.
    pub fn open(folder: &Path) -> Self {
        let mut texts: Vec<(String, String)> = BUILT_IN
            .iter()
            .map(|(n, t)| ((*n).into(), (*t).into()))
            .collect();
        let files = std::fs::read_dir(folder).into_iter().flatten().flatten();
        // (Those that this program kept itself come first: of two that say the
        // same, the one with its own date stays.)
        let mut files: Vec<_> = files
            .filter(|f| f.path().extension().is_some_and(|e| e == "txt"))
            .collect();
        files.sort_by_key(std::fs::DirEntry::file_name);
        for file in files {
            let Ok(text) = std::fs::read_to_string(file.path()) else {
                continue;
            };
            let text = text.replace("\r\n", "\n");
            if texts
                .iter()
                .any(|t| alone(&t.1).trim() == alone(&text).trim())
            {
                continue;
            }
            let name = file.path().file_stem().map(|n| n.to_string_lossy().into());
            let name: String = name.unwrap_or_default();
            // One laid there by hand is as old as its file.
            let name = if name.starts_with("20") {
                name
            } else {
                file.metadata()
                    .and_then(|m| m.modified())
                    .map(stamp)
                    .unwrap_or_default()
            };
            texts.push((name, text));
        }
        texts.sort();
        Self(texts.iter().flat_map(|(n, t)| read(n, t)).collect())
    }

    /// By how much this part differs from run to run of one build on that
    /// card, as a share: the most seen so far, if any was seen.
    pub fn wobble(&self, like: &Entry, part: usize) -> f32 {
        let runs: Vec<&Entry> = self.0.iter().filter(|e| e.alike(like)).collect();
        let mut most: Option<f32> = None;
        for (k, a) in runs.iter().enumerate() {
            for b in &runs[..k] {
                if let (true, Some(a), Some(b)) = (a.same_build(b), a.parts[part], b.parts[part]) {
                    let off = (a.frame / b.frame).ln().abs().exp() - 1.0;
                    most = Some(most.unwrap_or(0.0).max(off));
                }
            }
        }
        // (A tenth more: the next two may well differ by a little more.)
        most.map_or(USUAL, |m| 1.1 * m).max(LEAST)
    }

    /// The run before this one that it can be held against.
    pub fn before(&self, now: &Entry) -> Option<&Entry> {
        let earlier = |e: &&Entry| e.alike(now) && e.when < now.when;
        self.0.iter().rev().find(earlier)
    }

    pub fn against(&self, now: &Entry) -> Option<(&Entry, Vec<Line>)> {
        let was = self.before(now)?;
        let mut lines = Vec::new();
        for (k, (part, _)) in PARTS.iter().enumerate() {
            let (Some(a), Some(b)) = (was.parts[k], now.parts[k]) else {
                continue;
            };
            let runs = self.0.iter().filter(|e| e.alike(now) && e.when < now.when);
            let best = runs
                .filter_map(|e| Some((e.parts[k]?.pictures(), e.version.clone())))
                .max_by(|a, b| a.0.total_cmp(&b.0))
                .unwrap_or_default();
            let wobble = self.wobble(now, k);
            lines.push(Line {
                part,
                was: a,
                now: b,
                best,
                wobble,
                verdict: Verdict::of(a.frame, b.frame, wobble),
            });
        }
        Some((was, lines))
    }

    /// How the newest report stands against the last, in words.
    pub fn told(&self, newest: &str) -> String {
        let mut text = String::new();
        for now in self.0.iter().filter(|e| e.when == newest) {
            let Some((was, lines)) = self.against(now) else {
                text += &format!("{}: nothing earlier to hold it against.\n\n", now.system);
                continue;
            };
            text += &format!("{} against {} of {}\n", now.system, was.version, was.day());
            text += "  frames per second                         was    now   change             the best so far\n";
            for l in &lines {
                text += &format!(
                    "  {:<38} {:>6.0} {:>6.0}   {:>+4.0}%  {:<9}  {:>4.0} ({})\n",
                    l.part,
                    l.was.pictures(),
                    l.now.pictures(),
                    100.0 * (l.now.pictures() / l.was.pictures() - 1.0),
                    l.verdict.says(),
                    l.best.0,
                    l.best.1,
                );
            }
            for l in &lines {
                // (Late ground is a matter of the processor: it has its own line.)
                if (l.now.late - l.was.late).abs() > 5.0 {
                    text += &format!(
                        "  {:<38} ground late in {:.0}% of frames, was {:.0}%\n",
                        l.part, l.now.late, l.was.late
                    );
                }
            }
            if was.driver != now.driver {
                text += &format!("  Another driver: {}, was {}\n", now.driver, was.driver);
            }
            let least = lines.iter().map(|l| l.wobble).fold(f32::MAX, f32::min);
            let most = lines.iter().map(|l| l.wobble).fold(0.0, f32::max);
            text += &format!(
                "  \"The same\": within {:.0} to {:.0}%, as runs of one build differ here.\n\n",
                100.0 * least,
                100.0 * most
            );
        }
        text
    }
}

/// Where reports are kept: with the user's own data, so that a new version
/// unpacked into a new folder finds them; else beside the program.
pub fn folder(beside: &Path) -> PathBuf {
    match std::env::var_os("LOCALAPPDATA") {
        Some(own) if cfg!(windows) => Path::new(&own).join("TerraCognita").join("benchmarks"),
        _ => beside.join("benchmarks"),
    }
}

/// Keeps a report, and tells its name.
pub fn keep(folder: &Path, report: &str) -> std::io::Result<String> {
    std::fs::create_dir_all(folder)?;
    let version = report.split_whitespace().nth(1).unwrap_or("unknown");
    let name = format!("{}-{version}", stamp(std::time::SystemTime::now()));
    std::fs::write(folder.join(format!("{name}.txt")), report)?;
    Ok(name)
}

/// A moment as names begin with it: year, month, day, and clock by
/// Greenwich, with seconds.
pub fn stamp(at: std::time::SystemTime) -> String {
    let s = at
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let (days, s) = ((s / 86_400) as i64, s % 86_400);
    // (Years begin in March here, so that the leap day comes last.)
    let d = days + 719_468;
    let era = d.div_euclid(146_097);
    let of_era = d.rem_euclid(146_097);
    let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let day = of_era - (365 * year + year / 4 - year / 100);
    let m = (5 * day + 2) / 153;
    let (month, day) = ((m + 2) % 12 + 1, day - (153 * m + 2) / 5 + 1);
    let year = year + era * 400 + i64::from(month <= 2);
    format!(
        "{year}-{month:02}-{day:02}-{:02}{:02}{:02}",
        s / 3600,
        s / 60 % 60,
        s % 60
    )
}

/// The size that a run must have had to count, as reports write it.
pub fn whole_size() -> String {
    format!("{} x {}", SIZE.0, SIZE.1)
}

/// The window that shows every run there is.
#[derive(Default)]
pub struct Shelf {
    ledger: Ledger,
    folder: PathBuf,
    system: usize,
    pub open: bool,
}

const GOOD: egui::Color32 = egui::Color32::from_rgb(110, 200, 120);
const BAD: egui::Color32 = egui::Color32::from_rgb(235, 95, 85);

impl Shelf {
    pub fn new(beside: &Path) -> Self {
        let folder = folder(beside);
        Self {
            ledger: Ledger::open(&folder),
            folder,
            system: 0,
            // For looking at the window without a hand on the mouse.
            open: std::env::var("TC_SHELF").is_ok(),
        }
    }

    /// After a run, or when a report was laid into the folder.
    pub fn read_again(&mut self) {
        self.ledger = Ledger::open(&self.folder);
    }

    pub fn show(&mut self, ctx: &egui::Context) {
        let mut open = self.open;
        egui::Window::new("Benchmark memory")
            .open(&mut open)
            .default_pos([360.0, 60.0])
            .show(ctx, |ui| {
                let mut systems: Vec<(String, String)> = Vec::new();
                // (The newest first.)
                for e in self.ledger.0.iter().rev() {
                    let own = (e.system.clone(), e.card.clone());
                    if !systems.contains(&own) {
                        systems.push(own);
                    }
                }
                systems.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
                ui.horizontal_wrapped(|ui| {
                    for (k, (system, card)) in systems.iter().enumerate() {
                        ui.selectable_value(&mut self.system, k, format!("{system}, {card}"));
                    }
                    if ui.button("Read the folder again").clicked() {
                        self.ledger = Ledger::open(&self.folder);
                    }
                });
                let Some((system, card)) = systems.get(self.system) else {
                    ui.label("No run yet.");
                    return;
                };
                ui.label("Frames per second. Red: slower than the run before it; green: faster; by more than runs of one build differ.");
                let runs = self.ledger.0.iter().rev();
                let runs = runs.filter(|e| e.system == *system && e.card == *card);
                egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                    egui::Grid::new("runs").striped(true).spacing([14.0, 4.0]).show(ui, |ui| {
                        ui.strong("Run");
                        for name in ["Landing", "Car", "Jet", "Stormy sea", "Eruption"] {
                            ui.strong(name);
                        }
                        ui.end_row();
                        for e in runs {
                            let size = if e.size == whole_size() { "" } else { " (another size)" };
                            ui.label(format!("{}  {}{size}", e.version, e.day()));
                            let against = self.ledger.against(e).map(|a| a.1).unwrap_or_default();
                            for (k, (name, _)) in PARTS.iter().enumerate() {
                                let Some(p) = e.parts[k] else {
                                    ui.weak("-");
                                    continue;
                                };
                                let line = against.iter().find(|l| l.part == *name);
                                let mut text = egui::RichText::new(format!("{:.0}", p.pictures()));
                                match line.map(|l| l.verdict) {
                                    Some(Verdict::Better) => text = text.color(GOOD),
                                    Some(Verdict::Worse) => text = text.color(BAD).strong(),
                                    _ => {}
                                }
                                ui.label(text).on_hover_text(format!(
                                    "{:.2} ms a frame, the slowest hundredth {:.2} ms; ground late in {:.0}% of frames",
                                    p.frame, p.slow, p.late
                                ));
                            }
                            ui.end_row();
                        }
                    });
                });
                ui.weak(format!("Kept in {}", self.folder.display()));
            });
        self.open = open;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_old_reports_are_read() {
        let all = Ledger::open(Path::new("/nowhere"));
        assert_eq!(all.0.len(), 8, "four reports of two systems");
        let last = all.0.iter().rfind(|e| e.system == "Direct3D 12").unwrap();
        assert_eq!(
            (last.version.as_str(), last.size.clone()),
            ("0.41.0", whole_size())
        );
        let landing = last.parts[0].unwrap();
        assert_eq!((landing.frame, landing.slow), (7.713, 13.291));
        assert!((landing.late - 72.9).abs() < 0.1);
        assert_eq!(last.day(), "26 Dec 15:09");
        // The eruption was not part of the journey yet.
        assert!(all.0[0].parts[4].is_none() && last.parts[4].is_some());
    }

    #[test]
    fn chance_is_no_change() {
        let mut all = Ledger::open(Path::new("/nowhere"));
        // The two runs of one version, one after the other.
        let twins: Vec<Entry> = all
            .0
            .iter()
            .filter(|e| e.version == "0.21.1")
            .cloned()
            .collect();
        assert_eq!(twins.len(), 4);
        for now in &twins {
            let Some((was, lines)) = all.against(now) else {
                continue;
            };
            if was.version == now.version {
                assert!(lines.iter().all(|l| l.verdict == Verdict::Same));
            }
        }
        // One that is truly slower, and one as fast as before.
        let mut now = all
            .0
            .iter()
            .rfind(|e| e.system == "Direct3D 12")
            .unwrap()
            .clone();
        now.when = "2027-01-01-120000".into();
        now.build = "abc1234".into();
        now.parts[1].as_mut().unwrap().frame *= 1.5;
        now.parts[2].as_mut().unwrap().frame *= 0.6;
        all.0.push(now.clone());
        let found: Vec<Verdict> = all
            .against(&now)
            .unwrap()
            .1
            .iter()
            .map(|l| l.verdict)
            .collect();
        use Verdict::*;
        assert_eq!(found, [Same, Worse, Better, Same, Same]);
        let told = all.told(&now.when);
        println!("{told}");
        assert!(told.contains("SLOWER"));
    }

    #[test]
    fn a_report_is_kept_and_found() {
        let folder = std::env::temp_dir().join(format!("tc-ledger-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        let report = BUILT_IN[3]
            .1
            .replace("0.41.0", "0.99.0")
            .replace("7.713", "20.0");
        let name = keep(&folder, &report).unwrap();
        // The same again under another name counts once.
        let sent = format!("How it stands\n\nDirect3D 12 against 0.1\n\n{report}");
        std::fs::write(folder.join("sent.txt"), &sent).unwrap();
        let all = Ledger::open(&folder);
        assert_eq!(all.0.len(), 10);
        assert!(all.told(&name).contains("SLOWER"), "{}", all.told(&name));
        std::fs::remove_dir_all(&folder).unwrap();
        let day = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_709_210_096);
        assert_eq!(stamp(day), "2024-02-29-123456");
    }
}
