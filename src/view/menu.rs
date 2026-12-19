use super::*;
use crate::{
    lang::{self, t, Str},
    tray::{self, row_label, ROWS, SIZE},
    App,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_TEXT_ALIGNMENT_CENTER as CENTER, DWRITE_TEXT_ALIGNMENT_LEADING as LEFT,
};

impl Canvas {
    pub fn menu(&mut self, hwnd: HWND, a: &App) -> Result<()> {
        let menu = &a.menu;
        let scale = menu.scale;
        let dc = unsafe { self.surface.resize(scale, SIZE) };
        self.begin(dc, scale, SIZE)?;
        self.fill(rect(0., 0., SIZE.0, 71.), RADIUS, 0x151e2a);
        self.fill(rect(0., RADIUS, SIZE.0, 71. - RADIUS), 0., 0x151e2a);
        self.text(
            "Key Counter",
            rect(67., 11., 135., 25.),
            16,
            true,
            TEXT,
            LEFT,
        );
        self.text(
            &lang::today_count(&number(a.data.today.presses())),
            rect(67., 35., 201., 23.),
            12,
            false,
            DIM,
            LEFT,
        );
        let (state, color, bg) = if a.view.save_error {
            (t(Str::Saving), 0xff958c, 0x412b32)
        } else if a.view.paused {
            (t(Str::Paused), 0xffca78, 0x403324)
        } else {
            (t(Str::Counting), MINT, 0x1b3936)
        };
        self.fill(rect(198., 22., 72., 26.), 13., bg);
        self.fill(rect(207., 32., 6., 6.), 3., color);
        self.text(state, rect(215., 22., 52., 26.), 12, false, color, CENTER);
        for y in [70., 245., 375.] {
            self.fill(rect(18., y, SIZE.0 - 36., 1.), 0., LINE);
        }
        for (i, &(cmd, y, _, glyph, key)) in ROWS.iter().enumerate() {
            let active = menu.selected == Some(i);
            let exit = cmd == tray::EXIT;
            let glyph = if cmd == tray::PAUSE && a.view.paused {
                "\u{e768}"
            } else {
                glyph
            };
            let label = if cmd == tray::PAUSE {
                tray::pause_label(a.view.paused)
            } else {
                row_label(cmd)
            };
            if active {
                self.fill(
                    rect(9., y + 1., SIZE.0 - 18., 38.),
                    9.,
                    if exit { 0x432830 } else { 0x1d3738 },
                );
            }
            let fg = if exit {
                0xff958c
            } else if active {
                MINT
            } else {
                TEXT
            };
            self.text(
                glyph,
                rect(18., y, 30., 40.),
                17,
                false,
                if active || exit { fg } else { 0xabbcd0 },
                CENTER,
            );
            self.text(label, rect(57., y, 162., 40.), 14, false, fg, LEFT);
            if cmd == tray::STARTUP {
                let on = menu.startup;
                self.fill(
                    rect(230., y + 11., 34., 18.),
                    9.,
                    if on { MINT } else { 0x425266 },
                );
                self.fill(
                    rect(if on { 249. } else { 233. }, y + 14., 12., 12.),
                    6.,
                    if on { DARK } else { TEXT },
                );
            } else {
                self.text(
                    &(key as char).to_string(),
                    rect(236., y, 25., 40.),
                    12,
                    false,
                    if active { fg } else { 0x8799af },
                    CENTER,
                );
            }
        }
        self.end(dc, hwnd, scale, SIZE, (17., 15., 40.))
    }
}
