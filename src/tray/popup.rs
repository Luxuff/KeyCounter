use super::*;
use crate::{command, layout, refresh, view, view::Canvas, REPAINT};
use std::cell::RefCell;
use windows_sys::Win32::{
    Graphics::Gdi::*,
    UI::{Accessibility::*, Controls::WM_MOUSELEAVE, Input::KeyboardAndMouse::*},
};

pub const SIZE: (f32, f32) = (288., 430.);
pub const ROWS: [(i32, f32, &str, &str, u8); 8] = [
    (HEAT, 80., "键盘热力图", "\u{e765}", b'H'),
    (ACTIVITY, 120., "活跃时段", "\u{e9d9}", b'T'),
    (TODAY, 160., "今日排行榜", "\u{e787}", b'D'),
    (ALL, 200., "累计排行榜", "\u{e9d5}", b'A'),
    (PAUSE, 250., "暂停统计", "\u{e769}", b'P'),
    (STARTUP, 290., "开机自启动", "\u{e945}", b'S'),
    (LANG, 330., "语言 / Language", "\u{e774}", b'L'),
    (EXIT, 380., "退出", "\u{e7e8}", b'X'),
];

/// Localized label for a menu row (the static `&str` in ROWS is the Chinese
/// fallback and is only used by tests).
pub fn row_label(cmd: i32) -> &'static str {
    use crate::lang::{t, Str};
    match cmd {
        HEAT => t(Str::MenuHeat),
        ACTIVITY => t(Str::MenuActivity),
        TODAY => t(Str::MenuTodayRank),
        ALL => t(Str::MenuAllRank),
        PAUSE => t(Str::MenuPause),
        STARTUP => t(Str::MenuStartup),
        LANG => t(Str::MenuLanguage),
        EXIT => t(Str::MenuQuit),
        _ => "",
    }
}

pub fn pause_label(paused: bool) -> &'static str {
    use crate::lang::{t, Str};
    t(if paused { Str::MenuResume } else { Str::MenuPause })
}

#[derive(Default)]
pub struct Menu {
    pub hwnd: HWND,
    main: HWND,
    pub scale: f32,
    pub selected: Option<usize>,
    pub startup: bool,
    canvas: Option<Canvas>,
}

impl Menu {
    fn hit(&self, lp: LPARAM) -> Option<usize> {
        let x = lp as i16 as f32 / self.scale;
        let y = (lp >> 16) as i16 as f32 / self.scale;
        ROWS.iter().position(|&(_, top, ..)| {
            (9. ..SIZE.0 - 9.).contains(&x) && (top..top + 40.).contains(&y)
        })
    }
}

pub fn create_menu(main: HWND, app: &RefCell<App>) -> HWND {
    unsafe {
        let class = WNDCLASSW {
            lpszClassName: w!("KeyCounter.Menu.1"),
            hInstance: GetModuleHandleW(null()),
            lpfnWndProc: Some(menu_proc),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            return null_mut();
        }
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_LAYERED,
            class.lpszClassName,
            w!("Key Counter"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            class.hInstance,
            null(),
        );
        if !hwnd.is_null() {
            app.borrow_mut().menu.main = main;
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, (app as *const RefCell<App>) as isize);
        }
        hwnd
    }
}

fn accessible_menu() -> bool {
    let mut hc = HIGHCONTRASTW {
        cbSize: size_of::<HIGHCONTRASTW>() as u32,
        ..Default::default()
    };
    let mut reader = 0i32;
    unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            hc.cbSize,
            (&mut hc as *mut HIGHCONTRASTW).cast(),
            0,
        );
        SystemParametersInfoW(SPI_GETSCREENREADER, 0, (&mut reader as *mut i32).cast(), 0);
    }
    reader != 0 || hc.dwFlags & HCF_HIGHCONTRASTON != 0
}

pub fn menu(main: HWND, app: &RefCell<App>, mut point: POINT) {
    unsafe {
        if point.x == -1 && point.y == -1 {
            GetCursorPos(&mut point);
        }
        let hwnd = app.borrow().menu.hwnd;
        if hwnd.is_null() || accessible_menu() || !show(hwnd, app, point) {
            let (count, paused) = {
                let a = app.borrow();
                (a.data.today.presses(), a.view.paused)
            };
            let cmd = system_menu(main, point, count, paused);
            command(main, app, cmd);
        }
    }
}

unsafe fn show(hwnd: HWND, app: &RefCell<App>, p: POINT) -> bool {
    let (work, scale, w, h) = layout(p, SIZE);
    let gap = (8. * scale).round() as i32;
    let x = (p.x - w + 24).clamp(work.left + gap, (work.right - w - gap).max(work.left + gap));
    let y = if p.y - h - gap >= work.top {
        p.y - h - gap
    } else {
        p.y + gap
    };
    let y = y.clamp(work.top + gap, (work.bottom - h - gap).max(work.top + gap));
    {
        let m = &mut app.borrow_mut().menu;
        m.scale = scale;
        m.startup = enabled();
        m.selected = None;
        m.canvas = Canvas::new().ok();
        if m.canvas.is_none() {
            return false;
        }
    }
    SetWindowPos(hwnd, HWND_TOPMOST, x, y, w, h, SWP_SHOWWINDOW);
    SetForegroundWindow(hwnd);
    SetFocus(hwnd);
    refresh(hwnd);
    true
}

