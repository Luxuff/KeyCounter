#![windows_subsystem = "windows"]
mod keys;
mod lang;
mod stats;
mod surface;
mod tray;
mod view;

use stats::{Activity, Change, Data, Keyboard};
use std::{
    cell::RefCell,
    fs, io,
    os::windows::{
        ffi::{OsStrExt, OsStringExt},
        fs::OpenOptionsExt,
    },
    path::PathBuf,
    ptr::{null, null_mut},
};
use view::{Canvas, Chart, Hit, Page, View};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{
            LibraryLoader::GetModuleHandleW,
            RemoteDesktop::{
                WTSRegisterSessionNotification, WTSUnRegisterSessionNotification,
                NOTIFY_FOR_THIS_SESSION,
            },
            SystemInformation::GetLocalTime,
        },
        UI::{
            Controls::{Dialogs::*, WM_MOUSELEAVE},
            HiDpi::*,
            Input::{KeyboardAndMouse::*, *},
            Shell::{NIM_ADD, NIM_DELETE, NIM_MODIFY, NINF_KEY, NIN_SELECT},
            WindowsAndMessaging::*,
        },
    },
};

const CLASS: *const u16 = w!("KeyCounter.Main.1");
const OPEN: u32 = WM_APP + 2;
const REPAINT: u32 = WM_APP + 3;
const SAVE: usize = 1;
const REFRESH: usize = 2;
const RETRY: usize = 3;
const CHECK_TAB: usize = 4;
const RELEASE_WIN: usize = 5;
const KEY_SELECT: u32 = NIN_SELECT | NINF_KEY;

struct App {
    path: PathBuf,
    data: Data,
    activity: Activity,
    keyboard: Keyboard,
    released_win: Option<(usize, &'static str)>,
    local_day: (u16, u16, u16),
    dirty: bool,
    tip_changed: bool,
    redraw: bool,
    view: View,
    scale: f32,
    canvas: Option<Canvas>,
    menu: tray::Menu,
    taskbar: u32,
}

impl App {
    fn date(&mut self) -> usize {
        let mut t = SYSTEMTIME::default();
        unsafe {
            GetLocalTime(&mut t);
        }
        let day = (t.wYear, t.wMonth, t.wDay);
        let minute = usize::from(t.wHour) * 60 + usize::from(t.wMinute);
        if day == self.local_day {
            return minute;
        }
        self.local_day = day;
        let date = format!("{:04}-{:02}-{:02}", t.wYear, t.wMonth, t.wDay);
        if self.data.rollover(&date) {
            let c = &self.view.chart;
            if !c.dates.is_empty() && c.file.is_none() {
                let previous = (!c.today()).then(|| c.dates[c.index].clone());
                self.show_today();
                if let Some(previous) = previous {
                    if let Ok(index) = self.view.chart.dates.binary_search(&previous) {
                        self.select_day(index);
                    }
                }
            }
            self.dirty = true;
            self.tip_changed = true;
            self.redraw = true;
        }
        minute
    }

    fn show_today(&mut self) {
        self.view.chart.live(
            &self.activity,
            &self.path.with_file_name("activity"),
            &self.data.date,
        );
        self.view.hover = Hit::None;
    }

    fn select_day(&mut self, index: usize) {
        self.view
            .chart
            .select(index, &self.activity, &self.path.with_file_name("activity"));
        self.view.hover = Hit::None;
    }

    fn save(&mut self) -> io::Result<()> {
        if self.dirty {
            let result = self
                .data
                .save(&self.path)
                .and_then(|_| self.activity.save(&self.path.with_file_name("activity")));
            self.view.save_error = result.is_err();
            self.dirty = result.is_err();
            result?;
        }
        Ok(())
    }

