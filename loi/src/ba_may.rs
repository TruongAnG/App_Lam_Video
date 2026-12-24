//! Máy vẽ 3D chạy bằng phần mềm: lưới tam giác, máy ảnh, đổ bóng, sương, khử răng cưa.
use crate::{mau::*, tam::*};
use std::rc::Rc;

pub type V3 = [f32; 3];
pub fn cong(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn tru(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn nhan_s(a: V3, k: f32) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub fn cham(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cheo(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn donvi(a: V3) -> V3 {
    let l = cham(a, a).sqrt().max(1e-9);
    nhan_s(a, 1.0 / l)
}
pub fn lv(a: V3, b: V3, t: f32) -> V3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

/// Ma trận 3×4: ba hàng, cột cuối là phần dời
#[derive(Clone, Copy)]
pub struct Mt(pub [[f32; 4]; 3]);
impl Mt {
    pub const ID: Mt = Mt([[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]]);
    pub fn nhan(&self, b: &Mt) -> Mt {
        let a = &self.0;
        let b = &b.0;
        let mut r = [[0.0; 4]; 3];
        for i in 0..3 {
            for j in 0..4 {
                r[i][j] =
                    a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j] + if j == 3 { a[i][3] } else { 0.0 };
            }
        }
        Mt(r)
    }
    pub fn di(&self, x: f32, y: f32, z: f32) -> Mt {
        self.nhan(&Mt([[1.0, 0.0, 0.0, x], [0.0, 1.0, 0.0, y], [0.0, 0.0, 1.0, z]]))
    }
    pub fn co(&self, x: f32, y: f32, z: f32) -> Mt {
        self.nhan(&Mt([[x, 0.0, 0.0, 0.0], [0.0, y, 0.0, 0.0], [0.0, 0.0, z, 0.0]]))
    }
    pub fn xx(&self, a: f32) -> Mt {
        let (s, c) = a.sin_cos();
        self.nhan(&Mt([[1.0, 0.0, 0.0, 0.0], [0.0, c, -s, 0.0], [0.0, s, c, 0.0]]))
    }
    pub fn xy(&self, a: f32) -> Mt {
        let (s, c) = a.sin_cos();
        self.nhan(&Mt([[c, 0.0, s, 0.0], [0.0, 1.0, 0.0, 0.0], [-s, 0.0, c, 0.0]]))
    }
    pub fn xz(&self, a: f32) -> Mt {
        let (s, c) = a.sin_cos();
        self.nhan(&Mt([[c, -s, 0.0, 0.0], [s, c, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]]))
    }
    pub fn d(&self, p: V3) -> V3 {
        let m = &self.0;
        [
            m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2] + m[0][3],
            m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2] + m[1][3],
            m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2] + m[2][3],
        ]
    }
    /// Phép biến đổi cho hướng vuông góc mặt
    fn phap(&self) -> [V3; 3] {
        let m = &self.0;
        let r = |i: usize| [m[i][0], m[i][1], m[i][2]];
        [cheo(r(1), r(2)), cheo(r(2), r(0)), cheo(r(0), r(1))]
    }
    /// Đoạn thẳng đứng dài 1 đặt dọc từ `a` tới `b`
    pub fn doc(a: V3, b: V3) -> Mt {
        let y = tru(b, a);
        let l = cham(y, y).sqrt().max(1e-6);
        let u = nhan_s(y, 1.0 / l);
        let t = if u[2].abs() < 0.95 { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] };
        let x = donvi(cheo(u, t));
        let z = cheo(x, u);
        Mt([[x[0], y[0], z[0], a[0]], [x[1], y[1], z[1], a[1]], [x[2], y[2], z[2], a[2]]])
    }
}

