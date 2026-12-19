use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Zh,
    En,
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

pub fn current() -> Lang {
    if CURRENT.load(Ordering::Relaxed) == 1 {
        Lang::En
    } else {
        Lang::Zh
    }
}

pub fn set(lang: Lang) {
    CURRENT.store(if lang == Lang::En { 1 } else { 0 }, Ordering::Relaxed);
}

pub fn toggle() -> Lang {
    let next = if current() == Lang::Zh {
        Lang::En
    } else {
        Lang::Zh
    };
    set(next);
    next
}

pub fn load(dir: &std::path::Path) {
    if let Ok(s) = std::fs::read_to_string(dir.join("lang.txt")) {
        if s.trim() == "en" {
            set(Lang::En);
        }
    }
}

pub fn save(dir: &std::path::Path) {
    let value = if current() == Lang::En { "en" } else { "zh" };
    let _ = std::fs::write(dir.join("lang.txt"), value);
}

/// A stateless string key. Use `t()` for plain text and the dedicated
/// functions below for strings that carry parameters.
#[derive(Clone, Copy)]
pub enum Str {
    Saving,
    Paused,
    Counting,
    Heatmap,
    KeyRanking,
    Activity,
    Today,
    AllTime,
    Rank,
    KeyOrShortcut,
    Count,
    NoKeyRecords,
    Unused,
    Low,
    High,
    AllDayPresses,
    ActiveTime,
    BusiestPeriod,
    Presses,
    PeakPeriod,
    NoteUnreadable,
    NotePartial,
    NoteReadonly,
    BackToToday,
    OpenMonthly,
    NoRecordForDay,
    NoPressesForDay,
    UnitPresses,
    UnitHours,
    UnitMinutes,
    MenuHeat,
    MenuActivity,
    MenuTodayRank,
    MenuAllRank,
    MenuPause,
    MenuResume,
    MenuStartup,
    MenuQuit,
    MenuLanguage,
    SysHeat,
    SysToday,
    SysAll,
    SysRank,
    SysActivity,
    SysPause,
    SysResume,
    SysStartup,
    SysQuit,
    SysLanguage,
    FileDialogTitle,
    FileDialogFilter,
    ErrPaint,
    ErrFileDialog,
    ErrOpenMonth,
    ErrToggleState,
    ErrToggleStartup,
    ErrSaveQuit,
    ErrReadData,
    ErrNoLocalData,
    ErrRuntime,
    ErrPathTooLong,
}

