use super::*;
use crate::stats::{Activity, Month, MINUTES};
use std::path::Path;
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_TEXT_ALIGNMENT_CENTER as CENTER, DWRITE_TEXT_ALIGNMENT_LEADING as LEFT,
    DWRITE_TEXT_ALIGNMENT_TRAILING as RIGHT,
};

const GOLD: u32 = 0xffca78;
const START: f32 = 92.;
const END: f32 = 1027.;
pub(super) const BASE: f32 = 571.;
const HEIGHT: f32 = 210.;

pub struct Chart {
    pub dates: Vec<String>,
    pub index: usize,
    pub step: usize,
    pub file: Option<Month>,
    pub minutes: Vec<u32>,
    incomplete: bool,
}

impl Default for Chart {
    fn default() -> Self {
        Self {
            dates: Vec::new(),
            index: 0,
            minutes: Vec::new(),
            incomplete: false,
            step: 15,
            file: None,
        }
    }
}

impl Chart {
    pub fn live(&mut self, activity: &Activity, dir: &Path, today: &str) {
        (self.dates, self.incomplete) = activity.dates(dir, today);
        self.file = None;
        self.select(self.dates.len() - 1, activity, dir);
    }

    pub fn open(&mut self, month: Month) {
        self.dates = month.keys().cloned().collect();
        self.index = self.dates.len() - 1;
        self.minutes = month[&self.dates[self.index]].clone();
        self.file = Some(month);
        self.incomplete = false;
    }

    pub fn select(&mut self, index: usize, activity: &Activity, dir: &Path) {
        let Some(date) = self.dates.get(index) else {
            return;
        };
        self.index = index;
        self.minutes = match &self.file {
            Some(month) => month[date].clone(),
            None => activity.day(dir, date).unwrap_or_default(),
        };
    }

    pub fn today(&self) -> bool {
        self.file.is_none() && self.index + 1 == self.dates.len()
    }

    pub fn press(&mut self, minute: usize) {
        if self.today() {
            if let Some(n) = self.minutes.get_mut(minute) {
                *n = n.saturating_add(1);
            }
        }
    }

    fn pitch(&self) -> f32 {
        (END - START) / (MINUTES / self.step) as f32
    }

    fn controls(&self) -> [(Hit, D2D_RECT_F, String); 5] {
        let prev = if self.index > 0 {
            Hit::Day(self.index - 1)
        } else {
            Hit::None
        };
        let next = if self.index + 1 < self.dates.len() {
            Hit::Day(self.index + 1)
        } else {
            Hit::None
        };
        [
            (prev, rect(792., 81., 35., 34.), "‹".to_owned()),
            (next, rect(1010., 81., 35., 34.), "›".to_owned()),
            (Hit::Step(5), rect(835., 284., 68., 35.), crate::lang::step_label(5)),
            (Hit::Step(15), rect(903., 284., 74., 35.), crate::lang::step_label(15)),
            (Hit::Step(60), rect(977., 284., 68., 35.), crate::lang::step_label(60)),
        ]
    }

    pub(super) fn hit(&self, x: f32, y: f32, date_open: bool, date_scroll: f32) -> Hit {
        if date_open && !self.dates.is_empty() {
            let total = self.dates.len();
            let visible = DATE_VISIBLE.min(total);
            let (px, py) = (789., 122.);
            let (pw, row_h) = (259., 34.);
            let ph = visible as f32 * row_h + 8.;
            if (px..px + pw).contains(&x) && (py..py + ph).contains(&y) {
                let row = ((y - py - 4.) / row_h) as usize;
                if row < visible {
                    let start = (date_scroll.round() as usize).min(total - visible);
                    return Hit::DateItem(start + row);
                }
            }
            // Clicking outside the dropdown (but not the date box) closes it.
            return Hit::Date;
        }
        for (hit, r, _) in self.controls() {
            if (r.left..r.right).contains(&x) && (r.top..r.bottom).contains(&y) {
                return hit;
            }
        }
        if (827. ..1010.).contains(&x) && (78. ..118.).contains(&y) {
            return Hit::Date;
        }
        if (START..END).contains(&x) && (343. ..BASE + 4.).contains(&y) && !self.minutes.is_empty()
        {
            return Hit::Bar(((x - START) / self.pitch()) as usize);
        }
        for (hit, r, _) in action_buttons(self.today()) {
            if (r.left..r.right).contains(&x) && (r.top..r.bottom).contains(&y) {
                return hit;
            }
        }
        Hit::None
    }