#[derive(Clone, Copy, Default)]
pub struct Di {
    pub p: V3,
    pub n: V3,
    pub uv: [f32; 2],
}
#[derive(Clone, Copy)]
pub struct Tg {
    pub i: [u32; 3],
    pub m: u32,
    pub v: u8,
}
/// Chất liệu mặt: số ghi trong `Tg::v`
pub mod cl {
    pub const TRON: u8 = 0;
    pub const HAT: u8 = 1;
    pub const CO: u8 = 2;
    pub const VAN: u8 = 3;
    pub const GACH: u8 = 4;
    pub const KINH_DEM: u8 = 5;
    pub const KINH: u8 = 6;
    pub const DUONG: u8 = 7;
    pub const ANH: u8 = 8;
    pub const NUOC: u8 = 9;
    pub const SANG: u8 = 10;
    pub const LA: u8 = 11;
    pub const O_VUONG: u8 = 12;
    pub const THO: u8 = 13;
    pub const SOC: u8 = 14;
}
/// Lưới tam giác
#[derive(Clone, Default)]
pub struct Luoi {
    pub d: Vec<Di>,
    pub t: Vec<Tg>,
}
impl Luoi {
    pub fn tam(&mut self, p: [V3; 3], uv: [[f32; 2]; 3], m: u32, v: u8) {
        let n = donvi(cheo(tru(p[1], p[0]), tru(p[2], p[0])));
        let k = self.d.len() as u32;
        for i in 0..3 {
            self.d.push(Di { p: p[i], n, uv: uv[i] });
        }
        self.t.push(Tg { i: [k, k + 1, k + 2], m, v });
    }
    /// Mặt bốn góc, thứ tự ngược chiều kim đồng hồ khi nhìn từ ngoài
    pub fn bon(&mut self, p: [V3; 4], uv: [[f32; 2]; 4], m: u32, v: u8) {
        let n = donvi(cheo(tru(p[1], p[0]), tru(p[2], p[0])));
        let k = self.d.len() as u32;
        for i in 0..4 {
            self.d.push(Di { p: p[i], n, uv: uv[i] });
        }
        self.t.push(Tg { i: [k, k + 1, k + 2], m, v });
        self.t.push(Tg { i: [k, k + 2, k + 3], m, v });
    }
    /// Hộp: giữa đáy tại (x, y, z), kích thước w × h × d. Màu và chất liệu cho: trên, dưới, trước, sau, trái, phải
    pub fn hop(&mut self, o: V3, k: V3, m: [u32; 6], v: [u8; 6]) {
        let (x0, x1, y0, y1, z0, z1) =
            (o[0] - k[0] / 2.0, o[0] + k[0] / 2.0, o[1], o[1] + k[1], o[2] - k[2] / 2.0, o[2] + k[2] / 2.0);
        let (w, h, d) = (k[0], k[1], k[2]);
        let g = |a: f32, b: f32| [[0.0, b], [a, b], [a, 0.0], [0.0, 0.0]];
        self.bon(
            [[x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0]],
            [[x0, z1], [x1, z1], [x1, z0], [x0, z0]],
            m[0],
            v[0],
        );
        if y0 > 0.01 {
            self.bon([[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]], g(w, d), m[1], v[1]);
        }
        self.bon([[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]], g(w, h), m[2], v[2]);
        self.bon([[x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]], g(w, h), m[3], v[3]);
        self.bon([[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]], g(d, h), m[4], v[4]);
        self.bon([[x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]], g(d, h), m[5], v[5]);
    }
    /// Khối bo tròn các cạnh, tâm tại gốc
    pub fn hop_bo(w: f32, h: f32, d: f32, r: f32, n: usize, m: u32) -> Luoi {
        let r = r.min(w / 2.0).min(h / 2.0).min(d / 2.0);
        let (a, b, c) = (w / 2.0 - r, h / 2.0 - r, d / 2.0 - r);
        let mut l = Luoi::default();
        let n = n.max(2);
        let pi = std::f32::consts::PI;
        let mut vi: Vec<(f32, f32)> = vec![];
        for i in 0..=n {
            vi.push((-pi / 2.0 + pi / 2.0 * i as f32 / n as f32, -1.0));
        }
        for i in 0..=n {
            vi.push((pi / 2.0 * i as f32 / n as f32, 1.0));
        }
        let mut kd: Vec<(f32, f32, f32)> = vec![];
        for (q, (sx, sz)) in [(1.0f32, 1.0f32), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)].into_iter().enumerate() {
            for i in 0..=n {
                kd.push((pi / 2.0 * (q as f32 + i as f32 / n as f32), sx, sz));
            }
        }
        kd.push((pi * 2.0, 1.0, 1.0));
        let cot = kd.len();
        for (la, sy) in &vi {
            for (lo, sx, sz) in &kd {
                let nn = [la.cos() * lo.cos(), la.sin(), la.cos() * lo.sin()];
                let p = [nn[0] * r + sx * a, nn[1] * r + sy * b, nn[2] * r + sz * c];
                l.d.push(Di { p, n: nn, uv: [p[0] / w + 0.5, 0.5 - p[1] / h] });
            }
        }
        for i in 0..vi.len() - 1 {
            for j in 0..cot - 1 {
                let k = (i * cot + j) as u32;
                let c = cot as u32;
                l.t.push(Tg { i: [k, k + c, k + 1], m, v: 0 });
                l.t.push(Tg { i: [k + 1, k + c, k + c + 1], m, v: 0 });
            }
        }
        l
    }
    pub fn cau(r: f32, n: usize, m: u32) -> Luoi {
        let mut l = Luoi::default();
        let (a, b) = (n.max(3), (n / 2).max(2));
        let pi = std::f32::consts::PI;
        for i in 0..=b {
            let la = -pi / 2.0 + pi * i as f32 / b as f32;
            for j in 0..=a {
                let lo = 2.0 * pi * j as f32 / a as f32;
                let nn = [la.cos() * lo.cos(), la.sin(), la.cos() * lo.sin()];
                l.d.push(Di { p: nhan_s(nn, r), n: nn, uv: [nn[0] * 0.5 + 0.5, 0.5 - nn[1] * 0.5] });
            }
        }
        let c = a as u32 + 1;
        for i in 0..b as u32 {
            for j in 0..a as u32 {
                let k = i * c + j;
                l.t.push(Tg { i: [k, k + c, k + 1], m, v: 0 });
                l.t.push(Tg { i: [k + 1, k + c, k + c + 1], m, v: 0 });
            }
        }
        l
    }
    /// Trụ, nón cụt đứng: đáy y = 0 bán kính r0, đỉnh y = h bán kính r1
    pub fn tru(r0: f32, r1: f32, h: f32, n: usize, m: u32) -> Luoi {
        let mut l = Luoi::default();
        let pi = std::f32::consts::PI;
        let dy = (r0 - r1) / h.max(1e-4);
        for j in 0..=n {
            let a = 2.0 * pi * j as f32 / n as f32;
            let (s, c) = a.sin_cos();
            let nn = donvi([c, dy, s]);
            l.d.push(Di { p: [c * r0, 0.0, s * r0], n: nn, uv: [j as f32 / n as f32, 1.0] });
            l.d.push(Di { p: [c * r1, h, s * r1], n: nn, uv: [j as f32 / n as f32, 0.0] });
        }
        for j in 0..n as u32 {
            let k = j * 2;
            l.t.push(Tg { i: [k, k + 1, k + 2], m, v: 0 });
            l.t.push(Tg { i: [k + 2, k + 1, k + 3], m, v: 0 });
        }
        for (y, r, len) in [(h, r1, true), (0.0, r0, false)] {
            if r < 1e-4 {
                continue;
            }
            let k = l.d.len() as u32;
            let nn = [0.0, if len { 1.0 } else { -1.0 }, 0.0];
            l.d.push(Di { p: [0.0, y, 0.0], n: nn, uv: [0.5, 0.5] });
            for j in 0..=n {
                let (s, c) = (2.0 * pi * j as f32 / n as f32).sin_cos();
                l.d.push(Di { p: [c * r, y, s * r], n: nn, uv: [c * 0.5 + 0.5, 0.5 - s * 0.5] });
            }
            for j in 0..n as u32 {
                l.t.push(Tg { i: if len { [k, k + j + 2, k + j + 1] } else { [k, k + j + 1, k + j + 2] }, m, v: 0 });
            }
        }
        l
    }
    /// Vành phẳng nằm trong mặt xy
    pub fn vanh(r0: f32, r1: f32, n: usize, m: u32) -> Luoi {
        let mut l = Luoi::default();
        for j in 0..=n {
            let (s, c) = (std::f32::consts::TAU * j as f32 / n as f32).sin_cos();
            for r in [r0, r1] {
                l.d.push(Di { p: [c * r, s * r, 0.0], n: [0.0, 0.0, 1.0], uv: [0.0, 0.0] });
            }
        }
        for j in 0..n as u32 {
            let k = j * 2;
            l.t.push(Tg { i: [k, k + 1, k + 2], m, v: cl::SANG });
            l.t.push(Tg { i: [k + 2, k + 1, k + 3], m, v: cl::SANG });
        }
        l
    }
    pub fn them(&mut self, o: &Luoi, m: &Mt) {
        let k = self.d.len() as u32;
        let c = m.phap();
        self.d.extend(o.d.iter().map(|d| Di {
            p: m.d(d.p),
            n: donvi([cham(c[0], d.n), cham(c[1], d.n), cham(c[2], d.n)]),
            uv: d.uv,
        }));
        self.t.extend(o.t.iter().map(|t| Tg { i: [t.i[0] + k, t.i[1] + k, t.i[2] + k], ..*t }));
    }
    /// Mỗi tam giác một hướng riêng, để thấy rõ các mặt
    pub fn phang(&self) -> Luoi {
        let mut l = Luoi::default();
        for t in &self.t {
            let q = t.i.map(|i| self.d[i as usize]);
            l.tam([q[0].p, q[1].p, q[2].p], [q[0].uv, q[1].uv, q[2].uv], t.m, t.v);
        }
        l
    }
    pub fn son(mut self, m: u32, v: u8) -> Luoi {
        for t in &mut self.t {
            t.m = m;
            t.v = v;
        }
        self
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Cam {
    pub vt: V3,
    pub phai: V3,
    pub len: V3,
    pub truoc: V3,
    pub f: f32,
    pub cx: f32,
    pub cy: f32,
}
impl Cam {
    /// Nhìn về phía -z; `ngang` quay quanh trục đứng qua gốc, `cui` là góc nhìn xuống
    pub fn moi(xa: f32, cao: f32, ngang: f32, cui: f32, dich: f32, f: f32, cx: f32, cy: f32) -> Cam {
        let (s, c) = ngang.sin_cos();
        let (sp, cp) = cui.sin_cos();
        let phai = [c, 0.0, -s];
        let truoc = [-s * cp, -sp, -c * cp];
        Cam { vt: [xa * s + dich * c, cao, xa * c - dich * s], phai, len: cheo(phai, truoc), truoc, f, cx, cy }
    }
    pub fn sau(&self, p: V3) -> f32 {
        cham(tru(p, self.vt), self.truoc)
    }
    pub fn chieu(&self, p: V3) -> (f32, f32, f32) {
        let d = tru(p, self.vt);
        let z = cham(d, self.truoc).max(0.05);
        (self.cx + self.f * cham(d, self.phai) / z, self.cy - self.f * cham(d, self.len) / z, z)
    }
    pub fn tia(&self, x: f32, y: f32) -> V3 {
        cong(self.truoc, cong(nhan_s(self.phai, (x - self.cx) / self.f), nhan_s(self.len, -(y - self.cy) / self.f)))
    }
    /// Điểm trên mặt phẳng z = z0 nằm dưới điểm ảnh (x, y)
    pub fn toi_z(&self, x: f32, y: f32, z0: f32) -> V3 {
        let t = self.tia(x, y);
        let k = (z0 - self.vt[2]) / if t[2].abs() < 1e-4 { -1e-4 } else { t[2] };
        cong(self.vt, nhan_s(t, k))
    }
    /// Điểm trên mặt đất nằm dưới điểm ảnh (x, y)
    pub fn toi_dat(&self, x: f32, y: f32) -> V3 {
        let t = self.tia(x, y);
        let k = if t[1] > -0.02 { 60.0 } else { (-self.vt[1] / t[1]).min(60.0) };
        cong(self.vt, nhan_s(t, k))
    }
    pub fn doi_co(&self, k: f32, cx: f32, cy: f32) -> Cam {
        Cam { f: self.f * k, cx, cy, ..*self }
    }
}
/// Ánh sáng và sương của một nơi
#[derive(Clone)]
pub struct Sang {
    pub huong: V3,
    pub nang: V3,
    pub troi: V3,
    pub dat: V3,
    pub suong: V3,
    pub s0: f32,
    pub s1: f32,
    pub bong: f32,
    pub sac: f32,
    pub ria: V3,
    pub den: Vec<(V3, V3, f32)>,
    pub tam: V3,
    pub ban_kinh: f32,
    pub mem: u8,
    pub vuong: bool,
}
/// Một lần đặt lưới vào cảnh
#[derive(Clone)]
pub struct Cai {
    pub l: std::rc::Rc<Luoi>,
    pub m: Mt,
    pub mau: Option<u32>,
    pub anh: Option<std::rc::Rc<Tam>>,
    pub tho: bool,
    pub sang: f32,
    pub bong: f32,
    pub che: bool,
    pub mo: f32,
    pub tinh: bool,
}
impl Cai {
    pub fn moi(l: &std::rc::Rc<Luoi>, m: Mt) -> Cai {
        Cai { l: l.clone(), m, mau: None, anh: None, tho: false, sang: 0.0, bong: 1.0, che: true, mo: 1.0, tinh: false }
    }
    pub fn son(mut self, m: u32) -> Cai {
        self.mau = Some(m);
        self
    }
}

const NB: usize = 768;
/// Một tam giác đã chiếu, chờ tính màu
#[derive(Clone, Copy)]
struct Dung {
    x: f32,
    y: f32,
    d1x: f32,
    d1y: f32,
    d2x: f32,
    d2y: f32,
    gz: V3,
    gp: [V3; 3],
    gn: [V3; 3],
    gu: [V3; 2],
    n: V3,
    m: V3,
    goc: u32,
    cai: u32,
    v: u8,
    phang: bool,
    lat: bool,
}
/// Bộ nhớ vẽ, giữ lại giữa các khung
#[derive(Default)]
pub struct May3 {
    pub w: usize,
    pub h: usize,
    z: Vec<f32>,
    id: Vec<u32>,
    sm: Vec<f32>,
    d: Vec<[f32; 3]>,
    n: Vec<V3>,
    tg: Vec<Dung>,
    tinh: Vec<f32>,
    khoa: (usize, usize, u32),
}
#[inline(always)]
fn bm(i: i32, j: i32) -> f32 {
    let mut x = (i as u32).wrapping_mul(374761393) ^ (j as u32).wrapping_mul(668265263);
    x = (x ^ (x >> 13)).wrapping_mul(1274126177);
    ((x ^ (x >> 16)) & 1023) as f32 / 1023.0
}
#[inline(always)]
fn tt(m: u32) -> V3 {
    let f = |s: u32| {
        let v = ((m >> s) & 255) as f32 / 255.0;
        v * v
    };
    [f(16), f(8), f(0)]
}
pub fn tuyen(m: Mau) -> V3 {
    [m.r * m.r, m.g * m.g, m.b * m.b]
}
#[inline(always)]
fn goi3(c: V3) -> u32 {
    let f = |v: f32| (v.max(0.0).sqrt() * 255.0).min(255.0) as u32;
    f(c[0]) | f(c[1]) << 8 | f(c[2]) << 16 | 0xff000000
}
#[inline(always)]
fn mo3(p: u32) -> V3 {
    let f = |s: u32| {
        let v = ((p >> s) & 255) as f32 / 255.0;
        v * v
    };
    [f(0), f(8), f(16)]
}
#[inline(always)]
fn chia(v: f32) -> f32 {
    v - v.floor()
}
/// Lấy màu tấm ảnh (đã nhân độ đục) tại (u, v) trong 0..1; trả về màu và độ đục
#[inline(always)]
fn lay_anh(a: &Tam, p: &[u32], u: f32, v: f32, tho: bool) -> (V3, f32) {
    let (w, h) = (a.w, a.h);
    let g = |x: i32, y: i32| -> u32 {
        if x < 0 || y < 0 || x >= w || y >= h {
            0
        } else {
            p[(y * w + x) as usize]
        }
    };
    let (x, y) = (u * w as f32, v * h as f32);
    let c = if tho {
        g(x.floor() as i32, y.floor() as i32)
    } else {
        let (x, y) = (x - 0.5, y - 0.5);
        let (xi, yi) = (x.floor(), y.floor());
        let (fx, fy) = (((x - xi) * 256.0) as u32, ((y - yi) * 256.0) as u32);
        let (xi, yi) = (xi as i32, yi as i32);
        tron2(tron2(g(xi, yi), g(xi + 1, yi), fx), tron2(g(xi, yi + 1), g(xi + 1, yi + 1), fx), fy)
    };
    let al = (c >> 24) as f32 / 255.0;
    if al <= 0.004 {
        return ([0.0; 3], 0.0);
    }
    let k = 1.0 / (al * 255.0);
    let f = |s: u32| {
        let q = ((c >> s) & 255) as f32 * k;
        q * q
    };
    ([f(0), f(8), f(16)], al)
}
/// Khoảng cột nằm trong tam giác ở hàng `py` (tính từ đỉnh đầu)
#[inline(always)]
fn khoang(d: &Dung, py: f32, xi0: usize, xi1: usize) -> Option<(usize, usize, f32, f32)> {
    let (r1, r2) = (d.d1y * py, d.d2y * py);
    let (mut a, mut b) = (xi0 as f32 + 0.5 - d.x, xi1 as f32 - 0.5 - d.x);
    for (k0, k) in [(r1, d.d1x), (r2, d.d2x), (1.0 - r1 - r2, -d.d1x - d.d2x)] {
        if k.abs() < 1e-9 {
            if k0 < 0.0 {
                return None;
            }
        } else if k > 0.0 {
            a = a.max(-k0 / k - 1e-3)
        } else {
            b = b.min(-k0 / k + 1e-3)
        }
    }
    if a > b {
        return None;
    }
    let (xa, xb) = ((a + d.x - 0.5).ceil().max(xi0 as f32) as usize, (b + d.x - 0.5).floor().min(xi1 as f32 - 1.0));
    if xb < xa as f32 {
        None
    } else {
        Some((xa, xb as usize, r1, r2))
    }
}
struct Ve<'a> {
    px: &'a mut [u32],
    z: &'a mut [f32],
    id: &'a mut [u32],
    tg: &'a mut Vec<Dung>,
    sm: &'a [f32],
    w: usize,
    h: usize,
    cam: Cam,
    s: &'a Sang,
    lx: V3,
    ly: V3,
    lz: V3,
    kb: f32,
    bat: bool,
}
impl May3 {
    /// Vẽ các vật vào `g` (nền trời đã tô sẵn)
    pub fn ve(&mut self, g: &mut Tam, cam: &Cam, s: &Sang, ds: &[Cai], bat: bool) {
        let (w, h) = (g.w as usize, g.h as usize);
        self.w = w;
        self.h = h;
        self.z.clear();
        self.z.resize(w * h, 0.0);
        self.id.clear();
        self.id.resize(w * h, 0);
        self.tg.clear();
        let lz = donvi(s.huong);
        let lx = donvi(cheo(if lz[1].abs() > 0.98 { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] }, lz));
        let ly = cheo(lz, lx);
        let kb = NB as f32 / (2.0 * s.ban_kinh);
        // bóng của cảnh đứng yên chỉ tính một lần
        let tinh = ds.iter().find(|c| c.tinh);
        let khoa = tinh
            .map(|c| (Rc::as_ptr(&c.l) as usize, c.l.t.len(), (s.ban_kinh * 97.0 + lz[0] * 1e4) as i32 as u32))
            .unwrap_or((0, 0, 0));
        if khoa != self.khoa || self.tinh.is_empty() {
            self.sm.clear();
            self.sm.resize(NB * NB, -1e9);
            if let Some(c) = tinh {
                self.bong(c, &lx, &ly, &lz, s, kb);
            }
            self.tinh.clone_from(&self.sm);
            self.khoa = khoa;
        } else {
            self.sm.clone_from(&self.tinh);
        }
        for c in ds.iter().filter(|c| c.che && !c.tinh && c.mo >= 1.0) {
            self.bong(c, &lx, &ly, &lz, s, kb);
        }
        let mut v = Ve {
            px: g.px(),
            z: &mut self.z,
            id: &mut self.id,
            tg: &mut self.tg,
            sm: &self.sm,
            w,
            h,
            cam: *cam,
            s,
            lx: nhan_s(lx, kb),
            ly: nhan_s(ly, kb),
            lz,
            kb,
            bat,
        };
        // vật gần trước, cảnh sau; vật trong suốt sau cùng
        for lan in 0..2 {
            for (j, c) in ds.iter().enumerate().rev().filter(|(_, c)| (c.mo >= 1.0) == (lan == 0)) {
                let p = c.m.phap();
                self.d.clear();
                self.n.clear();
                self.d.extend(c.l.d.iter().map(|d| c.m.d(d.p)));
                self.n.extend(c.l.d.iter().map(|d| donvi([cham(p[0], d.n), cham(p[1], d.n), cham(p[2], d.n)])));
                let lat = {
                    let m = &c.m.0;
                    let r = |i: usize| [m[i][0], m[i][1], m[i][2]];
                    cham(cheo(r(0), r(1)), r(2)) < 0.0
                };
                let ap = c.anh.as_ref().map(|a| a.pxr());
                for t in &c.l.t {
                    let i = t.i.map(|i| i as usize);
                    let i = if lat { [i[0], i[2], i[1]] } else { i };
                    v.tam_giac(
                        c,
                        j as u32,
                        ap,
                        t,
                        [self.d[i[0]], self.d[i[1]], self.d[i[2]]],
                        [self.n[i[0]], self.n[i[1]], self.n[i[2]]],
                        [c.l.d[i[0]].uv, c.l.d[i[1]].uv, c.l.d[i[2]].uv],
                    );
                }
            }
            if lan == 0 {
                v.to_mau(ds);
            }
        }
    }
    fn bong(&mut self, c: &Cai, lx: &V3, ly: &V3, lz: &V3, s: &Sang, kb: f32) {
        self.d.clear();
        self.n.clear();
        let n2 = NB as f32 / 2.0;
        self.n.extend(c.l.d.iter().map(|d| c.m.d(d.p)));
        self.d.extend(self.n.iter().map(|q| {
            let p = tru(*q, s.tam);
            [cham(p, *lx) * kb + n2, cham(p, *ly) * kb + n2, cham(p, *lz)]
        }));
        let ap = c.anh.as_ref().map(|a| a.pxr());
        for t in &c.l.t {
            let i = t.i.map(|i| i as usize);
            if i.iter().all(|i| self.n[*i][1] < 0.06) {
                continue;
            }
            let [a, b, e] = i.map(|i| self.d[i]);
            let (x0, x1) = (a[0].min(b[0]).min(e[0]), a[0].max(b[0]).max(e[0]));
            let (y0, y1) = (a[1].min(b[1]).min(e[1]), a[1].max(b[1]).max(e[1]));
            if x1 < 0.0 || y1 < 0.0 || x0 >= NB as f32 || y0 >= NB as f32 {
                continue;
            }
            let ar = (b[0] - a[0]) * (e[1] - a[1]) - (e[0] - a[0]) * (b[1] - a[1]);
            if ar.abs() < 1e-6 {
                continue;
            }
            let q = 1.0 / ar;
            let alp = t.v == cl::ANH && c.anh.is_some() && c.mau.is_none();
            let d = Dung {
                x: a[0],
                y: a[1],
                d1x: (e[1] - a[1]) * q,
                d1y: -(e[0] - a[0]) * q,
                d2x: -(b[1] - a[1]) * q,
                d2y: (b[0] - a[0]) * q,
                gz: [a[2], b[2] - a[2], e[2] - a[2]],
                gp: [[0.0; 3]; 3],
                gn: [[0.0; 3]; 3],
                gu: [[0.0; 3]; 2],
                n: [0.0; 3],
                m: [0.0; 3],
                goc: 0,
                cai: 0,
                v: 0,
                phang: false,
                lat: false,
            };
            let (yi0, yi1) = (y0.max(0.0) as usize, (y1.min(NB as f32 - 1.0)) as usize);
            let (xi0, xi1) = (x0.max(0.0) as usize, (x1.min(NB as f32 - 1.0)) as usize + 1);
            for y in yi0..=yi1 {
                let Some((xa, xb, r1, r2)) = khoang(&d, y as f32 + 0.5 - a[1], xi0, xi1) else { continue };
                let px = xa as f32 + 0.5 - a[0];
                let (w1, w2) = (r1 + d.d1x * px, r2 + d.d2x * px);
                let z0 = d.gz[0] + d.gz[1] * w1 + d.gz[2] * w2;
                let dz = d.gz[1] * d.d1x + d.gz[2] * d.d2x;
                let hg = &mut self.sm[y * NB + xa..=y * NB + xb];
                if alp {
                    let u = t.i.map(|i| c.l.d[i as usize].uv);
                    for (j, o) in hg.iter_mut().enumerate() {
                        let j = j as f32;
                        let (w1, w2) = (w1 + d.d1x * j, w2 + d.d2x * j);
                        let f = |k: usize| u[0][k] + (u[1][k] - u[0][k]) * w1 + (u[2][k] - u[0][k]) * w2;
                        let z = z0 + dz * j;
                        if z > *o && lay_anh(c.anh.as_ref().unwrap(), ap.unwrap(), f(0), f(1), true).1 >= 0.5 {
                            *o = z;
                        }
                    }
                } else {
                    for (j, o) in hg.iter_mut().enumerate() {
                        let z = z0 + dz * j as f32;
                        *o = if z > *o { z } else { *o };
                    }
                }
            }
        }
    }
}
#[derive(Clone, Copy)]
struct Dd {
    c: V3,
    p: V3,
    n: V3,
    uv: [f32; 2],
}
impl Ve<'_> {
    #[allow(clippy::too_many_arguments)]
    fn tam_giac(&mut self, c: &Cai, j: u32, ap: Option<&[u32]>, t: &Tg, p: [V3; 3], n: [V3; 3], uv: [[f32; 2]; 3]) {
        let gan = 0.12;
        let mut d: [Dd; 3] = std::array::from_fn(|i| {
            let q = tru(p[i], self.cam.vt);
            Dd {
                c: [cham(q, self.cam.phai), cham(q, self.cam.len), cham(q, self.cam.truoc)],
                p: p[i],
                n: n[i],
                uv: uv[i],
            }
        });
        let sau = d.iter().filter(|a| a.c[2] < gan).count();
        if sau == 3 {
            return;
        }
        if sau == 0 {
            return self.manh(c, j, ap, t, &d);
        }
        let cat = |a: &Dd, b: &Dd| {
            let k = (gan - a.c[2]) / (b.c[2] - a.c[2]);
            Dd {
                c: lv(a.c, b.c, k),
                p: lv(a.p, b.p, k),
                n: lv(a.n, b.n, k),
                uv: [a.uv[0] + (b.uv[0] - a.uv[0]) * k, a.uv[1] + (b.uv[1] - a.uv[1]) * k],
            }
        };
        if sau == 1 {
            while d[0].c[2] >= gan {
                d.rotate_left(1);
            }
            let (a, b) = (cat(&d[0], &d[1]), cat(&d[0], &d[2]));
            self.manh(c, j, ap, t, &[a, d[1], d[2]]);
            self.manh(c, j, ap, t, &[a, d[2], b]);
        } else {
            while d[0].c[2] < gan {
                d.rotate_left(1);
            }
            let (a, b) = (cat(&d[1], &d[0]), cat(&d[2], &d[0]));
            self.manh(c, j, ap, t, &[d[0], a, b]);
        }
    }
    /// Chiếu một tam giác và ghi độ sâu; vật trong suốt thì tô luôn
    fn manh(&mut self, c: &Cai, j: u32, ap: Option<&[u32]>, t: &Tg, d: &[Dd; 3]) {
        let cam = &self.cam;
        let (w, h) = (self.w as f32, self.h as f32);
        let mut s = [[0.0f32; 3]; 3];
        for i in 0..3 {
            let iz = 1.0 / d[i].c[2];
            let (mut x, mut y) = (cam.cx + cam.f * d[i].c[0] * iz, cam.cy - cam.f * d[i].c[1] * iz);
            if self.s.vuong {
                x = x.round();
                y = y.round();
            }
            s[i] = [x, y, iz];
        }
        let ar = (s[1][0] - s[0][0]) * (s[2][1] - s[0][1]) - (s[2][0] - s[0][0]) * (s[1][1] - s[0][1]);
        let hai_mat = c.mo < 1.0 || t.v == cl::SANG;
        if ar >= 0.0 && !hai_mat {
            return;
        }
        if ar.abs() < 1e-5 {
            return;
        }
        let (x0, x1) = (s[0][0].min(s[1][0]).min(s[2][0]).max(0.0), s[0][0].max(s[1][0]).max(s[2][0]).min(w));
        let (y0, y1) = (s[0][1].min(s[1][1]).min(s[2][1]).max(0.0), s[0][1].max(s[1][1]).max(s[2][1]).min(h));
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let (yi0, yi1) =
            ((y0 - 0.5).ceil().max(0.0) as usize, (((y1 - 0.5).floor().max(-1.0) + 1.0) as usize).min(self.h));
        let (xi0, xi1) =
            ((x0 - 0.5).ceil().max(0.0) as usize, (((x1 - 0.5).floor().max(-1.0) + 1.0) as usize).min(self.w));
        if yi0 >= yi1 || xi0 >= xi1 {
            return;
        }
        let q = 1.0 / ar;
        let goc = c.mau.unwrap_or(t.m);
        let aff = self.s.vuong;
        let iz = [s[0][2], s[1][2], s[2][2]];
        let f3 = |a: f32, b: f32, e: f32| [a, b - a, e - a];
        let k = Dung {
            x: s[0][0],
            y: s[0][1],
            d1x: (s[2][1] - s[0][1]) * q,
            d1y: -(s[2][0] - s[0][0]) * q,
            d2x: -(s[1][1] - s[0][1]) * q,
            d2y: (s[1][0] - s[0][0]) * q,
            gz: f3(iz[0], iz[1], iz[2]),
            gp: std::array::from_fn(|k| f3(d[0].p[k] * iz[0], d[1].p[k] * iz[1], d[2].p[k] * iz[2])),
            gn: std::array::from_fn(|k| f3(d[0].n[k] * iz[0], d[1].n[k] * iz[1], d[2].n[k] * iz[2])),
            gu: std::array::from_fn(|k| {
                if aff {
                    f3(d[0].uv[k], d[1].uv[k], d[2].uv[k])
                } else {
                    f3(d[0].uv[k] * iz[0], d[1].uv[k] * iz[1], d[2].uv[k] * iz[2])
                }
            }),
            n: d[0].n,
            m: tt(goc),
            goc,
            cai: j,
            v: t.v,
            phang: d[0].n == d[1].n && d[1].n == d[2].n,
            lat: ar > 0.0,
        };
        let kin = c.mo >= 1.0;
        let so = self.tg.len() as u32 + 1;
        let duc = t.v == cl::ANH && c.anh.is_some() && c.mau.is_none();
        let dz = k.gz[1] * k.d1x + k.gz[2] * k.d2x;
        let mut co = false;
        for y in yi0..yi1 {
            let Some((xa, xb, r1, r2)) = khoang(&k, y as f32 + 0.5 - k.y, xi0, xi1) else { continue };
            let hang = y * self.w;
            let px = xa as f32 + 0.5 - k.x;
            let (w1, w2) = (r1 + k.d1x * px, r2 + k.d2x * px);
            let z0 = k.gz[0] + k.gz[1] * w1 + k.gz[2] * w2;
            co = true;
            if kin && !duc {
                let (zz, ii) = (&mut self.z[hang + xa..=hang + xb], &mut self.id[hang + xa..=hang + xb]);
                for (j, (o, i)) in zz.iter_mut().zip(ii.iter_mut()).enumerate() {
                    let z = z0 + dz * j as f32;
                    let g = z > *o;
                    *o = if g { z } else { *o };
                    *i = if g { so } else { *i };
                }
                continue;
            }
            for x in xa..=xb {
                let j = (x - xa) as f32;
                let z = z0 + dz * j;
                let o = hang + x;
                if z <= self.z[o] {
                    continue;
                }
                let (w1, w2) = (w1 + k.d1x * j, w2 + k.d2x * j);
                if kin {
                    let e = 1.0 / z;
                    let g = |g: &V3| {
                        let v = g[0] + g[1] * w1 + g[2] * w2;
                        if aff {
                            v
                        } else {
                            v * e
                        }
                    };
                    if lay_anh(c.anh.as_ref().unwrap(), ap.unwrap(), g(&k.gu[0]), g(&k.gu[1]), c.tho).1 >= 0.5 {
                        self.z[o] = z;
                        self.id[o] = so;
                    }
                } else if let Some((m, al)) = self.diem(c, ap, &k, w1, w2, z) {
                    let n = mo3(self.px[o]);
                    self.px[o] = goi3(lv(n, m, al));
                }
            }
        }
        if co && kin {
            self.tg.push(k);
        }
    }
    /// Tính màu cho từng điểm nhìn thấy, mỗi điểm đúng một lần
    fn to_mau(&mut self, ds: &[Cai]) {
        let (w, h) = (self.w, self.h);
        let anh: Vec<Option<&[u32]>> = ds.iter().map(|c| c.anh.as_ref().map(|a| a.pxr())).collect();
        let bat = self.bat;
        for y in 0..h {
            let mut truoc = 0u32;
            let mut k = None;
            for x in 0..w {
                let o = y * w + x;
                let i = self.id[o];
                if i == 0 {
                    continue;
                }
                if i != truoc {
                    truoc = i;
                    k = Some(self.tg[i as usize - 1]);
                }
                let k = k.as_ref().unwrap();
                let (px, py) = (x as f32 + 0.5 - k.x, y as f32 + 0.5 - k.y);
                let (w1, w2) = (k.d1x * px + k.d1y * py, k.d2x * px + k.d2y * py);
                let c = &ds[k.cai as usize];
                if let Some((mut m, _)) = self.diem(c, anh[k.cai as usize], k, w1, w2, self.z[o]) {
                    if bat {
                        let q = [
                            [0.0, 8.0, 2.0, 10.0],
                            [12.0, 4.0, 14.0, 6.0],
                            [3.0, 11.0, 1.0, 9.0],
                            [15.0, 7.0, 13.0, 5.0],
                        ][y & 3][x & 3]
                            / 16.0
                            - 0.5;
                        let f = |v: f32| {
                            let g = v.max(0.0).sqrt() * 31.0 + q;
                            let g = g.round().clamp(0.0, 31.0) / 31.0;
                            g * g
                        };
                        m = [f(m[0]), f(m[1]), f(m[2])];
                    }
                    self.px[o] = goi3(m);
                }
            }
        }
    }
    /// Màu (tuyến tính) và độ đục tại một điểm của tam giác
    #[inline(always)]
    fn diem(&self, c: &Cai, ap: Option<&[u32]>, k: &Dung, w1: f32, w2: f32, z: f32) -> Option<(V3, f32)> {
        let st = self.s;
        let e = 1.0 / z;
        let ev = |g: &V3| (g[0] + g[1] * w1 + g[2] * w2) * e;
        let uv = if st.vuong {
            [k.gu[0][0] + k.gu[0][1] * w1 + k.gu[0][2] * w2, k.gu[1][0] + k.gu[1][1] * w1 + k.gu[1][2] * w2]
        } else {
            [ev(&k.gu[0]), ev(&k.gu[1])]
        };
        let mut m = k.m;
        let mut tu_sang = c.sang;
        let mut al = c.mo;
        let hat = |m: &mut V3, k: f32, u: f32, v: f32, bd: f32| {
            let g = (1.6 - e * 0.05).clamp(0.0, 1.0);
            let r = 1.0 + (bm((u * k).floor() as i32, (v * k).floor() as i32) - 0.55) * bd * g;
            *m = nhan_s(*m, r)
        };
        match k.v {
            cl::HAT => hat(&mut m, 16.0, uv[0], uv[1], 0.42),
            cl::THO => hat(&mut m, 7.0, uv[0], uv[1], 0.4),
            cl::LA => {
                let r = bm((uv[0] * 8.0).floor() as i32, (uv[1] * 8.0).floor() as i32);
                m = nhan_s(m, 0.55 + r * 0.8);
            }
            cl::CO => {
                let v = uv[1];
                let r = bm((uv[0] * 16.0).floor() as i32, 7);
                if v > 0.18 + r * 0.14 {
                    m = tt(0x8a5f3c);
                }
                hat(&mut m, 16.0, uv[0], v, 0.42);
            }
            cl::VAN => {
                let v = chia(uv[1] * 4.0);
                hat(&mut m, 16.0, uv[0] * 0.3, uv[1], 0.3);
                if v < 0.09 {
                    m = nhan_s(m, 0.55);
                }
            }
            cl::GACH => {
                let r = (uv[1] * 4.0).floor();
                let u = chia(uv[0] * 2.0 + if r as i32 & 1 == 1 { 0.5 } else { 0.0 });
                if chia(uv[1] * 4.0) < 0.13 || u < 0.07 {
                    m = nhan_s(m, 1.7);
                } else {
                    hat(&mut m, 8.0, uv[0], uv[1], 0.3);
                }
            }
            cl::KINH_DEM | cl::KINH => {
                let (u, v) = (uv[0] * 1.6, uv[1] * 1.25);
                if (0.24..0.78).contains(&chia(u)) && (0.24..0.74).contains(&chia(v)) {
                    let r = bm(u.floor() as i32 + (k.goc & 255) as i32, v.floor() as i32 + 31);
                    if k.v == cl::KINH {
                        m = lv(tt(0x8fc4e6), tt(0xdff2ff), r * 0.7);
                    } else if r > 0.45 {
                        m = lv(tt(0xffc56a), tt(0xffe9b0), r);
                        tu_sang = 1.0;
                    } else {
                        m = nhan_s(m, 0.35);
                    }
                }
            }
            cl::DUONG => {
                let (u, v) = (uv[0], uv[1]);
                if u.abs() < 0.06 && v.rem_euclid(2.4) < 1.3 {
                    m = tt(0xf2e6b8);
                }
                hat(&mut m, 12.0, u, v, 0.16);
            }
            cl::O_VUONG => {
                let (i, j) = (uv[0].floor(), uv[1].floor());
                if (i as i32 + j as i32) & 1 == 1 {
                    m = nhan_s(m, 0.8);
                }
                if uv[0] - i < 0.03 || uv[1] - j < 0.03 {
                    m = nhan_s(m, 0.8);
                }
            }
            cl::NUOC => {
                let r = (uv[0] * 3.0 + (uv[1] * 5.0).sin()).sin() * (uv[1] * 7.0).sin();
                m = nhan_s(m, 1.0 + r * 0.12);
            }
            cl::SANG => tu_sang = 1.0,
            cl::SOC => {
                if chia(uv[1]) > 0.5 {
                    m = tt(0xf6f6f6);
                }
            }
            cl::ANH => {
                if let (Some(a), Some(p)) = (c.anh.as_deref(), ap) {
                    let (q, k) = lay_anh(a, p, uv[0], uv[1], c.tho);
                    if c.mau.is_none() {
                        if k < 0.5 {
                            if al < 1.0 {
                                return None;
                            }
                            return Some((lv(q, m, 0.0), 1.0));
                        }
                        m = q;
                        if al < 1.0 {
                            al *= k;
                        }
                    } else if k > 0.0 {
                        m = lv(m, q, k);
                    }
                }
            }
            _ => {}
        }
        let mut kq = m;
        if tu_sang < 1.0 {
            let p = [ev(&k.gp[0]), ev(&k.gp[1]), ev(&k.gp[2])];
            let l = st.huong;
            let mut n = if k.phang { k.n } else { donvi([ev(&k.gn[0]), ev(&k.gn[1]), ev(&k.gn[2])]) };
            if k.lat {
                n = nhan_s(n, -1.0);
            }
            let nl = cham(n, l);
            let tb = if nl > 0.0 { self.to_bong(p, n) } else { 0.0 };
            let g = n[1] * 0.5 + 0.5;
            let mut a = lv(st.dat, st.troi, g);
            if tb > 0.0 {
                a = cong(a, nhan_s(st.nang, nl * tb));
            }
            for (q, mm, r) in &st.den {
                let v = tru(*q, p);
                let l2 = cham(v, v);
                let r2 = r * r;
                if l2 < r2 {
                    let il = 1.0 / l2.sqrt().max(0.05);
                    let x = 1.0 - l2 / r2;
                    let k = (cham(n, v) * il * 0.7 + 0.3).max(0.0) * x * x;
                    a = cong(a, nhan_s(*mm, k));
                }
            }
            kq = [m[0] * a[0], m[1] * a[1], m[2] * a[2]];
            let sp = st.bong * c.bong;
            let ria = st.ria[0] > 0.0;
            if (sp > 0.0 && tb > 0.0) || ria {
                let v = donvi(tru(self.cam.vt, p));
                if sp > 0.0 && tb > 0.0 {
                    let hf = donvi(cong(v, l));
                    let k = cham(n, hf);
                    if k > 0.55 {
                        let k = k / (st.sac - st.sac * k + k);
                        let k = k * k;
                        kq = cong(kq, nhan_s(st.nang, k * sp * tb));
                    }
                }
                if ria {
                    let r = 1.0 - cham(n, v).max(0.0);
                    let r = r * r * r;
                    kq = cong(kq, nhan_s(st.ria, r * c.bong));
                }
            }
            if tu_sang > 0.0 {
                kq = lv(kq, m, tu_sang);
            }
        }
        if e > st.s0 && !(k.v == cl::SANG && c.mo < 1.0) {
            let k = ((e - st.s0) / (st.s1 - st.s0)).min(1.0);
            let k = k * (2.0 - k);
            kq = lv(kq, st.suong, k);
        }
        Some((kq, al))
    }
    /// Phần nắng chiếu tới điểm `p`: 0 là trong bóng
    #[inline(always)]
    fn to_bong(&self, p: V3, n: V3) -> f32 {
        let s = self.s;
        let q = tru(cong(p, nhan_s(n, 1.6 / self.kb)), s.tam);
        let n2 = NB as f32 / 2.0;
        let (x, y, z) = (cham(q, self.lx) + n2, cham(q, self.ly) + n2, cham(q, self.lz) + 1.2 / self.kb);
        if !(x >= 4.0 && y >= 4.0 && x <= NB as f32 - 5.0 && y <= NB as f32 - 5.0) {
            return 1.0;
        }
        let (xi, yi) = (x as usize, y as usize);
        if s.mem == 0 {
            return if self.sm[yi * NB + xi] > z { 0.0 } else { 1.0 };
        }
        let r = s.mem as usize;
        let (i0, i1, j0, j1) = (xi - r, xi + r, yi - r, yi + r);
        let f = |j: usize, i: usize| self.sm[j * NB + i] <= z;
        // bốn góc và giữa cùng sáng hoặc cùng tối thì khỏi lấy trung bình
        let (a, b, c, d, e) = (f(j0, i0), f(j0, i1), f(j1, i0), f(j1, i1), f(yi, xi));
        if a == b && b == c && c == d && d == e {
            return if a { 1.0 } else { 0.0 };
        }
        let (fx, fy) = (x - xi as f32, y - yi as f32);
        let (mut t, mut k) = (0.0, 0.0);
        for j in j0..=j1 {
            let wy = if j == j0 {
                1.0 - fy
            } else if j == j1 {
                fy
            } else {
                1.0
            };
            for i in i0..=i1 {
                let wx = if i == i0 {
                    1.0 - fx
                } else if i == i1 {
                    fx
                } else {
                    1.0
                };
                let w = wx * wy;
                k += w;
                if f(j, i) {
                    t += w;
                }
            }
        }
        t / k
    }
}
/// Làm mịn mép răng cưa theo độ sáng
pub fn min_mep(g: &mut Tam) {
    let (w, h) = (g.w as usize, g.h as usize);
    if w < 8 || h < 8 {
        return;
    }
    let s: Vec<u32> = g.pxr().to_vec();
    let l: Vec<u8> =
        s.iter().map(|p| (((p & 255) * 77 + (p >> 8 & 255) * 150 + (p >> 16 & 255) * 29) >> 8) as u8).collect();
    let o = g.px();
    for y in 1..h - 1 {
        let r = y * w;
        for x in 1..w - 1 {
            let i = r + x;
            let (m, n, k, e, t) = (l[i] as i32, l[i - w] as i32, l[i + w] as i32, l[i + 1] as i32, l[i - 1] as i32);
            let hi = m.max(n).max(k).max(e).max(t);
            let lo = m.min(n).min(k).min(e).min(t);
            let rg = hi - lo;
            if rg < 14.max(hi / 8) {
                continue;
            }
            let (nw, ne, sw, se) = (l[i - w - 1] as i32, l[i - w + 1] as i32, l[i + w - 1] as i32, l[i + w + 1] as i32);
            let ng = (n + k - 2 * m).abs() * 2 + (ne + se - 2 * e).abs() + (nw + sw - 2 * t).abs();
            let do_ = (e + t - 2 * m).abs() * 2 + (ne + nw - 2 * n).abs() + (se + sw - 2 * k).abs();
            let ngang = ng >= do_;
            let (a, b, bu, doc) = if ngang { (n, k, w as isize, 1isize) } else { (t, e, 1isize, w as isize) };
            let (ga, gb) = ((a - m).abs(), (b - m).abs());
            let (dau, gr, ke) = if ga >= gb { (-bu, ga, a) } else { (bu, gb, b) };
            let tb = (m + ke) / 2;
            let gh = (gr / 4).max(1);
            let dv = |st: isize| {
                let mut p = i as isize;
                let mut c = 0;
                loop {
                    p += doc * st;
                    c += 1;
                    let q = p + dau;
                    if c > 9 || p < 1 || q < 1 || p as usize >= w * h - 1 || q as usize >= w * h - 1 {
                        return (c, 0);
                    }
                    let d = (l[p as usize] as i32 + l[q as usize] as i32) / 2 - tb;
                    if d.abs() >= gh {
                        return (c, d);
                    }
                }
            };
            let ((c1, d1), (c2, d2)) = (dv(-1), dv(1));
            let (c, d) = if c1 < c2 { (c1, d1) } else { (c2, d2) };
            let mut bl = if (d < 0) == (m - tb < 0) || d == 0 { 0.0 } else { 0.5 - c as f32 / (c1 + c2) as f32 };
            let av = (2 * (n + k + e + t) + nw + ne + sw + se) as f32 / 12.0;
            let sb = ((av - m as f32).abs() / rg as f32).min(1.0);
            let sb = sb * sb * (3.0 - 2.0 * sb);
            bl = bl.max(sb * sb * 0.7);
            if bl > 0.02 {
                o[i] = tron2(s[i], s[(i as isize + dau) as usize], (bl * 256.0) as u32);
            }
        }
    }
}
