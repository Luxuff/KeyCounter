mod activity;
mod menu;
use crate::{
    keys::{Key, KEYS},
    lang,
    stats::Stats,
    surface::Surface,
};
pub use activity::Chart;
use std::collections::HashMap;
use windows_sys::Win32::Foundation::HWND;
use windows::{
    core::{w, Result},
    Win32::{
        Foundation::RECT,
        Graphics::{
            Direct2D::{Common::*, *},
            DirectWrite::*,
            Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM,
            Gdi::HDC,
        },
    },
};

const BG: u32 = 0x111720;
const TEXT: u32 = 0xedf3fa;
const DIM: u32 = 0xa0afc1;
const LINE: u32 = 0x293442;
const MINT: u32 = 0x61e7b9;
const DARK: u32 = 0x101b22;
const STOPS: [u32; 6] = [0x47b7c8, 0x44cb9a, 0x95db68, 0xf6d65c, 0xff9955, 0xff6059];
const PITCH: f32 = 48.;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Heat,
    Rank,
    Activity,
}

impl Page {
    pub fn size(self) -> (f32, f32) {
        match self {
            Self::Heat => (1152., 534.),
            Self::Rank => (496., 644.),
            Self::Activity => (1080., 684.),
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Hit {
    #[default]
    None,
    Drag,
    Minimize,
    Close,
    Period(bool),
    Key(usize),
    Date,
    Day(usize),
    Step(usize),
    Bar(usize),
    OpenMonth,
    Today,
    DateItem(usize),
    RankScroll,
}

#[derive(Default)]
pub struct View {
    pub page: Page,
    pub all: bool,
    pub hover: Hit,
    pub paused: bool,
    pub save_error: bool,
    pub chart: Chart,
    /// Scroll offset (in logical rows) for the ranking view.
    pub rank_scroll: f32,
    /// Number of ranking rows available (refreshed on each render).
    pub rank_rows: usize,
    /// Whether the date picker dropdown is expanded.
    pub date_open: bool,
    /// Scroll offset (in logical rows) for the date picker dropdown.
    pub date_scroll: f32,
    /// Grab offset while dragging the rank scrollbar (None = not dragging).
    pub scroll_grab: Option<f32>,
}

const RANK_ROW_H: f32 = 45.;
const RANK_TOP: f32 = 179.;
const RANK_VISIBLE: usize = 9;

impl View {
    /// Scroll the active list. Returns true when the offset changed.
    pub fn scroll(&mut self, _x: f32, _y: f32, delta: f32) -> bool {
        if self.page == Page::Activity && self.date_open {
            let max = self.chart.dates.len().saturating_sub(DATE_VISIBLE).max(0) as f32;
            let next = (self.date_scroll - delta * 2.).clamp(0., max);
            if (next - self.date_scroll).abs() > 0.001 {
                self.date_scroll = next;
                return true;
            }
            return false;
        }
        if self.page == Page::Rank {
            let max = (self.rank_rows.saturating_sub(RANK_VISIBLE) as f32).max(0.);
            let next = (self.rank_scroll - delta * 2.).clamp(0., max);
            if (next - self.rank_scroll).abs() > 0.001 {
                self.rank_scroll = next;
                return true;
            }
        }
        false
    }

    /// Geometry of the rank scrollbar: (track top, track height, thumb top, thumb height).
    /// Returns None when there is nothing to scroll.
    pub fn rank_scrollbar(&self) -> Option<(f32, f32, f32, f32)> {
        if self.page != Page::Rank || self.rank_rows <= RANK_VISIBLE {
            return None;
        }
        let total = self.rank_rows;
        let track_top = RANK_TOP;
        let track_h = RANK_VISIBLE as f32 * RANK_ROW_H - 6.;
        let thumb_h = (track_h * RANK_VISIBLE as f32 / total as f32).max(20.);
        let max = (total - RANK_VISIBLE) as f32;
        let thumb_y = track_top + (track_h - thumb_h) * self.rank_scroll / max;
        Some((track_top, track_h, thumb_y, thumb_h))
    }

    /// Convert a logical y on the rank scrollbar track into a scroll offset.
    pub fn scroll_to_y(&mut self, y: f32) -> bool {
        let Some((track_top, track_h, _, thumb_h)) = self.rank_scrollbar() else {
            return false;
        };
        let travel = track_h - thumb_h;
        let max = (self.rank_rows - RANK_VISIBLE) as f32;
        let thumb_y = (y - track_top - self.scroll_grab.unwrap_or(thumb_h / 2.))
            .clamp(0., travel);
        let next = (thumb_y / travel * max).clamp(0., max);
        if (next - self.rank_scroll).abs() > 0.001 {
            self.rank_scroll = next;
            return true;
        }
        false
    }
}

pub(super) const DATE_VISIBLE: usize = 8;

fn rect(x: f32, y: f32, w: f32, h: f32) -> D2D_RECT_F {
    D2D_RECT_F {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    }
}
fn bounds(k: &Key) -> D2D_RECT_F {
    rect(
        32. + k.x * PITCH,
        148. + k.y * PITCH,
        k.w * PITCH - 5.,
        k.h * PITCH - 5.,
    )
}

impl View {
    pub fn hit(&self, x: f32, y: f32) -> Hit {
        let (w, _) = self.page.size();
        if y < 55. {
            return if x >= w - 52. {
                Hit::Close
            } else if x >= w - 96. {
                Hit::Minimize
            } else {
                Hit::Drag
            };
        }
        if self.page == Page::Activity {
            return self.chart.hit(x, y, self.date_open, self.date_scroll);
        }
        if self.page == Page::Rank {
            if let Some((track_top, track_h, _, _)) = self.rank_scrollbar() {
                if (472. ..486.).contains(&x) && (track_top..track_top + track_h).contains(&y) {
                    return Hit::RankScroll;
                }
            }
        }
        if (78. ..118.).contains(&y) && (w - 188. ..w - 32.).contains(&x) {
            return Hit::Period(x >= w - 110.);
        }
        if self.page == Page::Heat {
            for (i, k) in KEYS.iter().enumerate() {
                let r = bounds(k);
                if (r.left..r.right).contains(&x) && (r.top..r.bottom).contains(&y) {
                    return Hit::Key(i);
                }
            }
        }
        Hit::None
    }
}

pub fn number(n: u64) -> String {
    let mut s = n.to_string();
    for i in (1..s.len()).rev().skip(2).step_by(3) {
        s.insert(i, ',');
    }
    s
}

fn rgb(c: u32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: (c >> 16) as f32 / 255.,
        g: ((c >> 8) & 255) as f32 / 255.,
        b: (c & 255) as f32 / 255.,
        a: 1.,
    }
}

const RADIUS: f32 = 16.;

/// Hit test against the antialiased rounded silhouette drawn into the surface.
pub fn contains(x: f32, y: f32, (w, h): (f32, f32)) -> bool {
    if x < 0. || y < 0. || x > w || y > h {
        return false;
    }
    let (cx, cy) = (x.clamp(RADIUS, w - RADIUS), y.clamp(RADIUS, h - RADIUS));
    (x - cx).powi(2) + (y - cy).powi(2) <= RADIUS * RADIUS
}

fn gradient(t: f32) -> u32 {
    let p = t.clamp(0., 1.) * (STOPS.len() - 1) as f32;
    let i = (p as usize).min(STOPS.len() - 2);
    let blend = |shift: u32| {
        let a = ((STOPS[i] >> shift) & 255) as f32;
        let b = ((STOPS[i + 1] >> shift) & 255) as f32;
        ((a + (b - a) * (p - i as f32)).round() as u32) << shift
    };
    blend(16) | blend(8) | blend(0)
}

pub struct Canvas {
    surface: Surface,
    dc: ID2D1DCRenderTarget,
    brush: ID2D1SolidColorBrush,
    bars: ID2D1LinearGradientBrush,
    write: IDWriteFactory,
    formats: HashMap<(u8, bool, bool), IDWriteTextFormat>,
}

impl Canvas {
    pub fn new() -> Result<Self> {
        unsafe {
            let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let dc = factory.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                ..Default::default()
            })?;
            let brush = dc.CreateSolidColorBrush(&rgb(TEXT), None)?;
            let stops = dc.CreateGradientStopCollection(
                &[
                    D2D1_GRADIENT_STOP {
                        position: 0.,
                        color: rgb(0x64eabb),
                    },
                    D2D1_GRADIENT_STOP {
                        position: 1.,
                        color: rgb(0x2b9d8d),
                    },
                ],
                D2D1_GAMMA_2_2,
                D2D1_EXTEND_MODE_CLAMP,
            )?;
            let mut points = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES::default();
            points.endPoint.Y = activity::BASE;
            let bars = dc.CreateLinearGradientBrush(&points, None, &stops)?;
            let write = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            Ok(Self {
                surface: Surface::default(),
                dc,
                brush,
                bars,
                write,
                formats: HashMap::new(),
            })
        }
    }