    pub fn key(&mut self, key: u16, hover: Hit) -> Hit {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_LEFT, VK_TAB};
        if key == VK_TAB {
            self.step = match self.step {
                5 => 15,
                15 => 60,
                _ => 5,
            };
            return Hit::None;
        }
        if self.minutes.is_empty() {
            return Hit::None;
        }
        let i = match hover {
            Hit::Bar(i) if key == VK_LEFT => i.saturating_sub(1),
            Hit::Bar(i) => (i + 1).min(MINUTES / self.step - 1),
            _ => self.summary().peak,
        };
        Hit::Bar(i)
    }

    fn summary(&self) -> Summary {
        let mut s = Summary::default();
        for (i, chunk) in self.minutes.chunks(self.step).enumerate() {
            let n = chunk.iter().map(|&v| u64::from(v)).sum::<u64>();
            s.active += chunk.iter().filter(|&&v| v > 0).count();
            s.total += n;
            if n > s.max {
                s.max = n;
                s.peak = i;
            }
            s.bins.push(n);
        }
        s
    }
}

#[derive(Default)]
struct Summary {
    bins: Vec<u64>,
    total: u64,
    active: usize,
    peak: usize,
    max: u64,
}

fn time(minute: usize) -> String {
    format!("{:02}:{:02}", minute / 60, minute % 60)
}
fn interval(i: usize, step: usize) -> String {
    format!("{}–{}", time(i * step), time((i + 1) * step))
}

/// Rough rendered width of a label so action buttons can size to their text.
fn label_width(s: &str, size: f32) -> f32 {
    s.chars()
        .map(|c| if (c as u32) >= 0x2e80 { size } else { size * 0.56 })
        .sum()
}

/// Action buttons laid out right-to-left so both labels always fit, in any language.
fn action_buttons(today: bool) -> Vec<(Hit, D2D_RECT_F, &'static str)> {
    use crate::lang::{t, Str};
    const SIZE: f32 = 13.;
    const PAD: f32 = 18.;
    const GAP: f32 = 6.;
    const RIGHT: f32 = 1048.;
    const TOP: f32 = 635.;
    const H: f32 = 35.;
    let mut out = Vec::with_capacity(2);
    let open = t(Str::OpenMonthly);
    let open_w = label_width(open, SIZE) + PAD;
    let open_left = RIGHT - open_w;
    out.push((Hit::OpenMonth, rect(open_left, TOP, open_w, H), open));
    if !today {
        let back = t(Str::BackToToday);
        let back_w = label_width(back, SIZE) + PAD;
        out.push((Hit::Today, rect(open_left - GAP - back_w, TOP, back_w, H), back));
    }
    out
}