pub fn t(s: Str) -> &'static str {
    use Lang::*;
    use Str::*;
    match (current(), s) {
        (Zh, Saving) => "保存失败",
        (En, Saving) => "Save failed",
        (Zh, Paused) => "已暂停",
        (En, Paused) => "Paused",
        (Zh, Counting) => "统计中",
        (En, Counting) => "Counting",

        (Zh, Heatmap) => "键盘热力图",
        (En, Heatmap) => "Heatmap",
        (Zh, KeyRanking) => "排行榜",
        (En, KeyRanking) => "Key rankings",
        (Zh, Activity) => "活跃时段",
        (En, Activity) => "Activity",

        (Zh, Today) => "今日",
        (En, Today) => "Today",
        (Zh, AllTime) => "累计",
        (En, AllTime) => "All time",

        (Zh, Rank) => "排名",
        (En, Rank) => "Rank",
        (Zh, KeyOrShortcut) => "按键 / 组合键",
        (En, KeyOrShortcut) => "Key / shortcut",
        (Zh, Count) => "次数",
        (En, Count) => "Count",
        (Zh, NoKeyRecords) => "暂无按键记录",
        (En, NoKeyRecords) => "No key records yet",

        (Zh, Unused) => "未使用",
        (En, Unused) => "Unused",
        (Zh, Low) => "低频",
        (En, Low) => "Low",
        (Zh, High) => "高频",
        (En, High) => "High",

        (Zh, AllDayPresses) => "全天按键",
        (En, AllDayPresses) => "All-day presses",
        (Zh, ActiveTime) => "活跃时间",
        (En, ActiveTime) => "Active time",
        (Zh, BusiestPeriod) => "最繁忙时段",
        (En, BusiestPeriod) => "Busiest period",
        (Zh, Presses) => "按键次数",
        (En, Presses) => "Presses",
        (Zh, PeakPeriod) => "峰值时段",
        (En, PeakPeriod) => "Peak period",

        (Zh, NoteUnreadable) => "无法读取当天的月度记录，原文件已保留",
        (En, NoteUnreadable) => "Cannot read this day's monthly record; the original file was kept",
        (Zh, NotePartial) => "部分月度记录无法读取，已保留原文件",
        (En, NotePartial) => "Some monthly records could not be read; original files were kept",
        (Zh, NoteReadonly) => "正在只读查看所选文件，当前统计不受影响",
        (En, NoteReadonly) => "Viewing the selected file read-only; live statistics are unaffected",

        (Zh, BackToToday) => "返回今天",
        (En, BackToToday) => "Back to today",
        (Zh, OpenMonthly) => "打开本地月度记录…",
        (En, OpenMonthly) => "Open local monthly record…",
        (Zh, NoRecordForDay) => "当天记录不可用",
        (En, NoRecordForDay) => "Record unavailable for this day",
        (Zh, NoPressesForDay) => "当天暂无按键记录",
        (En, NoPressesForDay) => "No presses recorded for this day",

        (Zh, UnitPresses) => "次",
        (En, UnitPresses) => "presses",
        (Zh, UnitHours) => "小时",
        (En, UnitHours) => "h",
        (Zh, UnitMinutes) => "分钟",
        (En, UnitMinutes) => "min",

        (Zh, MenuHeat) => "键盘热力图",
        (En, MenuHeat) => "Heatmap",
        (Zh, MenuActivity) => "活跃时段",
        (En, MenuActivity) => "Activity",
        (Zh, MenuTodayRank) => "今日排行榜",
        (En, MenuTodayRank) => "Today's rankings",
        (Zh, MenuAllRank) => "累计排行榜",
        (En, MenuAllRank) => "All-time rankings",
        (Zh, MenuPause) => "暂停统计",
        (En, MenuPause) => "Pause counting",
        (Zh, MenuResume) => "继续统计",
        (En, MenuResume) => "Resume counting",
        (Zh, MenuStartup) => "开机自启动",
        (En, MenuStartup) => "Start with Windows",
        (Zh, MenuQuit) => "退出",
        (En, MenuQuit) => "Quit",
        (Zh, MenuLanguage) => "语言：简体中文",
        (En, MenuLanguage) => "Language: English",

        (Zh, SysHeat) => "键盘热力图 (&H)",
        (En, SysHeat) => "&Heatmap",
        (Zh, SysToday) => "今日榜 (&D)",
        (En, SysToday) => "&Today",
        (Zh, SysAll) => "累计榜 (&A)",
        (En, SysAll) => "&All time",
        (Zh, SysRank) => "排行榜 (&R)",
        (En, SysRank) => "&Rankings",
        (Zh, SysActivity) => "活跃时段 (&T)",
        (En, SysActivity) => "&Activity",
        (Zh, SysPause) => "暂停统计 (&P)",
        (En, SysPause) => "&Pause counting",
        (Zh, SysResume) => "继续统计 (&P)",
        (En, SysResume) => "&Resume counting",
        (Zh, SysStartup) => "开机自启动 (&S)",
        (En, SysStartup) => "&Start with Windows",
        (Zh, SysQuit) => "退出 (&X)",
        (En, SysQuit) => "E&xit",
        (Zh, SysLanguage) => "语言 / Language (&L)",
        (En, SysLanguage) => "&Language / 语言",

        (Zh, FileDialogTitle) => "只读查看月度记录",
        (En, FileDialogTitle) => "View monthly record (read-only)",
        (Zh, FileDialogFilter) => "月度记录 (*.json)\0*.json\0",
        (En, FileDialogFilter) => "Monthly record (*.json)\0*.json\0",

        (Zh, ErrPaint) => "无法绘制窗口。",
        (En, ErrPaint) => "Unable to draw the window.",
        (Zh, ErrFileDialog) => "无法打开文件选择窗口。",
        (En, ErrFileDialog) => "Unable to open the file dialog.",
        (Zh, ErrOpenMonth) => {
            "无法打开月度记录。请从 activity 目录或备份中选择单个月的 JSON 文件。"
        }
        (En, ErrOpenMonth) => {
            "Unable to open the monthly record. Choose a single-month JSON file from the activity folder or a backup."
        }
        (Zh, ErrToggleState) => "无法更改统计状态。",
        (En, ErrToggleState) => "Unable to change the counting state.",
        (Zh, ErrToggleStartup) => "无法更改开机自启动。",
        (En, ErrToggleStartup) => "Unable to change the startup setting.",
        (Zh, ErrSaveQuit) => "保存统计失败。\n仍要退出并放弃未保存的次数吗？",
        (En, ErrSaveQuit) => "Failed to save statistics.\nQuit anyway and discard unsaved counts?",
        (Zh, ErrReadData) => "无法读取 {}，已保留原文件。",
        (En, ErrReadData) => "Unable to read {}; the original file was kept.",
        (Zh, ErrNoLocalData) => "找不到本地应用数据目录",
        (En, ErrNoLocalData) => "Local application data directory not found",
        (Zh, ErrRuntime) => "Key Counter 无法继续运行。",
        (En, ErrRuntime) => "Key Counter cannot continue.",
        (Zh, ErrPathTooLong) => "程序路径过长，请将 EXE 移到较短的路径。",
        (En, ErrPathTooLong) => "The program path is too long. Move the EXE to a shorter path.",
    }
}

pub fn total_presses(n: &str) -> String {
    match current() {
        Lang::Zh => format!("共 {} 次按键", n),
        Lang::En => format!("{} key presses", n),
    }
}

pub fn rank_fmt(n: usize) -> String {
    match current() {
        Lang::Zh => format!("第 {} 名", n),
        Lang::En => format!("#{}", n),
    }
}

