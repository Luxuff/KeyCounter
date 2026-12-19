use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Read, Write},
    path::Path,
};

pub type Counts = BTreeMap<String, u64>;

fn write_json(path: &Path, value: &impl Serialize) -> io::Result<()> {
    let temp = path.with_extension("tmp");
    let mut file = fs::File::create(&temp)?;
    file.write_all(&serde_json::to_vec(value)?)?;
    file.sync_all()?;
    drop(file);
    fs::rename(temp, path)
}

pub const MINUTES: usize = 24 * 60;
pub type Month = BTreeMap<String, Vec<u32>>;

pub fn date_label(date: &str) -> Option<String> {
    crate::lang::date_label(date)
}

pub fn read_month(path: &Path) -> io::Result<Month> {
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(1_048_577)
        .read_to_end(&mut bytes)?;
    if bytes.len() > 1_048_576 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "月度记录过大"));
    }
    let month: Month = serde_json::from_slice(&bytes)?;
    let prefix = month.keys().next().and_then(|date| date.get(..7));
    if prefix.is_none()
        || month.len() > 31
        || month.iter().any(|(date, day)| {
            day.len() != MINUTES || date_label(date).is_none() || date.get(..7) != prefix
        })
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "月度记录格式错误",
        ));
    }
    Ok(month)
}

fn local_month(dir: &Path, date: &str) -> io::Result<Month> {
    let prefix = &date[..7];
    match read_month(&dir.join(format!("{prefix}.json"))) {
        Ok(month) if month.keys().all(|d| d.starts_with(prefix)) => Ok(month),
        Ok(_) => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "记录月份与文件名不一致",
        )),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Month::new()),
        Err(e) => Err(e),
    }
}

// Only unsaved increments are kept here. A failed write may span midnight.
#[derive(Default)]
pub struct Activity(Month);

impl Activity {
    pub fn press(&mut self, date: &str, minute: usize) {
        if !self.0.contains_key(date) {
            self.0.insert(date.to_owned(), vec![0; MINUTES]);
        }
        let n = &mut self.0.get_mut(date).unwrap()[minute];
        *n = n.saturating_add(1);
    }

    pub fn dates(&self, dir: &Path, today: &str) -> (Vec<String>, bool) {
        let mut dates = vec![today.to_owned()];
        dates.extend(self.0.keys().cloned());
        let mut incomplete = false;
        let files = match fs::read_dir(dir) {
            Ok(files) => Some(files),
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(_) => {
                incomplete = true;
                None
            }
        };
        for entry in files.into_iter().flatten() {
            let Ok(entry) = entry else {
                incomplete = true;
                continue;
            };
            let path = entry.path();
            let Some(prefix) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            if path.extension().is_some_and(|s| s == "json")
                && date_label(&format!("{prefix}-01")).is_some()
            {
                match local_month(dir, prefix) {
                    Ok(month) => dates.extend(month.into_keys()),
                    Err(_) => incomplete = true,
                }
            }
        }
        dates.retain(|d| d.as_str() <= today);
        dates.sort_unstable();
        dates.dedup();
        (dates, incomplete)
    }

    fn merge(&self, date: &str, day: &mut [u32]) {
        if let Some(pending) = self.0.get(date) {
            for (n, delta) in day.iter_mut().zip(pending) {
                *n = n.saturating_add(*delta);
            }
        }
    }

    pub fn day(&self, dir: &Path, date: &str) -> io::Result<Vec<u32>> {
        let mut day = local_month(dir, date)?
            .remove(date)
            .unwrap_or_else(|| vec![0; MINUTES]);
        self.merge(date, &mut day);
        Ok(day)
    }

    pub fn save(&mut self, dir: &Path) -> io::Result<()> {
        while let Some((date, _)) = self.0.first_key_value() {
            fs::create_dir_all(dir)?;
            let path = dir.join(format!("{}.json", &date[..7]));
            let mut month = local_month(dir, date)?;
            let day = month
                .entry(date.clone())
                .or_insert_with(|| vec![0; MINUTES]);
            self.merge(date, day);
            write_json(&path, &month)?;
            self.0.pop_first();
        }
        Ok(())
    }
}

#[derive(Default, Serialize, Deserialize, Debug, PartialEq)]
pub struct Stats {
    pub keys: Counts,
    pub actions: Counts,
}

impl Stats {
    pub fn presses(&self) -> u64 {
        self.keys.values().copied().fold(0, u64::saturating_add)
    }

    #[allow(dead_code)]
    pub fn top(&self) -> Vec<(&str, u64)> {
        let mut rows = self.top_all();
        rows.truncate(10);
        rows
    }