    pub fn render(
        &mut self,
        hwnd: HWND,
        scale: f32,
        v: &View,
        stats: &Stats,
    ) -> Result<()> {
        let hdc = unsafe { self.surface.resize(scale, v.page.size()) };
        self.begin(hdc, scale, v.page.size())?;
        self.header(v, stats);
        match v.page {
            Page::Heat => self.heat(v, stats),
            Page::Rank => self.rank(v, stats),
            Page::Activity => {
                self.activity(v);
                if v.date_open {
                    self.date_dropdown(v);
                }
            }
        }
        self.end(hdc, hwnd, scale, v.page.size(), (27., 11., 32.))
    }

    fn begin(
        &self,
        hdc: windows_sys::Win32::Graphics::Gdi::HDC,
        scale: f32,
        (w, h): (f32, f32),
    ) -> Result<()> {
        unsafe {
            self.dc.BindDC(
                HDC(hdc),
                &RECT {
                    left: 0,
                    top: 0,
                    right: (w * scale).round() as i32,
                    bottom: (h * scale).round() as i32,
                },
            )?;
            self.dc.SetDpi(96. * scale, 96. * scale);
            self.dc.BeginDraw();
            self.dc.Clear(Some(&D2D1_COLOR_F {
                r: 0.,
                g: 0.,
                b: 0.,
                a: 0.,
            }));
            self.fill(rect(0., 0., w, h), RADIUS, BG);
        }
        Ok(())
    }