pub fn usage(a: usize, b: usize) -> String {
    match current() {
        Lang::Zh => format!("已使用 {} / {} 个键位", a, b),
        Lang::En => format!("{} / {} keys used", a, b),
    }
}

pub fn share_info(count: &str, pct: f64, rank: &str) -> String {
    match current() {
        Lang::Zh => format!("{} 次      ·      占比 {:.2}%      ·      {}", count, pct, rank),
        Lang::En => format!("{} presses      ·      {:.2}%      ·      {}", count, pct, rank),
    }
}

pub fn presses(n: &str) -> String {
    match current() {
        Lang::Zh => format!("{} 次", n),
        Lang::En => format!("{} presses", n),
    }
}

pub fn today_count(n: &str) -> String {
    match current() {
        Lang::Zh => format!("今日 {} 次", n),
        Lang::En => format!("Today: {} presses", n),
    }
}

pub fn all_count(n: &str) -> String {
    match current() {
        Lang::Zh => format!("累计 {} 次", n),
        Lang::En => format!("All time: {} presses", n),
    }
}

pub fn tip(state: &str, today: &str, all: &str) -> String {
    match current() {
        Lang::Zh => format!("Key Counter  ·  {}\n{}\n{}", state, today, all),
        Lang::En => format!("Key Counter  ·  {}\n{}\n{}", state, today, all),
    }
}

pub fn step_label(minutes: u32) -> String {
    match current() {
        Lang::Zh => format!("{} 分钟", minutes),
        Lang::En => {
            if minutes >= 60 {
                format!("{} h", minutes / 60)
            } else {
                format!("{} min", minutes)
            }
        }
    }
}

pub fn chart_tip(interval: &str, count: &str) -> String {
    match current() {
        Lang::Zh => format!("{}  ·  {} 次", interval, count),
        Lang::En => format!("{}  ·  {} presses", interval, count),
    }
}

pub fn with_err(key: Str, e: &impl std::fmt::Display) -> String {
    format!("{}{}", t(key), e)
}

pub fn read_data_err(path: &str, e: &impl std::fmt::Display) -> String {
    t(Str::ErrReadData).replace("{}", path) + &e.to_string()
}

pub fn runtime_err(e: &impl std::fmt::Display) -> String {
    format!("{}\n{}", t(Str::ErrRuntime), e)
}

pub fn save_quit_err(e: &impl std::fmt::Display) -> String {
    format!("{}\n{}", t(Str::ErrSaveQuit), e)
}

pub fn open_month_err(e: &impl std::fmt::Display) -> String {
    format!("{}\n{}", t(Str::ErrOpenMonth), e)
}

/// Localized weekday/month date label. Returns None for an invalid date.
pub fn date_label(date: &str) -> Option<String> {
    use windows_sys::Win32::{
        Foundation::{FILETIME, SYSTEMTIME},
        System::Time::{FileTimeToSystemTime, SystemTimeToFileTime},
    };
    if date.len() != 10
        || !date.bytes().enumerate().all(|(i, b)| match i {
            4 | 7 => b == b'-',
            _ => b.is_ascii_digit(),
        })
    {
        return None;
    }
    let mut day = SYSTEMTIME {
        wYear: date[..4].parse().ok()?,
        wMonth: date[5..7].parse().ok()?,
        wDay: date[8..].parse().ok()?,
        ..Default::default()
    };
    let mut file = FILETIME::default();
    unsafe {
        if SystemTimeToFileTime(&day, &mut file) == 0 || FileTimeToSystemTime(&file, &mut day) == 0
        {
            return None;
        }
    }
    let (y, m, d) = (day.wYear, day.wMonth, day.wDay);
    Some(match current() {
        Lang::Zh => {
            let weekday = ["日", "一", "二", "三", "四", "五", "六"][day.wDayOfWeek as usize];
            format!("{}年{}月{}日 周{}", y, m, d, weekday)
        }
        Lang::En => {
            let weekday = [
                "Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat",
            ][day.wDayOfWeek as usize];
            let month = [
                "Jan", "Feb", "Mar", "Apr", "May", "Jun",
                "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
            ][(m - 1) as usize];
            format!("{}, {} {}, {}", weekday, month, d, y)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Keep all global-language assertions in one test: separate #[test] fns run
    // in parallel and would race over the shared CURRENT setting.
    #[test]
    fn localization_follows_language() {
        set(Lang::Zh);
        assert_eq!(t(Str::Counting), "统计中");
        assert_eq!(presses("1,024"), "1,024 次");
        assert_eq!(date_label("2024-02-29").unwrap(), "2024年2月29日 周四");

        set(Lang::En);
        assert_eq!(t(Str::Counting), "Counting");
        assert_eq!(presses("1,024"), "1,024 presses");
        assert_eq!(date_label("2024-02-29").unwrap(), "Thu, Feb 29, 2024");
        assert!(date_label("2025-02-29").is_none());

        set(Lang::Zh);
    }
}