    fn input(&mut self, hwnd: HWND, handle: HRAWINPUT) {
        if self.view.paused {
            return;
        }
        let mut raw = RAWINPUT::default();
        let mut len = size_of::<RAWINPUT>() as u32;
        let bytes = unsafe {
            GetRawInputData(
                handle,
                RID_INPUT,
                (&mut raw as *mut RAWINPUT).cast(),
                &mut len,
                size_of::<RAWINPUTHEADER>() as u32,
            )
        };
        if bytes == u32::MAX
            || (bytes as usize) < size_of::<RAWINPUTHEADER>() + size_of::<RAWKEYBOARD>()
            || raw.header.dwType != RIM_TYPEKEYBOARD
        {
            return;
        }
        let key = unsafe { raw.data.keyboard };
        let Some(name) = keys::physical(key.MakeCode, key.Flags, key.VKey) else {
            return;
        };
        let up = key.Flags & RI_KEY_BREAK as u16 != 0;
        let device = raw.header.hDevice as usize;
        let win = matches!(name, "LeftWin" | "RightWin");
        // The shell can consume D-down and deliver D-up just after Win-up.
        if !up || win {
            self.finish_win(hwnd);
        }
        if up
            && win
            && self.keyboard.held(name)
            && unsafe { SetTimer(hwnd, RELEASE_WIN, 200, None) } != 0
        {
            self.released_win = Some((device, name));
            return;
        }
        let checking = self.keyboard.alt_held();
        self.record(device, name, up);
        self.finish_win(hwnd);
        if !checking && self.keyboard.alt_held() {
            unsafe {
                SetTimer(hwnd, CHECK_TAB, 15, None);
            }
        }
    }

    fn finish_win(&mut self, hwnd: HWND) {
        if let Some((device, name)) = self.released_win.take() {
            unsafe {
                KillTimer(hwnd, RELEASE_WIN);
            }
            self.record(device, name, true);
        }
    }

    fn record(&mut self, device: usize, name: &'static str, up: bool) {
        let minute = self.date();
        match self.keyboard.event(&mut self.data, device, name, up) {
            Change::None => return,
            Change::Press => {
                self.activity.press(&self.data.date, minute);
                self.view.chart.press(minute);
            }
            Change::Action => (),
        }
        self.redraw = true;
        self.dirty = true;
        self.tip_changed = true;
    }

    fn hit(&self, pos: LPARAM) -> Hit {
        self.view.hit(
            pos as i16 as f32 / self.scale,
            (pos >> 16) as i16 as f32 / self.scale,
        )
    }

    /// Handle a scroll wheel step. Returns true when the view changed.
    fn scroll(&mut self, x: f32, y: f32, delta: f32) -> bool {
        self.view.scroll(x, y, delta)
    }