    /// All actions sorted by count, for the scrollable ranking view.
    pub fn top_all(&self) -> Vec<(&str, u64)> {
        let mut rows: Vec<_> = self
            .actions
            .iter()
            .filter(|(_, n)| **n > 0)
            .map(|(k, n)| (k.as_str(), *n))
            .collect();
        rows.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        rows
    }
}

#[derive(Default, Serialize, Deserialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Data {
    pub date: String,
    pub today: Stats,
    pub total: Stats,
}

impl Data {
    pub fn load(path: &Path) -> io::Result<Self> {
        match fs::read(path) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        write_json(path, self)
    }

    pub fn rollover(&mut self, date: &str) -> bool {
        if self.date == date {
            return false;
        }
        self.date = date.to_owned();
        self.today = Stats::default();
        true
    }
}

struct Held {
    device: usize,
    key: &'static str,
    used: bool,
}

fn modifier(name: &str) -> u8 {
    match name {
        "LeftCtrl" | "RightCtrl" => 1,
        "LeftShift" | "RightShift" => 2,
        "LeftAlt" | "RightAlt" => 4,
        "LeftWin" | "RightWin" => 8,
        _ => 0,
    }
}

fn increment(counts: &mut Counts, key: &str) {
    let n = counts.entry(key.to_owned()).or_default();
    *n = n.saturating_add(1);
}

#[derive(Default)]
pub struct Keyboard(Vec<Held>);

pub const SAMPLED: usize = usize::MAX;

impl Keyboard {
    pub fn alt_held(&self) -> bool {
        self.0.iter().any(|k| modifier(k.key) == 4)
    }

    pub fn held(&self, key: &str) -> bool {
        self.0.iter().any(|k| k.key == key)
    }

    pub fn check_tab(&mut self, down: bool) -> bool {
        if !down {
            self.0.retain(|k| k.key != "Tab");
        }
        down && !self.held("Tab")
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }
    pub fn disconnected(&mut self, device: usize) {
        self.0.retain(|k| k.device != device);
    }

    pub fn event(&mut self, data: &mut Data, device: usize, key: &'static str, up: bool) -> Change {
        let index = self
            .0
            .iter()
            .position(|k| k.key == key && (k.device == device || k.device == SAMPLED));
        if up {
            // Windows can deliver only the release of a system shortcut's main key.
            let Some(index) = index else {
                if modifier(key) == 0
                    && !self.held(key)
                    && self.0.iter().any(|k| {
                        modifier(k.key) == 8 || (key == "Tab" && modifier(k.key) == 4 && !k.used)
                    })
                {
                    self.press(data, key);
                    return Change::Press;
                }
                return Change::None;
            };
            // Only count standalone modifiers if the entire chord had no main key.
            let standalone = modifier(key) != 0 && !self.0[index].used;
            if standalone {
                self.action(data, None);
            }
            self.0.swap_remove(index);
            return if standalone {
                Change::Action
            } else {
                Change::None
            };
        }
        if let Some(index) = index {
            // A delayed raw press identifies the device behind a sampled key.
            self.0[index].device = device;
            return Change::None;
        }
        self.0.push(Held {
            device,
            key,
            used: false,
        });
        self.press(data, key);
        Change::Press
    }

    fn press(&mut self, data: &mut Data, key: &str) {
        increment(&mut data.today.keys, key);
        increment(&mut data.total.keys, key);
        if modifier(key) == 0 {
            self.action(data, Some(key));
        }
    }

    fn action(&mut self, data: &mut Data, key: Option<&str>) {
        let mut mask = 0;
        for held in &mut self.0 {
            let bit = modifier(held.key);
            if bit != 0 && (key.is_some() || !held.used) {
                mask |= bit;
                held.used = true;
            }
        }
        let mut name = String::new();
        for (bit, part) in [(1, "Ctrl"), (2, "Shift"), (4, "Alt"), (8, "Win")] {
            if mask & bit != 0 {
                name.push_str(part);
                name.push('+');
            }
        }
        if let Some(key) = key {
            name.push_str(key);
        } else {
            name.pop();
        }
        increment(&mut data.today.actions, &name);
        increment(&mut data.total.actions, &name);
    }
}