impl Canvas {
    pub(super) fn activity(&mut self, v: &View) {
        let c = &v.chart;
        let Some(date) = c.dates.get(c.index) else {
            return;
        };
        self.fill(rect(789., 78., 259., 40.), 10., 0x202b39);
        self.fill(rect(832., 281., 216., 41.), 10., 0x202b39);
        if v.hover == Hit::Date {
            self.fill(rect(827., 81., 183., 34.), 7., 0x2c3a4b);
        }
        self.text(
            &crate::lang::date_label(date).unwrap_or_default(),
            rect(827., 80., 163., 36.),
            14,
            false,
            TEXT,
            CENTER,
        );
        self.text("⌄", rect(985., 76., 24., 36.), 17, true, TEXT, CENTER);
        for (hit, r, label) in c.controls() {
            let on = hit == Hit::Step(c.step);
            let color = if on {
                self.fill(r, 7., MINT);
                DARK
            } else if hit == Hit::None {
                0x667381
            } else {
                if hit == v.hover {
                    self.fill(r, 7., 0x2c3a4b);
                }
                TEXT
            };
            self.text(
                &label,
                r,
                if matches!(hit, Hit::Step(_)) { 14 } else { 21 },
                on,
                color,
                CENTER,
            );
        }
        for y in [146., 252., 622.] {
            self.fill(rect(32., y, 1016., 1.), 0., LINE);
        }
        for x in [341., 648.] {
            self.fill(rect(x, 169., 1., 61.), 0., LINE);
        }
        use crate::lang::{t, Str};
        for (x, label) in [
            (32., t(Str::AllDayPresses)),
            (376., t(Str::ActiveTime)),
            (696., t(Str::BusiestPeriod)),
        ] {
            self.text(label, rect(x, 165., 180., 26.), 13, false, DIM, LEFT);
        }
        self.fill(rect(33., 297., 9., 9.), 3., MINT);
        self.text(t(Str::Presses), rect(49., 281., 68., 41.), 15, false, TEXT, LEFT);
        self.fill(rect(124., 297., 9., 9.), 3., GOLD);
        self.text(t(Str::PeakPeriod), rect(140., 281., 85., 41.), 13, false, DIM, LEFT);

        let (note, color) = if c.minutes.is_empty() {
            (t(Str::NoteUnreadable), 0xffb6a5)
        } else if c.incomplete {
            (t(Str::NotePartial), 0xffb6a5)
        } else if c.file.is_some() {
            (t(Str::NoteReadonly), DIM)
        } else {
            ("", DIM)
        };
        if !note.is_empty() {
            self.text(note, rect(32., 623., 700., 60.), 13, false, color, LEFT);
        }
        for (hit, r, label) in action_buttons(c.today()) {
            if hit == v.hover {
                self.fill(r, 7., 0x2c3a4b);
            }
            self.text(label, r, 13, false, MINT, CENTER);
        }
        if c.minutes.is_empty() {
            self.text(
                t(Str::NoRecordForDay),
                rect(0., 435., 1080., 42.),
                19,
                true,
                TEXT,
                CENTER,
            );
            return;
        }
        let s = c.summary();
        self.metric(32., &number(s.total), t(Str::UnitPresses));
        let x = if s.active >= 60 {
            self.metric(376., &(s.active / 60).to_string(), t(Str::UnitHours))
        } else {
            376.
        };
        self.metric(x, &(s.active % 60).to_string(), t(Str::UnitMinutes));
        if s.total > 0 {
            self.text(
                &interval(s.peak, c.step),
                rect(696., 188., 185., 44.),
                25,
                true,
                GOLD,
                LEFT,
            );
            self.text(
                &crate::lang::presses(&number(s.max)),
                rect(868., 201., 179., 29.),
                13,
                false,
                DIM,
                LEFT,
            );
        } else {
            self.text("—", rect(696., 188., 180., 44.), 25, true, GOLD, LEFT);
        }
        self.plot(c, &s, v.hover);
    }

    fn metric(&mut self, x: f32, value: &str, unit: &str) -> f32 {
        let size = if value.len() > 14 { 22 } else { 29 };
        let mut end = x;
        for b in value.bytes() {
            end += size as f32 * if b == b',' { 0.28 } else { 0.62 };
        }
        self.text(
            value,
            rect(x, 189., end - x + 8., 44.),
            size,
            true,
            TEXT,
            LEFT,
        );
        self.text(unit, rect(end + 6., 202., 36., 29.), 13, false, DIM, LEFT);
        end + 42.
    }

