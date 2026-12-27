//! Đưa các điểm đã vẽ lên cửa sổ, bằng đường cơ bản nhất của hệ điều hành.

use raw_window_handle::RawWindowHandle;

pub use may::Hien;

/// Cửa sổ này có đưa hình lên bằng đường cơ bản được không.
pub fn duoc(h: RawWindowHandle) -> bool {
    match h {
        RawWindowHandle::Win32(_) => cfg!(windows),
        RawWindowHandle::Xlib(_) | RawWindowHandle::Xcb(_) => {
            cfg!(all(unix, not(target_os = "macos")))
        }
        _ => false,
    }
}

#[cfg(windows)]
mod may {
    use crate::O;
    use raw_window_handle::RawWindowHandle;
    use windows_sys::Win32::Graphics::Gdi::{
        GdiFlush, GetDC, GetUpdateRect, ReleaseDC, SetDIBitsToDevice, BITMAPINFO, BITMAPINFOHEADER,
        BI_RGB, DIB_RGB_COLORS,
    };

    pub struct Hien(isize);

    impl Hien {
        pub fn moi(h: RawWindowHandle) -> Option<Self> {
            match h {
                RawWindowHandle::Win32(h) => Some(Self(h.hwnd.get())),
                _ => None,
            }
        }

        /// Windows đang chờ cửa sổ này vẽ lại vì có chỗ vừa lộ ra.
        pub fn lo_ra(&self) -> bool {
            unsafe { GetUpdateRect(self.0 as _, std::ptr::null_mut(), 0) != 0 }
        }

        /// Đưa các ô `cac` của hình `rong`×`cao` lên cửa sổ.
        pub fn ve(&mut self, dem: &[u32], rong: usize, cao: usize, cac: &[O]) -> Result<(), String> {
            unsafe {
                let dc = GetDC(self.0 as _);
                if dc.is_null() {
                    return Err("không lấy được mặt vẽ của cửa sổ".into());
                }
                let mut xong = true;
                for o in cac {
                    let o = o.cat(O::cua(rong, cao));
                    if o.rong() <= 0 || o.cao() <= 0 {
                        continue;
                    }
                    let mut t: BITMAPINFO = std::mem::zeroed();
                    t.bmiHeader = BITMAPINFOHEADER {
                        biSize: size_of::<BITMAPINFOHEADER>() as u32,
                        biWidth: rong as i32,
                        // số âm: hàng đầu nằm trên cùng
                        biHeight: -o.cao(),
                        biPlanes: 1,
                        biBitCount: 32,
                        biCompression: BI_RGB,
                        ..std::mem::zeroed()
                    };
                    let hang = &dem[o.y0 as usize * rong..o.y1 as usize * rong];
                    xong &= SetDIBitsToDevice(
                        dc,
                        o.x0,
                        o.y0,
                        o.rong() as u32,
                        o.cao() as u32,
                        o.x0,
                        0,
                        0,
                        o.cao() as u32,
                        hang.as_ptr().cast(),
                        &t,
                        DIB_RGB_COLORS,
                    ) != 0;
                }
                GdiFlush();
                ReleaseDC(self.0 as _, dc);
                if xong {
                    Ok(())
                } else {
                    Err("Windows không nhận hình của cửa sổ".into())
                }
            }
        }
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
mod may {
    use crate::O;
    use raw_window_handle::RawWindowHandle;
    use x11rb::{
        connection::{Connection, RequestConnection},
        protocol::xproto::{ConnectionExt, CreateGCAux, Gcontext, ImageFormat},
        rust_connection::RustConnection,
    };

    pub struct Hien {
        noi: RustConnection,
        cua: u32,
        but: Gcontext,
        sau: u8,
    }

    impl Hien {
        pub fn moi(h: RawWindowHandle) -> Option<Self> {
            let cua = match h {
                RawWindowHandle::Xlib(h) => h.window as u32,
                RawWindowHandle::Xcb(h) => h.window.get(),
                _ => return None,
            };
            let (noi, _) = x11rb::connect(None).ok()?;
            let sau = noi.get_geometry(cua).ok()?.reply().ok()?.depth;
            if sau < 24 {
                return None;
            }
            let but = noi.generate_id().ok()?;
            noi.create_gc(but, cua, &CreateGCAux::new()).ok()?.check().ok()?;
            Some(Self { noi, cua, but, sau })
        }

        /// X11 không giữ phần bị che, nên lần nào cũng coi như vừa lộ ra.
        pub fn lo_ra(&self) -> bool {
            true
        }

        pub fn ve(&mut self, dem: &[u32], rong: usize, cao: usize, cac: &[O]) -> Result<(), String> {
            let hang = (self.noi.maximum_request_bytes().saturating_sub(64) / (rong * 4)).max(1);
            let r = || -> Result<(), Box<dyn std::error::Error>> {
                for o in cac {
                    let o = o.cat(O::cua(rong, cao));
                    let mut y = o.y0.max(0) as usize;
                    while y < o.y1.max(0) as usize {
                        let n = hang.min(o.y1 as usize - y);
                        self.noi.put_image(
                            ImageFormat::Z_PIXMAP,
                            self.cua,
                            self.but,
                            rong as u16,
                            n as u16,
                            0,
                            y as i16,
                            0,
                            self.sau,
                            bytemuck::cast_slice(&dem[y * rong..(y + n) * rong]),
                        )?;
                        y += n;
                    }
                }
                self.noi.get_input_focus()?.reply()?;
                Ok(())
            };
            r().map_err(|e| e.to_string())
        }
    }
}

#[cfg(not(any(windows, all(unix, not(target_os = "macos")))))]
mod may {
    use crate::O;
    use raw_window_handle::RawWindowHandle;

    pub enum Hien {}

    impl Hien {
        pub fn moi(_: RawWindowHandle) -> Option<Self> {
            None
        }
        pub fn lo_ra(&self) -> bool {
            match *self {}
        }
        pub fn ve(&mut self, _: &[u32], _: usize, _: usize, _: &[O]) -> Result<(), String> {
            match *self {}
        }
    }
}