#[derive(Debug, PartialEq)]
pub enum Change {
    None,
    Action,
    Press,
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(seq: &[&'static str]) -> Data {
        let mut keyboard = Keyboard::default();
        let mut data = Data::default();
        for k in seq {
            keyboard.event(&mut data, 0, k.trim_start_matches('-'), k.starts_with('-'));
        }
        assert_eq!(data.today, data.total);
        data
    }
    #[test]
    fn win_shortcuts_without_text_input() {
        for seq in [
            &["LeftWin", "D", "D", "-D", "-LeftWin"][..],
            &["LeftWin", "-D", "-LeftWin"],
            &["LeftWin", "D", "-LeftWin", "-D"],
        ] {
            let d = run(seq);
            assert_eq!(d.today.keys["LeftWin"], 1);
            assert_eq!(d.today.keys["D"], 1);
            assert_eq!(d.today.top(), [("Win+D", 1)]);
        }
        let d = run(&["RightWin", "-D", "-D", "-E", "-RightWin"]);
        assert_eq!(d.today.presses(), 4);
        assert_eq!(d.today.top(), [("Win+D", 2), ("Win+E", 1)]);
        assert_eq!(run(&["LeftWin", "-LeftWin"]).today.top(), [("Win", 1)]);
        assert_eq!(run(&["-D"]).today.presses(), 0);
    }

    #[test]
    fn sampled_d_merges_with_delayed_input_and_releases_cleanly() {
        let mut k = Keyboard::default();
        let mut d = Data::default();
        k.event(&mut d, 1, "LeftWin", false);
        assert_eq!(k.event(&mut d, SAMPLED, "D", false), Change::Press);
        k.event(&mut d, 1, "LeftWin", true);
        assert_eq!(k.event(&mut d, 1, "D", false), Change::None);
        assert_eq!(k.event(&mut d, 1, "D", true), Change::None);
        assert_eq!(k.event(&mut d, 1, "D", false), Change::Press);
        assert_eq!(d.today.presses(), 3);
        assert_eq!(d.today.top(), [("D", 1), ("Win+D", 1)]);
        assert_eq!(d.today, d.total);
    }

    #[test]
    fn alt_tab_is_one_action_and_two_presses() {
        for seq in [
            &["LeftAlt", "Tab", "Tab", "-Tab", "-LeftAlt"][..],
            &["LeftAlt", "Tab", "-LeftAlt", "-Tab"],
            &["LeftAlt", "-Tab", "-LeftAlt"],
        ] {
            let d = run(seq);
            assert_eq!(d.today.keys["LeftAlt"], 1);
            assert_eq!(d.today.keys["Tab"], 1);
            assert_eq!(d.today.top(), [("Alt+Tab", 1)]);
        }
        let d = run(&["RightAlt", "Tab", "-Tab", "Tab", "-Tab", "-RightAlt"]);
        assert_eq!(d.today.presses(), 3);
        assert_eq!(d.today.top(), [("Alt+Tab", 2)]);
        assert_eq!(run(&["LeftAlt", "-LeftAlt"]).today.top(), [("Alt", 1)]);
    }

    #[test]
    fn switcher_delayed_and_missing_raw_events() {
        let mut k = Keyboard::default();
        let mut d = Data::default();
        k.event(&mut d, 1, "LeftAlt", false);
        assert!(k.check_tab(true));
        k.event(&mut d, SAMPLED, "Tab", false);
        assert_eq!(k.event(&mut d, 1, "Tab", false), Change::None);
        assert!(!k.check_tab(true));
        assert!(!k.check_tab(false));
        assert_eq!(k.event(&mut d, 1, "Tab", true), Change::None);
        k.event(&mut d, SAMPLED, "Tab", false);
        k.check_tab(false);
        k.event(&mut d, 1, "LeftAlt", true);
        assert_eq!(d.today.top(), [("Alt+Tab", 2)]);
        assert_eq!(d.today.presses(), 3);
        assert_eq!(k.event(&mut d, 1, "Tab", false), Change::Press);
        assert_eq!(d.total.actions["Tab"], 1);
    }

    #[test]
    fn minute_archive_rollover_restart_and_retry() {
        let dir = std::env::temp_dir().join(format!("kc-activity-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let dec = dir.join("2026-12.json");
        let jan = dir.join("2027-01.json");
        let mut a = Activity::default();
        a.press("2026-12-31", 1439);
        a.press("2027-01-01", 0);
        fs::write(&jan, br#"{"2027-01-01":[0]}"#).unwrap();
        assert!(a.day(&dir, "2027-01-01").is_err());
        assert!(a.dates(&dir, "2027-01-01").1);
        assert!(a.save(&dir).is_err());
        assert_eq!(fs::read(&jan).unwrap(), br#"{"2027-01-01":[0]}"#);
        fs::remove_file(&jan).unwrap();
        a.save(&dir).unwrap();
        let mut next = Activity::default();
        next.press("2027-01-01", 0);
        next.press("2027-01-02", 450);
        let (days, incomplete) = next.dates(&dir, "2027-01-02");
        assert!(!incomplete);
        assert_eq!(days, ["2026-12-31", "2027-01-01", "2027-01-02"]);
        assert_eq!(next.day(&dir, "2027-01-01").unwrap()[0], 2);
        assert_eq!(next.day(&dir, "2027-01-02").unwrap()[450], 1);
        next.save(&dir).unwrap();
        assert_eq!(next.day(&dir, "2027-01-01").unwrap()[0], 2);
        let first: BTreeMap<String, Vec<u32>> =
            serde_json::from_slice(&fs::read(&dec).unwrap()).unwrap();
        let second: BTreeMap<String, Vec<u32>> =
            serde_json::from_slice(&fs::read(&jan).unwrap()).unwrap();
        assert_eq!(first["2026-12-31"][1439], 1);
        assert_eq!(second["2027-01-01"][0], 2);
        assert_eq!(second["2027-01-02"][450], 1);
        assert_eq!(second["2027-01-02"].len(), 1440);
        fs::remove_file(dec).unwrap();
        fs::remove_file(jan).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn validate_month_before_display_or_write() {
        // date_label is localized; assert validity without pinning the language
        // (language tests run in parallel and toggle the global setting).
        assert!(date_label("2024-02-29").unwrap().contains("2024"));
        for date in [
            "2025-02-29",
            "2024-02-30",
            "2026-12-00",
            "2026-13-01",
            "2026-1-1",
            "中文日期",
        ] {
            assert!(date_label(date).is_none());
        }
        let file = std::env::temp_dir().join(format!("kc-invalid-{}.json", std::process::id()));
        for dates in [
            vec![],
            vec!["2026-02-29"],
            vec!["2026-12-01", "2027-01-01"],
            vec!["x"],
        ] {
            let data: Month = dates
                .into_iter()
                .map(|d| (d.to_owned(), vec![0; MINUTES]))
                .collect();
            write_json(&file, &data).unwrap();
            assert!(read_month(&file).is_err());
        }
        fs::remove_file(file).unwrap();
    }

    #[test]
    fn held_ctrl_and_repeat() {
        let d = run(&[
            "LeftCtrl",
            "C",
            "C",
            "-C",
            "V",
            "-V",
            "S",
            "-S",
            "-LeftCtrl",
        ]);
        assert_eq!(d.today.presses(), 4);
        assert_eq!(d.today.keys["LeftCtrl"], 1);
        assert_eq!(d.today.top(), [("Ctrl+C", 1), ("Ctrl+S", 1), ("Ctrl+V", 1)]);
    }
    #[test]
    fn sides_order_and_standalone() {
        let d = run(&[
            "RightShift",
            "LeftCtrl",
            "S",
            "-RightShift",
            "-S",
            "-LeftCtrl",
            "RightCtrl",
            "LeftShift",
            "S",
            "-S",
            "-RightCtrl",
            "-LeftShift",
            "LeftShift",
            "-LeftShift",
        ]);
        assert_eq!(d.today.top(), [("Ctrl+Shift+S", 2), ("Shift", 1)]);
        assert_eq!(d.today.keys["LeftShift"], 2);
        assert_eq!(d.today.keys["RightShift"], 1);
        assert_eq!(
            run(&["LeftCtrl", "LeftShift", "-LeftShift", "-LeftCtrl"])
                .today
                .top(),
            [("Ctrl+Shift", 1)]
        );
    }
    #[test]
    fn two_keyboards_pause_and_midnight() {
        let mut k = Keyboard::default();
        let mut d = Data::default();
        d.rollover("2026-12-17");
        k.event(&mut d, 0, "W", false);
        k.event(&mut d, 0, "D", false);
        k.event(&mut d, 1, "W", false);
        assert_eq!(d.today.top(), [("W", 2), ("D", 1)]);
        k.disconnected(1);
        assert_eq!(k.event(&mut d, 0, "W", false), Change::None);
        k.event(&mut d, 0, "LeftCtrl", false);
        k.clear();
        assert_eq!(k.event(&mut d, 0, "LeftCtrl", true), Change::None);
        assert!(!d.rollover("2026-12-17"));
        assert!(d.rollover("2026-12-18"));
        assert_eq!(d.today, Stats::default());
        k.event(&mut d, 1, "S", false);
        assert_eq!(d.today.top(), [("S", 1)]);
        assert_eq!(d.total.presses(), 5);
    }
    #[test]
    fn top_ten_and_file_replacement() {
        let dir = std::env::temp_dir().join(format!("keycounter-test-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let p = dir.join("statistics.json");
        let mut d = Data::load(&p).unwrap();
        d.save(&p).unwrap();
        d = run(&[
            "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "-K", "K",
        ]);
        assert_eq!(d.today.top().len(), 10);
        assert_eq!(d.today.top()[0], ("K", 2));
        d.save(&p).unwrap();
        assert_eq!(d, Data::load(&p).unwrap());
        fs::write(&p, b"{bad").unwrap();
        assert!(Data::load(&p).is_err());
        fs::remove_file(p).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