    fn plot(&mut self, c: &Chart, s: &Summary, hover: Hit) {
        let mut tick = s.max.div_ceil(4).max(1);
        let power = 10_u64.pow(tick.ilog10());
        tick = tick.div_ceil(power) * power;
        let pitch = c.pitch();
        let gap = (pitch * 0.24).min(5.);
        let unit = HEIGHT / (tick * 4) as f32;
        for i in 0..=4 {
            let y = BASE - i as f32 * HEIGHT / 4.;
            self.text(
                &number(i * tick),
                rect(4., y - 12., START - 14., 24.),
                if tick > 10_000_000 { 9 } else { 12 },
                false,
                DIM,
                RIGHT,
            );
            if i == 0 {
                self.fill(rect(START, y, END - START, 1.), 0., 0x4e6073);
            } else {
                let mut x = START;
                while x < END {
                    self.fill(rect(x, y, 3., 1.), 0., LINE);
                    x += 7.;
                }
            }
        }
        for hour in 0..=24 {
            let x = START + (END - START) * hour as f32 / 24.;
            self.fill(rect(x, BASE, 1., 4.), 0., 0x516272);
            if hour % 2 == 0 {
                self.text(
                    &time(hour * 60),
                    rect(x - 32., BASE + 6., 64., 26.),
                    12,
                    false,
                    DIM,
                    CENTER,
                );
            }
        }
        if s.total == 0 {
            self.fill(rect(436., 443., 208., 40.), 8., BG);
            self.text(
                crate::lang::t(crate::lang::Str::NoPressesForDay),
                rect(436., 443., 208., 40.),
                15,
                false,
                DIM,
                CENTER,
            );
        }
        let mut tip = None;
        for (i, &n) in s.bins.iter().enumerate() {
            let x = START + i as f32 * pitch;
            let h = (n as f32 * unit).max(1.);
            if hover == Hit::Bar(i) {
                self.fill(rect(x, BASE - 219., pitch, 219.), 2., 0x293342);
                tip = Some((i, x + pitch / 2., BASE - h - 49.));
            }
            if n == 0 {
                continue;
            }
            let bar = rect(x + gap / 2., BASE - h, pitch - gap, h);
            let radius = (pitch * 0.22).min(3.);
            if i == s.peak {
                self.fill(bar, radius, GOLD);
            } else {
                let mut p = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES::default();
                p.startPoint.Y = bar.top;
                unsafe {
                    self.bars.SetStartPoint(p.startPoint);
                    self.dc.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: bar,
                            radiusX: radius,
                            radiusY: radius,
                        },
                        &self.bars,
                    );
                }
            }
        }
        if let Some((i, x, y)) = tip {
            let n = number(s.bins[i]);
            let width = 156. + n.len() as f32 * 8.;
            let left = (x - width / 2.).clamp(32., 1048. - width);
            let top = y.max(326.);
            self.fill(rect(left - 1., top - 1., width + 2., 36.), 8., 0x45596c);
            self.fill(rect(left, top, width, 34.), 7., 0x253546);
            self.text(
                &crate::lang::chart_tip(&interval(i, c.step), &n),
                rect(left, top, width, 34.),
                13,
                false,
                TEXT,
                CENTER,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_LEFT, VK_RIGHT, VK_TAB};

    #[test]
    fn whole_day_across_intervals() {
        let mut c = Chart {
            minutes: vec![0; MINUTES],
            ..Default::default()
        };
        assert_eq!(c.step, 15);
        assert_eq!(c.summary().max, 0);
        for i in [0, 5, 14, 15, 59, 60, 1439] {
            c.minutes[i] = 1;
        }
        for (step, max, peak) in [(5, 1, 0), (15, 3, 0), (60, 5, 0)] {
            c.step = step;
            let s = c.summary();
            assert_eq!((s.max, s.peak, s.total, s.active), (max, peak, 7, 7));
            assert_eq!(s.bins.len(), MINUTES / step);
            assert_eq!(s.bins.last(), Some(&1));
            assert!(interval(s.bins.len() - 1, step).ends_with("24:00"));
            assert!(c.hit(START, 450., false, 0.) == Hit::Bar(0));
            assert!(c.hit(END - 0.1, 450., false, 0.) == Hit::Bar(s.bins.len() - 1));
            assert!(c.hit(END, 450., false, 0.) == Hit::None);
        }
        c.minutes[1439] = u32::MAX;
        c.minutes[1438] = u32::MAX;
        assert_eq!(c.summary().max, 2 * u64::from(u32::MAX));
        assert!(c.key(VK_LEFT, Hit::None) == Hit::Bar(23));
        assert!(c.key(VK_RIGHT, Hit::Bar(23)) == Hit::Bar(23));
        c.key(VK_TAB, Hit::None);
        assert_eq!(c.step, 5);
    }

    #[test]
    fn switch_between_live_history_and_read_only_file() {
        let dir = std::env::temp_dir().join(format!("kc-chart-{}", std::process::id()));
        let mut a = Activity::default();
        let mut c = Chart::default();
        a.press("2026-12-31", 1439);
        c.live(&a, &dir, "2027-01-01");
        assert!(c.today() && c.hit(808., 95., false, 0.) == Hit::Day(0));
        a.press("2027-01-01", 0);
        c.press(0);
        assert_eq!(c.summary().total, 1);
        a.save(&dir).unwrap();
        c.select(0, &a, &dir);
        a.press("2027-01-01", 2);
        c.press(2);
        assert_eq!(c.summary().total, 1);
        c.select(1, &a, &dir);
        assert_eq!(c.summary().total, 2);
        c.open(Month::from([("2027-01-01".into(), vec![0; MINUTES])]));
        c.press(3);
        assert!(!c.today());
        assert_eq!(c.summary().total, 0);
        c.live(&a, &dir, "2027-01-01");
        assert_eq!(c.summary().total, 2);
        fs::remove_file(dir.join("2026-12.json")).unwrap();
        fs::remove_file(dir.join("2027-01.json")).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