    fn end(
        &self,
        hdc: windows_sys::Win32::Graphics::Gdi::HDC,
        hwnd: HWND,
        scale: f32,
        (w, h): (f32, f32),
        (x, y, d): (f32, f32, f32),
    ) -> Result<()> {
        unsafe {
            self.brush.SetColor(&rgb(0x39485c));
            self.dc.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: rect(0.5, 0.5, w - 1., h - 1.),
                    radiusX: 15.5,
                    radiusY: 15.5,
                },
                &self.brush,
                1.,
                None,
            );
            self.dc.EndDraw(None, None)?;
            use windows_sys::Win32::UI::WindowsAndMessaging::{DrawIconEx, DI_NORMAL};
            let size = (d * scale).round() as i32;
            DrawIconEx(
                hdc,
                (x * scale).round() as i32,
                (y * scale).round() as i32,
                crate::tray::icon(false, size),
                size,
                size,
                0,
                std::ptr::null_mut(),
                DI_NORMAL,
            );
            self.surface.present(hwnd);
        }
        Ok(())
    }

    pub unsafe fn blit(&self, hdc: windows_sys::Win32::Graphics::Gdi::HDC) {
        self.surface.blit(hdc);
    }

    fn fill(&self, r: D2D_RECT_F, radius: f32, color: u32) {
        unsafe {
            self.brush.SetColor(&rgb(color));
            self.dc.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: r,
                    radiusX: radius,
                    radiusY: radius,
                },
                &self.brush,
            );
        }
    }

    fn text(
        &mut self,
        s: &str,
        box_: D2D_RECT_F,
        size: u8,
        bold: bool,
        color: u32,
        align: DWRITE_TEXT_ALIGNMENT,
    ) {
        if s.is_empty() {
            return;
        }
        let text: Vec<_> = s.encode_utf16().collect();
        unsafe {
            let symbol = text.len() == 1 && (0xe000..=0xf8ff).contains(&text[0]);
            let fmt = self.formats.entry((size, bold, symbol)).or_insert_with(|| {
                let weight = if bold {
                    DWRITE_FONT_WEIGHT_SEMI_BOLD
                } else {
                    DWRITE_FONT_WEIGHT_NORMAL
                };
                let fmt = self
                    .write
                    .CreateTextFormat(
                        if symbol {
                            w!("Segoe MDL2 Assets")
                        } else {
                            w!("Microsoft YaHei UI")
                        },
                        None,
                        weight,
                        DWRITE_FONT_STYLE_NORMAL,
                        DWRITE_FONT_STRETCH_NORMAL,
                        size as f32,
                        w!("zh-CN"),
                    )
                    .expect("Windows text format");
                let _ = fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                let _ = fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
                fmt
            });
            let _ = fmt.SetTextAlignment(align);
            self.brush.SetColor(&rgb(color));
            self.dc.DrawText(
                &text,
                &*fmt,
                &box_,
                &self.brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }

    fn header(&mut self, v: &View, stats: &Stats) {
        let (w, _) = v.page.size();
        self.fill(rect(0., 0., w, 55.), RADIUS, 0x151d28);
        self.fill(rect(0., RADIUS, w, 55. - RADIUS), 0., 0x151d28);
        self.fill(rect(0., 54., w, 1.), 0., LINE);
        self.text(
            "Key Counter",
            rect(69., 0., 136., 54.),
            16,
            true,
            TEXT,
            DWRITE_TEXT_ALIGNMENT_LEADING,
        );
        use crate::lang::{t, Str};
        let (state, color) = if v.save_error {
            (t(Str::Saving), 0xff8377)
        } else if v.paused {
            (t(Str::Paused), 0xffbe68)
        } else {
            (t(Str::Counting), MINT)
        };
        self.fill(rect(w - 205., 24., 7., 7.), 3.5, color);
        self.text(
            state,
            rect(w - 189., 0., 70., 54.),
            13,
            false,
            color,
            DWRITE_TEXT_ALIGNMENT_LEADING,
        );
        self.fill(rect(w - 111., 18., 1., 19.), 0., 0x384554);
        for (hit, x, glyph, hover) in [
            (Hit::Minimize, w - 96., "−", LINE),
            (Hit::Close, w - 52., "×", 0xb13944),
        ] {
            if v.hover == hit {
                self.fill(rect(x, 8., 42., 38.), 7., hover);
            }
            self.text(
                glyph,
                rect(x, 6., 42., 39.),
                21,
                false,
                TEXT,
                DWRITE_TEXT_ALIGNMENT_CENTER,
            );
        }
        let heat = v.page == Page::Heat;
        let title = match v.page {
            Page::Heat => t(Str::Heatmap),
            Page::Rank => t(Str::KeyRanking),
            Page::Activity => t(Str::Activity),
        };
        self.text(
            title,
            rect(30., 72., 230., 50.),
            24,
            true,
            TEXT,
            DWRITE_TEXT_ALIGNMENT_LEADING,
        );
        if v.page == Page::Activity {
            return;
        }
        if heat {
            self.fill(rect(182., 86., 1., 23.), 0., 0x39485c);
            self.text(
                &lang::total_presses(&number(stats.presses())),
                rect(202., 75., 480., 48.),
                16,
                false,
                DIM,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            );
        }
        self.fill(rect(w - 188., 78., 156., 40.), 10., 0x222e3e);
        for (all, label, x) in [
            (false, t(Str::Today), w - 185.),
            (true, t(Str::AllTime), w - 110.),
        ] {
            let r = rect(x, 81., 75., 34.);
            if all == v.all {
                self.fill(r, 8., MINT);
            } else if v.hover == Hit::Period(all) {
                self.fill(r, 8., 0x354355);
            }
            self.text(
                label,
                r,
                14,
                true,
                if all == v.all { DARK } else { TEXT },
                DWRITE_TEXT_ALIGNMENT_CENTER,
            );
        }
    }

    fn heat(&mut self, v: &View, stats: &Stats) {
        let max = stats.keys.values().copied().max().unwrap_or(0).max(1);
        let log_max = (max as f64).ln_1p();
        for (index, k) in KEYS.iter().enumerate() {
            let n = stats.keys.get(k.name).copied().unwrap_or(0);
            let mut r = bounds(k);
            let hover = v.hover == Hit::Key(index);
            let color = if n == 0 {
                0x293646
            } else {
                gradient(((n as f64).ln_1p() / log_max) as f32)
            };
            if hover {
                self.fill(
                    rect(
                        r.left - 2.,
                        r.top - 2.,
                        r.right - r.left + 4.,
                        r.bottom - r.top + 4.,
                    ),
                    9.,
                    TEXT,
                );
            }
            self.fill(
                r,
                7.,
                if n == 0 {
                    0x1e2937
                } else {
                    (color >> 1) & 0x7f7f7f
                },
            );
            r.bottom -= 3.;
            self.fill(r, 7., color);
            let len = k.label.chars().count();
            let size = if len == 1 {
                16
            } else if len >= 4 {
                11
            } else {
                13
            };
            self.text(
                k.label,
                r,
                size,
                true,
                if n == 0 { 0xc0cddd } else { 0x101e27 },
                DWRITE_TEXT_ALIGNMENT_CENTER,
            );
        }
        self.fill(rect(32., 474., 1088., 1.), 0., LINE);
        if let Hit::Key(i) = v.hover {
            let k = &KEYS[i];
            let n = stats.keys.get(k.name).copied().unwrap_or(0);
            let rank = 1 + stats.keys.values().filter(|&&c| c > n).count();
            let rank = if n == 0 {
                "—".to_owned()
            } else {
                lang::rank_fmt(rank)
            };
            let share = n as f64 * 100. / stats.presses().max(1) as f64;
            self.text(
                k.name,
                rect(32., 476., 128., 54.),
                15,
                true,
                MINT,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            );
            self.text(
                &lang::share_info(&number(n), share, &rank),
                rect(160., 476., 548., 54.),
                14,
                false,
                TEXT,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            );
        } else {
            let info = lang::usage(stats.keys.len(), KEYS.len());
            self.text(
                &info,
                rect(32., 476., 650., 54.),
                14,
                false,
                DIM,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            );
        }
        self.fill(rect(775., 496., 15., 15.), 4., 0x344356);
        use crate::lang::{t, Str};
        for (x, s) in [
            (798., t(Str::Unused)),
            (881., t(Str::Low)),
            (1094., t(Str::High)),
        ] {
            self.text(
                s,
                rect(x, 476., 50., 54.),
                13,
                false,
                DIM,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            );
        }
        for i in 0..12 {
            self.fill(
                rect(918. + i as f32 * 14., 497., 12., 13.),
                3.,
                gradient(i as f32 / 11.),
            );
        }
    }

    fn rank(&mut self, v: &View, stats: &Stats) {
        use crate::lang::{t, Str};
        self.text(
            t(Str::Rank),
            rect(32., 134., 124., 32.),
            13,
            false,
            DIM,
            DWRITE_TEXT_ALIGNMENT_LEADING,
        );
        self.text(
            t(Str::KeyOrShortcut),
            rect(94., 134., 124., 32.),
            13,
            false,
            DIM,
            DWRITE_TEXT_ALIGNMENT_LEADING,
        );
        self.text(
            t(Str::Count),
            rect(435., 134., 124., 32.),
            13,
            false,
            DIM,
            DWRITE_TEXT_ALIGNMENT_LEADING,
        );
        self.fill(rect(32., 172., 432., 1.), 0., LINE);
        let rows = stats.top_all();
        if rows.is_empty() {
            self.text(
                t(Str::NoKeyRecords),
                rect(0., 375., 496., 44.),
                19,
                true,
                TEXT,
                DWRITE_TEXT_ALIGNMENT_CENTER,
            );
            return;
        }
        let max = rows[0].1;
        let total = rows.len();
        let start = (v.rank_scroll.round() as usize).min(total.saturating_sub(RANK_VISIBLE));
        let end = (start + RANK_VISIBLE).min(total);
        for (i, (name, count)) in rows[start..end].iter().copied().enumerate() {
            let rank = start + i;
            let y = RANK_TOP + i as f32 * RANK_ROW_H;
            let (fg, bg) = match rank {
                0 => (0xffd176, 0x413628),
                1 => (0xd8e4f4, 0x2e3b4e),
                2 => (0xf5a57e, 0x402e2a),
                _ => (DIM, BG),
            };
            self.fill(rect(32., y + 7., 29., 28.), 7., bg);
            self.text(
                &format!("{:02}", rank + 1),
                rect(32., y + 7., 29., 28.),
                13,
                true,
                fg,
                DWRITE_TEXT_ALIGNMENT_CENTER,
            );
            let size = if name.len() > 26 { 12 } else { 15 };
            self.text(
                name,
                rect(94., y, 264., 30.),
                size,
                true,
                TEXT,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            );
            self.text(
                &number(count),
                rect(300., y, 164., 30.),
                15,
                true,
                TEXT,
                DWRITE_TEXT_ALIGNMENT_TRAILING,
            );
            self.fill(rect(94., y + 31., 370., 4.), 2., LINE);
            self.fill(
                rect(94., y + 31., (370. * count as f32 / max as f32).max(4.), 4.),
                2.,
                if rank < 3 { fg } else { MINT },
            );
        }
        // Compact scrollbar on the right edge when there is more than one page.
        if let Some((track_top, track_h, thumb_y, thumb_h)) = v.rank_scrollbar() {
            self.fill(rect(478., track_top, 3., track_h), 1.5, 0x2b3949);
            self.fill(rect(478., thumb_y, 3., thumb_h), 1.5, 0x4b6076);
        }
    }

    /// The rounded date-picker dropdown drawn inside the activity window.
    fn date_dropdown(&mut self, v: &View) {
        let dates = &v.chart.dates;
        if dates.is_empty() {
            return;
        }
        let (x, y) = (789., 122.);
        let width = 259.;
        let row_h = 34.;
        let total = dates.len();
        let visible = DATE_VISIBLE.min(total);
        let height = visible as f32 * row_h + 8.;
        // Panel with a border, sitting above the chart content.
        self.fill(rect(x, y, width, height), 10., 0x0c1119);
        self.dc_draw_border(x, y, width, height, 10., 0x39485c);
        let start = (v.date_scroll.round() as usize).min(total - visible);
        // dates are ascending; render most recent first.
        for row in 0..visible {
            let idx = total - 1 - (start + row);
            let label = lang::date_label(&dates[idx]).unwrap_or_default();
            let ry = y + 4. + row as f32 * row_h;
            let selected = idx == v.chart.index;
            let hovered = v.hover == Hit::DateItem(start + row);
            if selected {
                self.fill(rect(x + 4., ry, width - 8., row_h - 2.), 7., 0x244a43);
            } else if hovered {
                self.fill(rect(x + 4., ry, width - 8., row_h - 2.), 7., 0x2c3a4b);
            }
            self.text(
                &label,
                rect(x + 12., ry, width - 24., row_h - 2.),
                13,
                selected,
                if selected { MINT } else { TEXT },
                DWRITE_TEXT_ALIGNMENT_LEADING,
            );
        }
        if total > visible {
            let track_h = visible as f32 * row_h;
            let thumb_h = (track_h * visible as f32 / total as f32).max(18.);
            let thumb_y = y + 4. + (track_h - thumb_h) * v.date_scroll
                / (total - visible) as f32;
            self.fill(rect(x + width - 6., y + 4., 3., track_h), 1.5, 0x2b3949);
            self.fill(rect(x + width - 6., thumb_y, 3., thumb_h), 1.5, 0x4b6076);
        }
    }

    fn dc_draw_border(&self, x: f32, y: f32, w: f32, h: f32, r: f32, color: u32) {
        unsafe {
            self.brush.SetColor(&rgb(color));
            self.dc.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: rect(x + 0.5, y + 0.5, w - 1., h - 1.),
                    radiusX: r,
                    radiusY: r,
                },
                &self.brush,
                1.,
                None,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn targets_and_format() {
        assert_eq!(number(1_238_901), "1,238,901");
        assert_eq!(number(103), "103");
        assert_eq!(gradient(1.), STOPS[5]);
        let v = View::default();
        for (i, k) in KEYS.iter().enumerate() {
            let r = bounds(k);
            assert!(v.hit(r.left + 2., r.top + 2.) == Hit::Key(i));
            assert!(v.hit(r.right - 2., r.bottom - 2.) == Hit::Key(i));
        }
        assert!(v.hit(994., 95.) == Hit::Period(false));
        assert!(v.hit(1080., 95.) == Hit::Period(true));
    }
}