    fn paint(&mut self, hwnd: HWND) -> windows::core::Result<()> {
        if self.canvas.is_none() {
            self.canvas = Some(Canvas::new()?);
        }
        let stats = if self.view.all {
            &self.data.total
        } else {
            &self.data.today
        };
        self.view.rank_rows = stats.top_all().len();
        self.canvas
            .as_mut()
            .unwrap()
            .render(hwnd, self.scale, &self.view, stats)?;
        self.redraw = false;
        Ok(())
    }
}

fn error(message: &str) {
    let msg: Vec<_> = message.encode_utf16().chain([0]).collect();
    unsafe {
        MessageBoxW(
            null_mut(),
            msg.as_ptr(),
            w!("Key Counter"),
            MB_ICONERROR | MB_OK,
        );
    }
}

fn listen(hwnd: HWND, active: bool) -> io::Result<()> {
    let device = RAWINPUTDEVICE {
        usUsagePage: 1,
        usUsage: 6,
        dwFlags: if active {
            RIDEV_INPUTSINK | RIDEV_DEVNOTIFY
        } else {
            RIDEV_REMOVE
        },
        hwndTarget: if active { hwnd } else { null_mut() },
    };
    if unsafe { RegisterRawInputDevices(&device, 1, size_of::<RAWINPUTDEVICE>() as u32) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

// Layered windows do not receive WM_PAINT, so repaint through a custom message.
fn refresh(hwnd: HWND) {
    unsafe {
        PostMessageW(hwnd, REPAINT, 0, 0);
    }
}

fn hide(hwnd: HWND, app: &RefCell<App>) {
    unsafe {
        KillTimer(hwnd, REFRESH);
        ShowWindow(hwnd, SW_HIDE);
    }
    let mut a = app.borrow_mut();
    a.canvas = None;
    a.view.chart = Chart::default();
}

fn layout(p: POINT, (w, h): (f32, f32)) -> (RECT, f32, i32, i32) {
    unsafe {
        let mon = MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        GetMonitorInfoW(mon, &mut info);
        let work = info.rcWork;
        let mut dx = 96;
        let mut dy = 96;
        GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
        let scale = (dx as f32 / 96.)
            .min((work.right - work.left - 32) as f32 / w)
            .min((work.bottom - work.top - 32) as f32 / h)
            .max(0.25);
        let (width, height) = ((w * scale).round() as i32, (h * scale).round() as i32);
        (work, scale, width, height)
    }
}

fn show(hwnd: HWND, app: &RefCell<App>, page: Page, all: bool) {
    unsafe {
        if IsIconic(hwnd) != 0 {
            ShowWindow(hwnd, SW_RESTORE);
        }
        let mut p = POINT::default();
        GetCursorPos(&mut p);
        let (work, scale, width, height) = layout(p, page.size());
        let (x, y) = if page != Page::Rank {
            (
                (work.left + work.right - width) / 2,
                (work.top + work.bottom - height) / 2,
            )
        } else {
            (work.right - width - 14, work.bottom - height - 14)
        };
        {
            let mut a = app.borrow_mut();
            a.date();
            a.view.page = page;
            a.view.all = all;
            a.view.hover = Hit::None;
            a.view.rank_scroll = 0.;
            a.view.scroll_grab = None;
            a.view.date_open = false;
            a.view.date_scroll = 0.;
            a.view.chart = Chart::default();
            if page == Page::Activity {
                a.show_today();
            }
            a.scale = scale;
        }
        SetWindowPos(hwnd, HWND_TOP, x, y, width, height, SWP_SHOWWINDOW);
        SetForegroundWindow(hwnd);
        SetTimer(hwnd, REFRESH, 500, None);
        refresh(hwnd);
    }
}

fn update_icon(hwnd: HWND, app: &RefCell<App>, message: u32) {
    let info = tray::info(hwnd, &app.borrow());
    let ok = tray::notify(info, message);
    unsafe {
        if ok {
            app.borrow_mut().tip_changed = false;
            KillTimer(hwnd, RETRY);
        } else {
            SetTimer(hwnd, RETRY, 3000, None);
        }
    }
}

fn save(hwnd: HWND, app: &RefCell<App>) -> io::Result<()> {
    let (changed, result) = {
        let mut a = app.borrow_mut();
        let had_error = a.view.save_error;
        a.date();
        let result = a.save();
        if had_error != a.view.save_error {
            a.redraw = true;
        }
        (a.tip_changed || had_error != a.view.save_error, result)
    };
    if changed {
        update_icon(hwnd, app, NIM_MODIFY);
    }
    result
}

#[allow(dead_code)]
fn choose_date(hwnd: HWND, app: &RefCell<App>) {
    let (dates, index, scale) = {
        let a = app.borrow();
        (a.view.chart.dates.clone(), a.view.chart.index, a.scale)
    };
    let mut pos = POINT {
        x: (1048. * scale) as i32,
        y: (120. * scale) as i32,
    };
    unsafe {
        ClientToScreen(hwnd, &mut pos);
        let menu = CreatePopupMenu();
        let mut group = menu;
        for (i, date) in dates.iter().enumerate().rev() {
            if dates.len() > 31 && (i + 1 == dates.len() || date[..7] != dates[i + 1][..7]) {
                group = CreatePopupMenu();
                let label: Vec<_> = date[..7].encode_utf16().chain([0]).collect();
                AppendMenuW(menu, MF_POPUP, group as _, label.as_ptr());
            }
            let label: Vec<_> = stats::date_label(date)
                .unwrap_or_default()
                .encode_utf16()
                .chain([0])
                .collect();
            AppendMenuW(
                group,
                if i == index { MF_CHECKED } else { MF_STRING },
                i + 1,
                label.as_ptr(),
            );
        }
        let cmd = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTALIGN,
            pos.x,
            pos.y,
            0,
            hwnd,
            null(),
        );
        DestroyMenu(menu);
        if cmd > 0 {
            let mut a = app.borrow_mut();
            if let Ok(i) = a.view.chart.dates.binary_search(&dates[cmd as usize - 1]) {
                a.select_day(i);
            }
        }
    }
    refresh(hwnd);
}

fn open_month(hwnd: HWND, app: &RefCell<App>) {
    let dir = app.borrow().path.with_file_name("activity");
    let initial: Vec<_> = dir.as_os_str().encode_wide().chain([0]).collect();
    let mut file = [0u16; 32768];
    let title: Vec<_> = lang::t(lang::Str::FileDialogTitle)
        .encode_utf16().chain([0]).collect();
    let filter: Vec<_> = lang::t(lang::Str::FileDialogFilter)
        .encode_utf16().chain([0]).collect();
    let mut dialog = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: hwnd,
        lpstrInitialDir: initial.as_ptr(),
        lpstrTitle: title.as_ptr(),
        lpstrFilter: filter.as_ptr(),
        lpstrFile: file.as_mut_ptr(),
        nMaxFile: file.len() as u32,
        Flags: OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR | OFN_HIDEREADONLY | OFN_DONTADDTORECENT,
        ..Default::default()
    };
    if unsafe { GetOpenFileNameW(&mut dialog) } == 0 {
        if unsafe { CommDlgExtendedError() } != 0 {
            error(lang::t(lang::Str::ErrFileDialog));
        }
        return;
    }
    let len = file.iter().position(|&v| v == 0).unwrap_or(file.len());
    let path = PathBuf::from(std::ffi::OsString::from_wide(&file[..len]));
    match stats::read_month(&path) {
        Ok(month) => {
            let mut a = app.borrow_mut();
            if a.view.page == Page::Activity {
                a.view.chart.open(month);
                a.view.hover = Hit::None;
                refresh(hwnd);
            }
        }
        Err(e) => error(&lang::open_month_err(&e)),
    }
}

fn command(hwnd: HWND, app: &RefCell<App>, cmd: i32) {
    match cmd {
        tray::HEAT => show(hwnd, app, Page::Heat, false),
        tray::ACTIVITY => show(hwnd, app, Page::Activity, false),
        tray::TODAY | tray::ALL => show(hwnd, app, Page::Rank, cmd == tray::ALL),
        tray::PAUSE => {
            let resume = app.borrow().view.paused;
            if let Err(e) = listen(hwnd, resume) {
                error(&lang::with_err(lang::Str::ErrToggleState, &e));
                return;
            }
            {
                let mut a = app.borrow_mut();
                a.finish_win(hwnd);
                a.view.paused = !resume;
                a.keyboard.clear();
            }
            let _ = save(hwnd, app);
            update_icon(hwnd, app, NIM_MODIFY);
            refresh(hwnd);
        }
        tray::STARTUP => {
            if let Err(e) = tray::toggle_startup() {
                error(&lang::with_err(lang::Str::ErrToggleStartup, &e));
            }
        }
        tray::LANG => {
            let dir = { let a = app.borrow(); a.path.parent().map(|p| p.to_path_buf()) };
            lang::toggle();
            if let Some(dir) = dir {
                lang::save(&dir);
            }
            update_icon(hwnd, app, NIM_MODIFY);
            refresh(hwnd);
            let popup = app.borrow().menu.hwnd;
            if !popup.is_null() && unsafe { IsWindowVisible(popup) } != 0 {
                refresh(popup);
            }
        }
        tray::EXIT => {
            app.borrow_mut().finish_win(hwnd);
            if let Err(e) = save(hwnd, app) {
                let text: Vec<_> = format!("{}\0", lang::save_quit_err(&e))
                    .encode_utf16()
                    .collect();
                if unsafe {
                    MessageBoxW(
                        hwnd,
                        text.as_ptr(),
                        w!("Key Counter"),
                        MB_ICONWARNING | MB_YESNO | MB_DEFBUTTON2,
                    )
                } != IDYES
                {
                    return;
                }
            }
            unsafe {
                PostQuitMessage(0);
            }
        }
        _ => {}
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // The cell lives on the message loop's stack. Win32 can re-enter this procedure.
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const RefCell<App>;
    let Some(app) = ptr.as_ref() else {
        return DefWindowProcW(hwnd, msg, wp, lp);
    };
    match msg {
        WM_INPUT => {
            app.borrow_mut().input(hwnd, lp as HRAWINPUT);
            return DefWindowProcW(hwnd, msg, wp, lp);
        }
        WM_INPUT_DEVICE_CHANGE if wp as u32 == GIDC_REMOVAL => {
            let mut a = app.borrow_mut();
            a.finish_win(hwnd);
            a.keyboard.disconnected(lp as usize)
        }
        WM_TIMER if wp == SAVE => {
            let _ = save(hwnd, app);
            let popup = app.borrow().menu.hwnd;
            if !popup.is_null() && IsWindowVisible(popup) != 0 {
                refresh(popup);
            }
        }
        WM_TIMER if wp == RETRY => update_icon(hwnd, app, NIM_ADD),
        WM_TIMER if wp == RELEASE_WIN => {
            let mut a = app.borrow_mut();
            // D can still be held after Win was released, with no raw D-down.
            if a.released_win.is_some()
                && !a.keyboard.held("D")
                && GetAsyncKeyState(VK_D as i32) < 0
            {
                a.record(stats::SAMPLED, "D", false);
            }
            a.finish_win(hwnd);
        }
        WM_TIMER if wp == CHECK_TAB => {
            let mut a = app.borrow_mut();
            if a.view.paused {
                KillTimer(hwnd, CHECK_TAB);
            } else {
                let tab = GetAsyncKeyState(VK_TAB as i32) < 0;
                let alt = a.keyboard.alt_held() && GetAsyncKeyState(VK_MENU as i32) < 0;
                if a.keyboard.check_tab(tab) && alt {
                    a.record(stats::SAMPLED, "Tab", false);
                }
                if !alt && !tab {
                    KillTimer(hwnd, CHECK_TAB);
                }
            }
        }
        WM_SIZE if wp == SIZE_MINIMIZED as usize => {
            KillTimer(hwnd, REFRESH);
            app.borrow_mut().canvas = None;
        }
        WM_SIZE if wp == SIZE_RESTORED as usize && IsWindowVisible(hwnd) != 0 => {
            SetTimer(hwnd, REFRESH, 500, None);
            refresh(hwnd);
        }
        WM_TIMER if wp == REFRESH => {
            let redraw = {
                let mut a = app.borrow_mut();
                a.date();
                a.redraw
            };
            if redraw {
                refresh(hwnd);
            }
        }
        WM_TIMECHANGE | WM_WTSSESSION_CHANGE | WM_POWERBROADCAST => {
            if msg == WM_WTSSESSION_CHANGE
                || (msg == WM_POWERBROADCAST
                    && matches!(
                        wp as u32,
                        PBT_APMSUSPEND | PBT_APMRESUMEAUTOMATIC | PBT_APMRESUMESUSPEND
                    ))
            {
                let mut a = app.borrow_mut();
                a.finish_win(hwnd);
                a.keyboard.clear();
            }
            let _ = save(hwnd, app);
            return 1;
        }
        WM_QUERYENDSESSION | WM_ENDSESSION => {
            app.borrow_mut().finish_win(hwnd);
            let _ = save(hwnd, app);
            return 1;
        }
        OPEN => command(hwnd, app, tray::HEAT),
        tray::CALLBACK => {
            let event = lp as u16 as u32;
            match event {
                WM_LBUTTONUP if lp >> 16 == 1 => {}
                WM_LBUTTONUP | NIN_SELECT | KEY_SELECT => command(hwnd, app, tray::HEAT),
                WM_RBUTTONUP if lp >> 16 == 1 => {}
                WM_RBUTTONUP | WM_CONTEXTMENU => {
                    let mut p = POINT::default();
                    if lp >> 16 == 1 {
                        p.x = wp as i16 as i32;
                        p.y = (wp >> 16) as i16 as i32;
                    } else {
                        GetCursorPos(&mut p);
                    }
                    app.borrow_mut().date();
                    tray::menu(hwnd, app, p);
                }
                WM_MOUSEMOVE => {
                    let dirty = {
                        let mut a = app.borrow_mut();
                        a.date();
                        a.tip_changed
                    };
                    if dirty {
                        update_icon(hwnd, app, NIM_MODIFY);
                    }
                }
                _ => {}
            }
        }
        REPAINT => {
            let result = app.borrow_mut().paint(hwnd);
            if let Err(e) = result {
                hide(hwnd, app);
                error(&lang::with_err(lang::Str::ErrPaint, &e));
            }
        }
        WM_PRINTCLIENT if wp != 0 => {
            let _ = app.borrow_mut().paint(hwnd);
            if let Some(canvas) = app.borrow().canvas.as_ref() {
                canvas.blit(wp as HDC);
            }
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            BeginPaint(hwnd, &mut ps);
            EndPaint(hwnd, &ps);
            let result = app.borrow_mut().paint(hwnd);
            if let Err(e) = result {
                hide(hwnd, app);
                error(&lang::with_err(lang::Str::ErrPaint, &e));
            }
        }
        WM_MOUSEWHEEL => {
            let delta = (wp as i32 >> 16) as f32 / 120.;
            let mut p = POINT {
                x: lp as i16 as i32,
                y: (lp >> 16) as i16 as i32,
            };
            ScreenToClient(hwnd, &mut p);
            let changed = {
                let mut a = app.borrow_mut();
                let scale = a.scale;
                a.scroll(p.x as f32 / scale, p.y as f32 / scale, delta)
            };
            if changed {
                refresh(hwnd);
            }
        }
        WM_NCHITTEST => {
            let mut p = POINT {
                x: lp as i16 as i32,
                y: (lp >> 16) as i16 as i32,
            };
            ScreenToClient(hwnd, &mut p);
            let a = app.borrow();
            let (w, h) = a.view.page.size();
            let scale = a.scale;
            if !view::contains(p.x as f32 / scale, p.y as f32 / scale, (w, h)) {
                return HTTRANSPARENT as LRESULT;
            }
            return DefWindowProcW(hwnd, msg, wp, lp);
        }
        WM_MOUSEMOVE => {
            let scale = app.borrow().scale;
            let y = (lp >> 16) as i16 as f32 / scale;
            if app.borrow().view.scroll_grab.is_some() {
                if app.borrow_mut().view.scroll_to_y(y) {
                    refresh(hwnd);
                }
                SetCursor(LoadCursorW(null_mut(), IDC_SIZENS));
                return 0;
            }
            let hit = app.borrow().hit(lp);
            if app.borrow().view.hover != hit {
                app.borrow_mut().view.hover = hit;
                TrackMouseEvent(&mut TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                });
                refresh(hwnd);
            }
            let cursor = match hit {
                Hit::None | Hit::Key(_) | Hit::Drag => IDC_ARROW,
                Hit::Bar(_) => IDC_CROSS,
                Hit::RankScroll => IDC_SIZENS,
                _ => IDC_HAND,
            };
            SetCursor(LoadCursorW(null_mut(), cursor));
        }
        WM_MOUSELEAVE => {
            app.borrow_mut().view.hover = Hit::None;
            refresh(hwnd);
        }
        WM_LBUTTONDOWN => {
            let hit = app.borrow().hit(lp);
            match hit {
                Hit::Close => hide(hwnd, app),
                Hit::Minimize => {
                    ShowWindow(hwnd, SW_MINIMIZE);
                }
                Hit::Drag => {
                    ReleaseCapture();
                    SendMessageW(
                        hwnd,
                        WM_NCLBUTTONDOWN,
                        HTCAPTION as usize,
                        GetMessagePos() as isize,
                    );
                }
                Hit::Period(all) => {
                    app.borrow_mut().view.all = all;
                    refresh(hwnd);
                }
                Hit::RankScroll => {
                    let scale = app.borrow().scale;
                    let y = (lp >> 16) as i16 as f32 / scale;
                    let grab = {
                        let v = &app.borrow().view;
                        v.rank_scrollbar().map(|(_, _, thumb_y, thumb_h)| {
                            if (thumb_y..thumb_y + thumb_h).contains(&y) {
                                y - thumb_y
                            } else {
                                thumb_h / 2.
                            }
                        })
                    };
                    let mut a = app.borrow_mut();
                    a.view.scroll_grab = grab;
                    a.view.hover = Hit::RankScroll;
                    drop(a);
                    SetCapture(hwnd);
                    let mut a = app.borrow_mut();
                    a.view.scroll_to_y(y);
                    refresh(hwnd);
                }
                Hit::Date => {
                    let mut a = app.borrow_mut();
                    a.view.date_open = !a.view.date_open;
                    a.view.date_scroll = 0.;
                    a.view.hover = Hit::None;
                    refresh(hwnd);
                }
                Hit::DateItem(slot) => {
                    let idx = {
                        let a = app.borrow();
                        let total = a.view.chart.dates.len();
                        let visible = view::DATE_VISIBLE.min(total);
                        let start = (a.view.date_scroll.round() as usize)
                            .min(total.saturating_sub(visible));
                        total.checked_sub(1 + start + slot)
                    };
                    let mut a = app.borrow_mut();
                    if let Some(i) = idx {
                        a.select_day(i);
                    }
                    a.view.date_open = false;
                    a.view.hover = Hit::None;
                    refresh(hwnd);
                }
                Hit::Day(i) => {
                    app.borrow_mut().select_day(i);
                    refresh(hwnd);
                }
                Hit::Today => {
                    app.borrow_mut().show_today();
                    refresh(hwnd);
                }
                Hit::OpenMonth => open_month(hwnd, app),
                Hit::Step(step) => {
                    let mut a = app.borrow_mut();
                    a.view.chart.step = step;
                    a.view.hover = hit;
                    refresh(hwnd);
                }
                _ => {}
            }
        }
        WM_LBUTTONUP => {
            if app.borrow().view.scroll_grab.is_some() {
                app.borrow_mut().view.scroll_grab = None;
                ReleaseCapture();
                refresh(hwnd);
            }
        }
        WM_KEYDOWN => match wp as u16 {
            VK_ESCAPE => {
                let mut a = app.borrow_mut();
                if a.view.date_open {
                    a.view.date_open = false;
                    a.view.hover = Hit::None;
                    refresh(hwnd);
                } else {
                    drop(a);
                    ShowWindow(hwnd, SW_MINIMIZE);
                }
            }
            VK_RETURN if app.borrow().view.page == Page::Activity => {
                let mut a = app.borrow_mut();
                a.view.date_open = !a.view.date_open;
                a.view.date_scroll = 0.;
                a.view.hover = Hit::None;
                refresh(hwnd);
            }
            VK_LEFT | VK_RIGHT | VK_TAB if app.borrow().view.page == Page::Activity => {
                let mut a = app.borrow_mut();
                let hover = a.view.hover;
                a.view.hover = a.view.chart.key(wp as u16, hover);
                refresh(hwnd);
            }
            VK_LEFT | VK_RIGHT | VK_TAB => {
                let all = if wp as u16 == VK_TAB {
                    !app.borrow().view.all
                } else {
                    wp as u16 == VK_RIGHT
                };
                app.borrow_mut().view.all = all;
                refresh(hwnd);
            }
            _ => return DefWindowProcW(hwnd, msg, wp, lp),
        },
        WM_CLOSE => hide(hwnd, app),
        _ if msg != 0 && msg == app.borrow().taskbar => {
            update_icon(hwnd, app, NIM_ADD);
        }
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    0
}

fn run() -> io::Result<()> {
    let dir = PathBuf::from(
        std::env::var_os("LOCALAPPDATA")
            .ok_or_else(|| io::Error::other(lang::t(lang::Str::ErrNoLocalData).to_owned()))?,
    )
    .join("KeyCounter");
    fs::create_dir_all(&dir)?;
    lang::load(&dir);
    let _lock = match fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .share_mode(0)
        .open(dir.join("instance.lock"))
    {
        Ok(file) => file,
        Err(e) if e.raw_os_error() == Some(ERROR_SHARING_VIOLATION as i32) => {
            unsafe {
                let hwnd = FindWindowW(CLASS, null());
                if !hwnd.is_null() {
                    PostMessageW(hwnd, OPEN, 0, 0);
                }
            }
            return Ok(());
        }
        Err(e) => return Err(e),
    };
    let path = dir.join("statistics.json");
    let data = Data::load(&path).map_err(|e| {
        io::Error::other(lang::read_data_err(&path.display().to_string(), &e))
    })?;
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let app = RefCell::new(App {
            path,
            data,
            activity: Activity::default(),
            keyboard: Keyboard::default(),
            released_win: None,
            local_day: (0, 0, 0),
            dirty: false,
            tip_changed: false,
            redraw: false,
            view: View::default(),
            scale: 1.,
            canvas: None,
            menu: tray::Menu::default(),
            taskbar: RegisterWindowMessageW(w!("TaskbarCreated")),
        });
        app.borrow_mut().date();
        let class = WNDCLASSW {
            lpszClassName: CLASS,
            hInstance: GetModuleHandleW(null()),
            lpfnWndProc: Some(window_proc),
            hIcon: tray::icon(false, 0),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            return Err(io::Error::last_os_error());
        }
        let hwnd = CreateWindowExW(
            WS_EX_APPWINDOW | WS_EX_LAYERED,
            CLASS,
            w!("Key Counter"),
            WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            class.hInstance,
            null(),
        );
        if hwnd.is_null() {
            return Err(io::Error::last_os_error());
        }
        if SetTimer(hwnd, SAVE, 30000, None) == 0 {
            return Err(io::Error::last_os_error());
        }
        listen(hwnd, true)?;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, (&app as *const RefCell<App>) as isize);
        let popup = tray::create_menu(hwnd, &app);
        app.borrow_mut().menu.hwnd = popup;
        WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION);
        update_icon(hwnd, &app, NIM_ADD);
        command(hwnd, &app, tray::HEAT);
        let mut msg = MSG::default();
        let result = loop {
            match GetMessageW(&mut msg, null_mut(), 0, 0) {
                -1 => break Err(io::Error::last_os_error()),
                0 => break Ok(()),
                _ => {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
        };
        let _ = listen(hwnd, false);
        WTSUnRegisterSessionNotification(hwnd);
        tray::notify(tray::info(hwnd, &app.borrow()), NIM_DELETE);
        if !popup.is_null() {
            DestroyWindow(popup);
        }
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        DestroyWindow(hwnd);
        result
    }
}

fn main() {
    if let Err(e) = run() {
        error(&lang::runtime_err(&e));
    }
}
