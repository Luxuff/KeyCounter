use std::{mem::size_of, ptr::null_mut};
use windows_sys::Win32::{
    Foundation::{HWND, POINT, RECT, SIZE},
    Graphics::Gdi::{
        BitBlt, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, SelectObject,
        AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION,
        DIB_RGB_COLORS, HDC, HGDIOBJ, HBITMAP, SRCCOPY,
    },
    UI::WindowsAndMessaging::{GetWindowRect, ULW_ALPHA, UpdateLayeredWindow},
};

/// 32bpp top-down DIB used as the backing store of a layered window.
/// Per-pixel alpha keeps the rounded corners antialiased.
pub struct Surface {
    dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    width: i32,
    height: i32,
}

impl Default for Surface {
    fn default() -> Self {
        Self {
            dc: null_mut(),
            bitmap: null_mut(),
            old: null_mut(),
            width: 0,
            height: 0,
        }
    }
}

impl Surface {
    /// Resize the backing store to the physical pixel size and return its DC.
    pub unsafe fn resize(&mut self, scale: f32, (w, h): (f32, f32)) -> HDC {
        let px = (w * scale).round() as i32;
        let py = (h * scale).round() as i32;
        if !self.dc.is_null() && self.width == px && self.height == py {
            return self.dc;
        }
        self.free();
        self.dc = CreateCompatibleDC(null_mut());
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: px,
                biHeight: -py,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = null_mut();
        self.bitmap = CreateDIBSection(self.dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        self.old = SelectObject(self.dc, self.bitmap);
        self.width = px;
        self.height = py;
        self.dc
    }

    /// Blend the backing store into a layered window, keeping its current position.
    pub unsafe fn present(&self, hwnd: HWND) {
        if self.bitmap.is_null() {
            return;
        }
        let size = SIZE {
            cx: self.width,
            cy: self.height,
        };
        let mut rect = RECT::default();
        GetWindowRect(hwnd, &mut rect);
        let dst = POINT {
            x: rect.left,
            y: rect.top,
        };
        let src = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        UpdateLayeredWindow(hwnd, null_mut(), &dst, &size, self.dc, &src, 0, &blend, ULW_ALPHA);
    }

    /// Copy the composited image to an external DC (WM_PRINTCLIENT).
    pub unsafe fn blit(&self, hdc: HDC) {
        if !self.bitmap.is_null() {
            BitBlt(hdc, 0, 0, self.width, self.height, self.dc, 0, 0, SRCCOPY);
        }
    }

    unsafe fn free(&mut self) {
        if !self.bitmap.is_null() {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bitmap);
        }
        if !self.dc.is_null() {
            DeleteDC(self.dc);
        }
        self.dc = null_mut();
        self.bitmap = null_mut();
        self.old = null_mut();
        self.width = 0;
        self.height = 0;
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe { self.free() }
    }
}
