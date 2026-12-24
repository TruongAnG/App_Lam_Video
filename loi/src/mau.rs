//! Màu: số thực 0..1, trộn, chỉnh sắc.
use tiny_skia::{Color, PremultipliedColorU8};
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mau {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}
pub const fn h(x: u32) -> Mau {
    Mau { r: ((x >> 16) & 255) as f32 / 255.0, g: ((x >> 8) & 255) as f32 / 255.0, b: (x & 255) as f32 / 255.0, a: 1.0 }
}
pub const fn ha(x: u32, a: f32) -> Mau {
    let m = h(x);
    Mau { r: m.r, g: m.g, b: m.b, a }
}
pub const TRANG: Mau = h(0xffffff);
pub const DEN: Mau = h(0x000000);
impl Mau {
    pub fn tron(self, b: Mau, t: f32) -> Mau {
        let l = |x: f32, y: f32| x + (y - x) * t;
        Mau { r: l(self.r, b.r), g: l(self.g, b.g), b: l(self.b, b.b), a: l(self.a, b.a) }
    }
    pub fn mo(self, a: f32) -> Mau {
        Mau { a: self.a * a, ..self }
    }
    /// Hai màu khác nhau bao nhiêu, 0 là trùng
    pub fn cach(self, b: Mau) -> f32 {
        ((self.r - b.r).powi(2) + (self.g - b.g).powi(2) + (self.b - b.b).powi(2)).sqrt()
    }
    /// Độ sáng mắt thấy, 0..1
    pub fn sang(self) -> f32 {
        0.299 * self.r + 0.587 * self.g + 0.114 * self.b
    }
    pub fn hsl(self) -> (f32, f32, f32) {
        let (r, g, b) = (self.r, self.g, self.b);
        let (x, n) = (r.max(g).max(b), r.min(g).min(b));
        let l = (x + n) / 2.0;
        let d = x - n;
        if d < 1e-5 {
            return (0.0, 0.0, l);
        }
        let s = if l > 0.5 { d / (2.0 - x - n) } else { d / (x + n) };
        let h = if x == r {
            (g - b) / d + if g < b { 6.0 } else { 0.0 }
        } else if x == g {
            (b - r) / d + 2.0
        } else {
            (r - g) / d + 4.0
        };
        (h / 6.0, s, l)
    }
    pub fn tu_hsl(h: f32, s: f32, l: f32) -> Mau {
        let (s, l) = (s.clamp(0.0, 1.0), l.clamp(0.0, 1.0));
        let f = |n: f32| {
            let k = (n + h * 12.0).rem_euclid(12.0);
            l - s * l.min(1.0 - l) * (k - 3.0).min(9.0 - k).min(1.0).max(-1.0)
        };
        Mau { r: f(0.0), g: f(8.0), b: f(4.0), a: 1.0 }
    }
    /// Đổi độ rực và độ sáng
    pub fn satu(self, k: f32, d: f32) -> Mau {
        let (h, s, l) = self.hsl();
        Mau { a: self.a, ..Mau::tu_hsl(h, s * k, l + d) }
    }
    pub fn toi(self, t: f32) -> Mau {
        self.tron(Mau { a: self.a, ..DEN }, t)
    }
    pub fn nhat(self, t: f32) -> Mau {
        self.tron(Mau { a: self.a, ..TRANG }, t)
    }
    pub fn sk(self) -> Color {
        let c = |v: f32| v.clamp(0.0, 1.0);
        Color::from_rgba(c(self.r), c(self.g), c(self.b), c(self.a)).unwrap()
    }
    /// Bốn byte đã nhân sẵn độ trong
    pub fn pm(self) -> [u8; 4] {
        let a = self.a.clamp(0.0, 1.0);
        let c = |v: f32| (v.clamp(0.0, 1.0) * a * 255.0 + 0.5) as u8;
        [c(self.r), c(self.g), c(self.b), (a * 255.0 + 0.5) as u8]
    }
    pub fn pmu(self) -> PremultipliedColorU8 {
        let p = self.pm();
        PremultipliedColorU8::from_rgba(p[0].min(p[3]), p[1].min(p[3]), p[2].min(p[3]), p[3]).unwrap()
    }
    pub fn hex(self) -> String {
        let c = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        format!("#{:02x}{:02x}{:02x}", c(self.r), c(self.g), c(self.b))
    }
    /// Đọc "#rgb", "#rrggbb", "rgb(…)" hoặc vài tên màu thường gặp
    pub fn doc(s: &str) -> Option<Mau> {
        use std::str::FromStr;
        svgtypes::Color::from_str(s.trim()).ok().map(|c| Mau {
            r: c.red as f32 / 255.0,
            g: c.green as f32 / 255.0,
            b: c.blue as f32 / 255.0,
            a: c.alpha as f32 / 255.0,
        })
    }
}
/// Dải màu theo độ sáng: tối → giữa → sáng
pub fn dai(y: f32, a: Mau, b: Mau, c: Mau) -> Mau {
    let y = y.clamp(0.0, 1.0);
    if y < 0.5 {
        a.tron(b, y * 2.0)
    } else {
        b.tron(c, y * 2.0 - 1.0)
    }
}

/// Giữ màu `m` nếu đủ rõ trên nền `nen`, không thì đổi sang màu thay thế hoặc đen, trắng
pub fn ro(m: Mau, nen: Mau, thay: Mau) -> Mau {
    let d = |x: Mau| (x.sang() - nen.sang()).abs();
    if d(m) >= 0.3 {
        m
    } else if d(thay) >= 0.35 {
        thay
    } else if nen.sang() > 0.5 {
        h(0x1a1618)
    } else {
        TRANG
    }
}
