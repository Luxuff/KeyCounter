mod popup;
use crate::{view::number, App};
pub use popup::{create_menu, menu, pause_label, row_label, Menu, ROWS, SIZE};
use std::{
    io,
    os::windows::ffi::OsStrExt,
    ptr::{null, null_mut},
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        System::{LibraryLoader::GetModuleHandleW, Registry::*},
        UI::{Shell::*, WindowsAndMessaging::*},
    },
};

pub const CALLBACK: u32 = WM_APP + 1;
pub const HEAT: i32 = 1;
pub const TODAY: i32 = 2;
pub const ALL: i32 = 3;
pub const PAUSE: i32 = 4;
pub const STARTUP: i32 = 5;
pub const EXIT: i32 = 6;
pub const ACTIVITY: i32 = 7;
pub const LANG: i32 = 8;
const RUN: *const u16 = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const NAME: *const u16 = w!("KeyCounter");

fn enabled() -> bool {
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN,
            NAME,
            RRF_RT_REG_SZ,
            null_mut(),
            null_mut(),
            null_mut(),
        ) == ERROR_SUCCESS
    }
}

pub fn toggle_startup() -> io::Result<()> {
    let result = if enabled() {
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NAME) }
    } else {
        let mut path = vec![b'"' as u16];
        path.extend(std::env::current_exe()?.as_os_str().encode_wide());
        path.extend([b'"' as u16, 0]);
        if path.len() > 260 {
            return Err(io::Error::other(
                crate::lang::t(crate::lang::Str::ErrPathTooLong).to_owned(),
            ));
        }
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                RUN,
                NAME,
                REG_SZ,
                path.as_ptr().cast(),
                (path.len() * 2) as u32,
            )
        }
    };
    if result != ERROR_SUCCESS {
        return Err(io::Error::from_raw_os_error(result as i32));
    }
    Ok(())
}

pub fn icon(paused: bool, size: i32) -> HICON {
    unsafe {
        LoadImageW(
            GetModuleHandleW(null()),
            if paused { 2 as _ } else { 1 as _ },
            IMAGE_ICON,
            size,
            size,
            LR_SHARED | LR_DEFAULTSIZE,
        )
    }
}

pub fn info(hwnd: HWND, app: &App) -> NOTIFYICONDATAW {
    use crate::lang::{self, t, Str};
    let state = if app.view.save_error {
        t(Str::Saving)
    } else if app.view.paused {
        t(Str::Paused)
    } else {
        t(Str::Counting)
    };
    let today = lang::today_count(&number(app.data.today.presses()));
    let all = lang::all_count(&number(app.data.total.presses()));
    let tip = lang::tip(state, &today, &all);
    let mut info = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP,
        uCallbackMessage: CALLBACK,
        hIcon: icon(app.view.paused, unsafe { GetSystemMetrics(SM_CXSMICON) }),
        ..Default::default()
    };
    for (dst, c) in info.szTip.iter_mut().zip(tip.encode_utf16()) {
        *dst = c;
    }
    info
}

pub fn notify(mut info: NOTIFYICONDATAW, message: u32) -> bool {
    unsafe {
        if Shell_NotifyIconW(message, &info) == 0 {
            return false;
        }
        if message == NIM_ADD {
            info.Anonymous.uVersion = NOTIFYICON_VERSION_4;
            Shell_NotifyIconW(NIM_SETVERSION, &info);
        }
    }
    true
}

fn system_menu(hwnd: HWND, point: POINT, count: u64, paused: bool) -> i32 {
    use crate::lang::{self, t, Str};
    unsafe {
        let menu = CreatePopupMenu();
        let rank = CreatePopupMenu();
        let today = lang::today_count(&number(count));
        let label: Vec<_> = format!("Key Counter     {}\0", today)
            .encode_utf16()
            .collect();
        AppendMenuW(menu, MF_DISABLED | MF_GRAYED, 0, label.as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain([0]).collect() };
        let heat = wide(t(Str::SysHeat));
        let today_l = wide(t(Str::SysToday));
        let all_l = wide(t(Str::SysAll));
        let rank_l = wide(t(Str::SysRank));
        let activity_l = wide(t(Str::SysActivity));
        let pause_l = wide(t(if paused { Str::SysResume } else { Str::SysPause }));
        let startup_l = wide(t(Str::SysStartup));
        let lang_l = wide(t(Str::SysLanguage));
        let exit_l = wide(t(Str::SysQuit));
        AppendMenuW(menu, MF_STRING, HEAT as _, heat.as_ptr());
        AppendMenuW(rank, MF_STRING, TODAY as _, today_l.as_ptr());
        AppendMenuW(rank, MF_STRING, ALL as _, all_l.as_ptr());
        AppendMenuW(menu, MF_POPUP, rank as _, rank_l.as_ptr());
        AppendMenuW(menu, MF_STRING, ACTIVITY as _, activity_l.as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        AppendMenuW(menu, MF_STRING, PAUSE as _, pause_l.as_ptr());
        AppendMenuW(
            menu,
            if enabled() { MF_CHECKED } else { MF_STRING },
            STARTUP as _,
            startup_l.as_ptr(),
        );
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        AppendMenuW(menu, MF_STRING, LANG as _, lang_l.as_ptr());
        AppendMenuW(menu, MF_STRING, EXIT as _, exit_l.as_ptr());
        SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN | TPM_RIGHTALIGN,
            point.x,
            point.y,
            0,
            hwnd,
            null(),
        );
        DestroyMenu(menu);
        PostMessageW(hwnd, WM_NULL, 0, 0);
        cmd
    }
}