unsafe fn paint_menu(hwnd: HWND, app: &RefCell<App>) {
    let result = {
        let mut a = app.borrow_mut();
        let mut canvas = a.menu.canvas.take();
        let result = canvas.as_mut().map(|c| c.menu(hwnd, &a));
        a.menu.canvas = canvas;
        result
    };
    if let Some(Err(_)) = result {
        dismiss(hwnd, app, None);
    }
}

unsafe fn dismiss(hwnd: HWND, app: &RefCell<App>, item: Option<usize>) {
    ShowWindow(hwnd, SW_HIDE);
    let main = app.borrow().menu.main;
    app.borrow_mut().menu.canvas = None;
    if let Some(i) = item {
        command(main, app, ROWS[i].0);
    }
}

unsafe extern "system" fn menu_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const RefCell<App>;
    let Some(app) = ptr.as_ref() else {
        return DefWindowProcW(hwnd, msg, wp, lp);
    };
    match msg {
        REPAINT | WM_PAINT => {
            if msg == WM_PAINT {
                let mut ps = PAINTSTRUCT::default();
                BeginPaint(hwnd, &mut ps);
                EndPaint(hwnd, &ps);
            }
            paint_menu(hwnd, app);
        }
        WM_PRINTCLIENT if wp != 0 => {
            paint_menu(hwnd, app);
            if let Some(canvas) = app.borrow().menu.canvas.as_ref() {
                canvas.blit(wp as HDC);
            }
        }
        WM_NCHITTEST => {
            let mut p = POINT {
                x: lp as i16 as i32,
                y: (lp >> 16) as i16 as i32,
            };
            ScreenToClient(hwnd, &mut p);
            let scale = app.borrow().menu.scale;
            if !view::contains(p.x as f32 / scale, p.y as f32 / scale, SIZE) {
                return HTTRANSPARENT as LRESULT;
            }
            return DefWindowProcW(hwnd, msg, wp, lp);
        }
        WM_ACTIVATE if wp as u16 as u32 == WA_INACTIVE && IsWindowVisible(hwnd) != 0 => {
            dismiss(hwnd, app, None)
        }
        WM_CLOSE | WM_CANCELMODE => dismiss(hwnd, app, None),
        WM_MOUSEMOVE | WM_MOUSELEAVE => {
            let item = if msg == WM_MOUSEMOVE {
                app.borrow().menu.hit(lp)
            } else {
                None
            };
            if item != app.borrow().menu.selected {
                app.borrow_mut().menu.selected = item;
                TrackMouseEvent(&mut TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                });
                refresh(hwnd);
            }
            SetCursor(LoadCursorW(
                null_mut(),
                if item.is_some() { IDC_HAND } else { IDC_ARROW },
            ));
        }
        WM_LBUTTONUP | WM_RBUTTONUP if IsWindowVisible(hwnd) != 0 => {
            let item = app.borrow().menu.hit(lp);
            if item.is_some() {
                dismiss(hwnd, app, item);
            }
        }
        WM_KEYDOWN if IsWindowVisible(hwnd) != 0 => {
            let selected = app.borrow().menu.selected;
            match wp as u16 {
                VK_ESCAPE => dismiss(hwnd, app, None),
                VK_UP | VK_DOWN | VK_TAB => {
                    let len = ROWS.len();
                    let next = if wp as u16 == VK_UP {
                        (selected.unwrap_or(0) + len - 1) % len
                    } else {
                        (selected.unwrap_or(len - 1) + 1) % len
                    };
                    app.borrow_mut().menu.selected = Some(next);
                    refresh(hwnd);
                }
                VK_RETURN | VK_SPACE => dismiss(hwnd, app, selected.or(Some(0))),
                _ => {
                    if let Some(i) = ROWS.iter().position(|r| r.4 as usize == wp) {
                        dismiss(hwnd, app, Some(i));
                    }
                }
            }
        }
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn menu_hits_follow_dpi_and_ignore_separators() {
        for scale in [1., 1.25, 1.5, 2.] {
            let m = Menu {
                scale,
                ..Default::default()
            };
            let hit = |x: f32, y: f32| m.hit((x * scale) as isize | (((y * scale) as isize) << 16));
            for (i, &(_, top, ..)) in ROWS.iter().enumerate() {
                assert_eq!(hit(40., top + 20.), Some(i));
                assert_eq!(hit(255., top + 20.), Some(i));
            }
            for y in [35., 70., 245., 375., 426.] {
                assert_eq!(hit(80., y), None);
            }
            assert_eq!(hit(2., 360.), None);
        }
    }
}
