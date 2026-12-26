//! Các dạng 3D: dựng thế giới, nhân vật và đồ vật rồi giao cho máy vẽ 3D.
//! Bố cục 2D dùng lại nguyên vẹn: toạ độ trên khung hình được chiếu ngược vào thế giới 3D.
use crate::{
    ba_may::*,
    co::{self, Khung},
    duong::*,
    hinh::Hinh,
    kieu::*,
    mau::*,
    nguoi::{self, Vai, KN},
    nhip::*,
    san::*,
    tam::*,
};
use std::{
    cell::RefCell,
    collections::HashMap,
    rc::Rc,
    sync::Arc,
};
type RL = Rc<Luoi>;
const ID: Transform = Transform { sx: 1.0, kx: 0.0, ky: 0.0, sy: 1.0, tx: 0.0, ty: 0.0 };
/// Khoảng cách máy ảnh tới sân diễn (đơn vị thế giới); 1 đơn vị = 340u điểm ảnh
const XA: f32 = 7.0;
#[derive(Clone, Copy, PartialEq)]
pub enum Goc3 {
    Dung,
    Cao,
    Dat,
}
/// Đồ vật, nhân vật được đặt trong cảnh theo toạ độ khung hình
pub struct DatVat {
    pub hi: Arc<Hinh>,
    pub x: f32,
    pub y: f32,
    pub co: f32,
    pub luc: f32,
    pub lac: Lac,
    pub j: usize,
}
pub struct DatNguoi {
    pub vai: Rc<Vai>,
    pub j: usize,
    pub x: f32,
    pub y: f32,
    pub s: f32,
    pub luc: f32,
    pub hien: bool,
    pub lat: bool,
    pub dang: String,
    pub mat: String,
    pub noi: bool,
    pub cam: Option<Arc<Hinh>>,
}
pub struct DatCot {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub mau: Mau,
    pub luc: f32,
}
pub struct DatDuong {
    pub p: Vec<(f32, f32)>,
    pub toi: Rc<dyn Fn(f32) -> f32>,
    pub di: Option<Arc<Hinh>>,
    pub vai: Option<Rc<Vai>>,
    pub diem: Vec<(f32, f32, f32)>,
}
#[derive(Default)]
pub struct Ba3 {
    pub vat: Vec<DatVat>,
    pub nguoi: Vec<DatNguoi>,
    pub cot: Vec<DatCot>,
    pub vang: Vec<(f32, f32, f32, f32)>,
    pub duong: Option<DatDuong>,
    pub che: Vec<(f32, f32, f32, f32)>,
    pub dam: Option<(String, String, bool)>,
    pub dat: bool,
}
impl Ba3 {
    pub fn bi_che(&self, x: f32, y: f32) -> bool {
        self.che.iter().any(|r| x > r.0 && x < r.2 && y > r.1 && y < r.3)
    }
}
/// Hình 2D đã dựng thành khối
pub struct HinhBa {
    pub l: RL,
    pub anh: Option<Rc<Tam>>,
    pub tho: bool,
}
/// Thế giới đã dựng của một nơi
pub struct Gioi {
    pub l: RL,
    pub trong: Vec<Cai>,
    pub sang: Sang,
    pub tren: Mau,
    pub duoi: Mau,
    pub sao: bool,
    pub mat: Option<(f32, f32, f32, Mau)>,
    pub trong_nha: bool,
}
#[derive(Default)]
pub struct Kho3 {
    hinh: RefCell<HashMap<String, Rc<HinhBa>>>,
    gioi: RefCell<Vec<(String, Rc<Gioi>)>>,
    may: RefCell<May3>,
    dem: RefCell<Tam3>,
    bo: RefCell<Option<Rc<Bo>>>,
    bo_thua: RefCell<Option<Rc<Bo>>>,
}
#[derive(Default)]
struct Tam3(Option<Tam>);

pub fn la_khoi(b: Ba) -> bool {
    matches!(b, Ba::Khoi | Ba::KhoiDem)
}
fn u32m(m: Mau) -> u32 {
    let f = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    f(m.r) << 16 | f(m.g) << 8 | f(m.b)
}

// ───────────── Máy ảnh ─────────────
/// Máy ảnh gốc của một cảnh; bố cục 2D được chiếu ngược qua máy này
pub fn cam_goc(b: Ba, kh: Khung, g: Goc3) -> Cam {
    let u = kh.u;
    let f = 340.0 * u * XA;
    let (cx, cy) = (kh.w / 2.0, kh.h / 2.0);
    let _ = b;
    match g {
        Goc3::Dat => {
            let cui: f32 = 0.98;
            let xa = XA * 1.06;
            Cam::moi(xa * cui.cos(), xa * cui.sin(), 0.0, cui, 0.0, f, cx, cy)
        }
        _ => {
            let chan = kh.g + 40.0 * u - cy;
            let cui = if g == Goc3::Cao {
                0.5
            } else if kh.doc {
                0.075
            } else {
                0.03
            };
            let al = cui + (chan / f).atan();
            let xa = XA * al.cos().max(0.6);
            Cam::moi(xa, xa * al.tan(), 0.0, cui, 0.0, f, cx, cy)
        }
    }
}
/// Máy ảnh lúc `t`: tiến, lùi, vòng quanh theo cách quay đã chọn
pub fn cam_luc(c: &Cam, kh: Khung, a: f32, kieu: &str, i: usize, t: f32, dai: f32, g: Goc3) -> Cam {
    let p = kep(t / dai.max(0.5));
    let p = lerp(p, em(p), 0.5);
    let kieu = if kieu.is_empty() || kieu == "tu" { ["vao", "phai", "ra", "trai"][i % 4] } else { kieu };
    let (mut z, mut y) = (1.0, 0.0);
    let (mut rx, mut ry) = (0.0, 0.0);
    match kieu {
        "ra" => {
            z = 1.0 + 0.09 * a * (1.0 - p);
            y = 0.05 * a;
        }
        "trai" => {
            y = lerp(0.13, -0.11, p) * a;
            z = 1.03;
        }
        "phai" => {
            y = lerp(-0.13, 0.11, p) * a;
            z = 1.03;
        }
        "rung" => {
            let r = (1.0 - t / 0.7).max(0.0) * 26.0 * kh.u;
            rx = (t * 71.0).sin() * r;
            ry = (t * 57.0 + 1.0).sin() * r;
            z = 1.02 + 0.05 * p;
        }
        "dung" => {}
        _ => {
            z = 1.0 + 0.1 * a * p;
            y = -0.05 * a;
        }
    }
    if g == Goc3::Dat {
        y *= 0.7;
    }
    let y = y + (t * 0.5).sin() * 0.008;
    let xa = (c.vt[0] * c.vt[0] + c.vt[2] * c.vt[2]).sqrt() / z;
    let tam_y = 0.9;
    let cao = if g == Goc3::Dung { tam_y + (c.vt[1] - tam_y) / z } else { c.vt[1] / z };
    let cui = (-c.truoc[1]).asin();
    Cam::moi(xa, cao, y, cui, 0.0, c.f, c.cx + rx, c.cy + ry)
}

// ───────────── Thợ xây: mỗi dạng 3D dựng cùng một món theo chất riêng ─────────────
struct Xay {
    b: Ba,
    l: Luoi,
    r: Hat,
    den: Vec<(V3, V3, f32)>,
    trong: Vec<Cai>,
    stud: bool,
}
impl Xay {
    fn mm(&self, m: u32) -> u32 {
        match self.b {
            Ba::ThanhPho => u32m(h(m).tron(h(0xf2f4f7), 0.86)),
            Ba::Dochoi => u32m(h(m).satu(1.35, 0.03)),
            Ba::KhoiDem => u32m(h(m).tron(h(0x2a2050), 0.35)),
            Ba::Ps1 => u32m(h(m).satu(0.8, -0.05)),
            Ba::Ps2 => u32m(h(m).tron(h(0x3a2a6a), 0.3)),
            Ba::Khoi => u32m(h(m).satu(1.1, -0.02)),
            _ => m,
        }
    }
    fn cl(&self) -> u8 {
        if la_khoi(self.b) {
            cl::HAT
        } else if self.b == Ba::Ps1 {
            cl::THO
        } else {
            cl::TRON
        }
    }
    /// Khối hộp, giữa đáy tại (x, y, z)
    fn k(&mut self, x: f32, y: f32, z: f32, w: f32, hh: f32, d: f32, m: u32) {
        let c = self.cl();
        self.kv(x, y, z, w, hh, d, m, c)
    }
    #[allow(clippy::too_many_arguments)]
    fn kv(&mut self, x: f32, y: f32, z: f32, w: f32, hh: f32, d: f32, m: u32, v: u8) {
        let m = self.mm(m);
        let bo = matches!(self.b, Ba::Dochoi | Ba::Nha | Ba::Bong)
            && v == cl::TRON
            && w.min(hh).min(d) > 0.05
            && w.max(d) < 5.0;
        if bo {
            let r: f32 = if self.b == Ba::Dochoi { 0.07 } else { 0.05 };
            let g = Luoi::hop_bo(w, hh, d, r.min(w.min(hh).min(d) * 0.4), 2, m);
            self.l.them(&g, &Mt::ID.di(x, y + hh / 2.0, z));
            if self.b == Ba::Dochoi && self.stud && w >= 0.5 && d >= 0.4 {
                self.nut(x, y + hh, z, w, d, m);
            }
        } else {
            let tr = if matches!(v, cl::KINH | cl::KINH_DEM | cl::CO | cl::GACH) { self.cl() } else { v };
            let mt = if v == cl::CO { self.mm(0x6fb544) } else { m };
            self.l.hop(
                [x, y, z],
                [w, hh, d],
                [if v == cl::KINH || v == cl::KINH_DEM { u32m(h(m).toi(0.25)) } else { mt }, m, m, m, m, m],
                [tr, tr, v, v, v, v],
            );
        }
    }
    /// Các nút tròn trên mặt khối đồ chơi
    fn nut(&mut self, x: f32, y: f32, z: f32, w: f32, d: f32, m: u32) {
        let b = 0.42;
        let (a, c) = (((w / b) as i32).min(8), ((d / b) as i32).min(8));
        let g = Luoi::tru(0.12, 0.12, 0.07, 10, m);
        for i in 0..a {
            for j in 0..c {
                self.l.them(
                    &g,
                    &Mt::ID.di(x + (i as f32 - (a - 1) as f32 / 2.0) * b, y, z + (j as f32 - (c - 1) as f32 / 2.0) * b),
                );
            }
        }
    }
    /// Khối cầu dẹt
    fn c(&mut self, x: f32, y: f32, z: f32, r: f32, m: u32) {
        self.ce(x, y, z, [r, r, r], m, false)
    }
    fn ce(&mut self, x: f32, y: f32, z: f32, r: V3, m: u32, la: bool) {
        let mm = self.mm(m);
        if la_khoi(self.b) {
            let v = if la { cl::LA } else { cl::HAT };
            for (a, b, c) in [(1.0, 0.62, 0.72), (0.72, 1.0, 0.62), (0.62, 0.72, 1.0)] {
                let k = [2.0 * r[0] * a, 2.0 * r[1] * b, 2.0 * r[2] * c];
                self.l.hop([x, y - k[1] / 2.0, z], k, [mm; 6], [v; 6]);
            }
            return;
        }
        let n = match self.b {
            Ba::Ps1 => 7,
            Ba::Ps2 => 10,
            _ => 18,
        };
        let g = Luoi::cau(1.0, n, mm);
        let g = if self.b == Ba::Ps1 || self.b == Ba::ThanhPho { g.phang() } else { g };
        let g = if self.b == Ba::Ps1 { g.son(mm, cl::THO) } else { g };
        self.l.them(&g, &Mt::ID.di(x, y, z).co(r[0], r[1], r[2]));
    }
    /// Trụ hoặc nón đứng
    fn t(&mut self, x: f32, y: f32, z: f32, r0: f32, r1: f32, hh: f32, m: u32) {
        let mm = self.mm(m);
        if la_khoi(self.b) {
            if (r0 - r1).abs() < 0.3 * r0.max(r1) {
                let r = (r0 + r1) * 0.9;
                self.l.hop([x, y, z], [r, hh, r], [mm; 6], [cl::HAT; 6]);
            } else {
                let n = 4;
                for i in 0..n {
                    let r = lerp(r0, r1, (i as f32 + 0.3) / n as f32) * 1.8;
                    self.l.hop([x, y + hh * i as f32 / n as f32, z], [r, hh / n as f32, r], [mm; 6], [cl::HAT; 6]);
                }
            }
            return;
        }
        let n = match self.b {
            Ba::Ps1 => 6,
            Ba::Ps2 => 8,
            _ => 16,
        };
        let g = Luoi::tru(r0, r1, hh, n, mm);
        let g = if self.b == Ba::Ps1 { g.phang().son(mm, cl::THO) } else { g };
        self.l.them(&g, &Mt::ID.di(x, y, z));
    }
    /// Mặt phát sáng
    fn s(&mut self, x: f32, y: f32, z: f32, w: f32, hh: f32, d: f32, m: u32) {
        self.l.hop([x, y, z], [w, hh, d], [m; 6], [cl::SANG; 6])
    }
    fn cay(&mut self, x: f32, z: f32, y: f32, s: f32, m: u32, thong: bool) {
        if la_khoi(self.b) {
            self.k(x, y, z, 0.5, s * 0.5, 0.5, 0x7a5535);
            if thong {
                for i in 0..4 {
                    let r = s * (0.62 - i as f32 * 0.14);
                    self.l.hop([x, y + s * (0.32 + i as f32 * 0.2), z], [r, s * 0.13, r], [self.mm(m); 6], [cl::LA; 6]);
                }
            } else {
                let mm = self.mm(m);
                self.l.hop([x, y + s * 0.42, z], [s * 0.66, s * 0.28, s * 0.66], [mm; 6], [cl::LA; 6]);
                self.l.hop([x, y + s * 0.68, z], [s * 0.42, s * 0.22, s * 0.42], [mm; 6], [cl::LA; 6]);
            }
            return;
        }
        self.t(x, y, z, s * 0.07, s * 0.05, s * 0.5, 0x8a5a3a);
        if thong {
            for i in 0..3 {
                let i = i as f32;
                self.t(x, y + s * (0.3 + i * 0.22), z, s * (0.34 - i * 0.08), 0.01, s * 0.34, m);
            }
        } else {
            self.ce(x, y + s * 0.72, z, [s * 0.34, s * 0.32, s * 0.34], m, true);
            self.ce(x - s * 0.2, y + s * 0.56, z + s * 0.08, [s * 0.22, s * 0.2, s * 0.22], m, true);
            self.ce(x + s * 0.22, y + s * 0.58, z, [s * 0.23, s * 0.2, s * 0.22], m, true);
        }
    }
    fn dua(&mut self, x: f32, z: f32, y: f32, s: f32) {
        for i in 0..5 {
            let q = i as f32 / 5.0;
            self.t(x + q * q * s * 0.18, y + q * s * 0.9, z, s * 0.045, s * 0.04, s * 0.2, 0x9a6b43);
        }
        let (cx, cy) = (x + s * 0.2, y + s * 0.92);
        let khoi = la_khoi(self.b);
        let m = self.mm(0x3f9a4a);
        let v = if khoi { cl::LA } else { self.cl() };
        let n = if khoi { 4 } else { 7 };
        for i in 0..n {
            let a = i as f32 * TAU / n as f32 + if khoi { 0.0 } else { 0.3 };
            let (sn, cs) = a.sin_cos();
            let d = |q: f32| [cx + cs * q * s * 0.5, cy + (0.06 + q * 0.12 - q * q * 0.34) * s, z + sn * q * s * 0.5];
            for j in 0..4 {
                let (q0, q1) = (j as f32 / 4.0, (j + 1) as f32 / 4.0);
                if khoi {
                    let p = d((q0 + q1) / 2.0);
                    self.l.hop(p, [s * 0.15, s * 0.07, s * 0.15], [m; 6], [v; 6]);
                } else {
                    let mut g = Luoi::default();
                    let w = s * 0.17 * (1.0 - (q0 - 0.3).abs() * 0.9);
                    g.hop([0.0, 0.0, 0.0], [w, 1.04, s * 0.02], [m; 6], [v; 6]);
                    let mm = Mt::doc(d(q0), d(q1));
                    self.l.them(&g, &mm);
                }
            }
        }
    }
    fn nha(&mut self, x: f32, z: f32, w: f32, hh: f32, d: f32, m: u32, mai: bool, dem: bool) {
        let v = if dem { cl::KINH_DEM } else { cl::KINH };
        if self.b == Ba::Dochoi {
            self.k(x, 0.0, z, w, hh, d, m);
            let n = (hh / 0.9) as i32;
            for i in 0..n {
                for j in -1..=1 {
                    let mm = if dem { 0xffd98a } else { 0x9fd8f5 };
                    let g = Luoi::hop_bo(w * 0.2, 0.42, 0.05, 0.02, 2, mm);
                    self.l.them(&g, &Mt::ID.di(x + j as f32 * w * 0.29, 0.6 + i as f32 * 0.9, z + d / 2.0 + 0.02));
                }
            }
        } else {
            let c = m;
            self.kv(x, 0.0, z, w, hh, d, c, v);
        }
        if mai {
            if self.b == Ba::ThanhPho {
                return;
            }
            if la_khoi(self.b) {
                for i in 0..3 {
                    let q = i as f32;
                    self.k(x, hh + q * 0.4, z, w + 0.4 - q * 0.8, 0.4, d + 0.4, 0xb0503a);
                }
            } else {
                let mm = self.mm(0xc0533c);
                let (a, b, c, e) = (x - w / 2.0 - 0.15, x + w / 2.0 + 0.15, z + d / 2.0 + 0.15, z - d / 2.0 - 0.15);
                let y1 = hh + w * 0.4;
                let mut g = Luoi::default();
                g.bon(
                    [[a, hh, c], [x, y1, c], [x, y1, e], [a, hh, e]].map(|p| p),
                    [[0.0, 0.0], [1.0, 0.0], [1.0, 2.0], [0.0, 2.0]],
                    mm,
                    self.cl(),
                );
                g.bon(
                    [[x, y1, c], [b, hh, c], [b, hh, e], [x, y1, e]],
                    [[0.0, 0.0], [1.0, 0.0], [1.0, 2.0], [0.0, 2.0]],
                    mm,
                    self.cl(),
                );
                g.tam([[a, hh, c], [b, hh, c], [x, y1, c]], [[0.0; 2]; 3], self.mm(m), self.cl());
                for t in &mut g.t {
                    t.i.swap(1, 2);
                }
                let mut g2 = g.clone();
                for t in &mut g2.t {
                    t.i.swap(1, 2);
                }
                self.l.them(&g2, &Mt::ID);
            }
        }
    }
    fn den_duong(&mut self, x: f32, z: f32, sang: bool) {
        self.k(x, 0.0, z, 0.1, 2.9, 0.1, 0x3c4048);
        self.k(x - x.signum() * 0.35, 2.85, z, 0.8, 0.08, 0.1, 0x3c4048);
        let m = if sang { 0xffe0a0 } else { 0xe8ecef };
        self.s(x - x.signum() * 0.65, 2.76, z, 0.28, 0.1, 0.16, m);
        if sang && self.den.len() < 3 {
            self.den.push(([x - x.signum() * 0.65, 2.5, z + 0.1], [1.6, 1.1, 0.55], 4.6));
        }
    }
    /// Mặt đất: gần sân diễn thì phẳng, ra xa gồ lên theo `cao`
    fn dat(&mut self, m: u32, co: bool, cao: f32, lom: bool) {
        let hat = self.r.so() * 90.0;
        let f = move |x: f32, z: f32| -> f32 {
            let r = ((x / 3.4).powi(2) + ((z - 0.4) / 3.2).powi(2)).sqrt();
            let xa = ((r - 1.35) / 2.6).clamp(0.0, 1.0);
            let xa = if z > 1.5 { 0.0 } else { xa };
            let n =
                (x * 0.42 + hat).sin() * 0.5 + (z * 0.37 + hat * 1.7).cos() * 0.5 + ((x + z) * 0.21 + hat).sin() * 0.6;
            let v = (n * 0.55 + 0.5) * cao * xa * (1.0 + (-z).max(0.0) * 0.05);
            if lom {
                -v
            } else {
                v
            }
        };
        if la_khoi(self.b) {
            let v = if co { cl::CO } else { cl::HAT };
            let m = self.mm(m);
            let mt = m;
            let g = |x: i32, z: i32| f(x as f32, z as f32).round();
            for x in -11..=11 {
                for z in -22..=4 {
                    let y = g(x, z);
                    let (fx, fz) = (x as f32, z as f32);
                    let q = |a: f32, b: f32| [[0.0, b], [a, b], [a, 0.0], [0.0, 0.0]];
                    let l = &mut self.l;
                    let doi = bam(x, z) * 0.12 - 0.06;
                    let mt = u32m(h(mt).satu(1.0, doi * 0.35));
                    l.bon(
                        [
                            [fx - 0.5, y, fz + 0.5],
                            [fx + 0.5, y, fz + 0.5],
                            [fx + 0.5, y, fz - 0.5],
                            [fx - 0.5, y, fz - 0.5],
                        ],
                        [[fx, fz], [fx + 1.0, fz], [fx + 1.0, fz - 1.0], [fx, fz - 1.0]],
                        mt,
                        cl::HAT,
                    );
                    for (dx, dz) in [(0, 1), (1, 0), (-1, 0)] {
                        let y2 = g(x + dx, z + dz);
                        let c = y - y2;
                        if c > 0.0 {
                            let p = match (dx, dz) {
                                (0, 1) => [
                                    [fx - 0.5, y2, fz + 0.5],
                                    [fx + 0.5, y2, fz + 0.5],
                                    [fx + 0.5, y, fz + 0.5],
                                    [fx - 0.5, y, fz + 0.5],
                                ],
                                (1, 0) => [
                                    [fx + 0.5, y2, fz + 0.5],
                                    [fx + 0.5, y2, fz - 0.5],
                                    [fx + 0.5, y, fz - 0.5],
                                    [fx + 0.5, y, fz + 0.5],
                                ],
                                _ => [
                                    [fx - 0.5, y2, fz - 0.5],
                                    [fx - 0.5, y2, fz + 0.5],
                                    [fx - 0.5, y, fz + 0.5],
                                    [fx - 0.5, y, fz - 0.5],
                                ],
                            };
                            l.bon(p, q(1.0, c), mt, v);
                        }
                    }
                }
            }
            return;
        }
        let m = self.mm(m);
        let v = self.cl();
        let buoc = if self.b == Ba::Ps1 { 2.2 } else { 1.1 };
        let (nx, nz) = ((36.0 / buoc) as i32, (34.0 / buoc) as i32);
        let p = |i: i32, j: i32| -> V3 {
            let (x, z) = ((i as f32 - nx as f32 / 2.0) * buoc, 5.0 - j as f32 * buoc);
            [x, f(x, z), z]
        };
        let mut g = Luoi::default();
        for j in 0..=nz {
            for i in 0..=nx {
                let q = p(i, j);
                let e = 0.2;
                let n = donvi([
                    (f(q[0] - e, q[2]) - f(q[0] + e, q[2])) / (2.0 * e),
                    1.0,
                    (f(q[0], q[2] - e) - f(q[0], q[2] + e)) / (2.0 * e),
                ]);
                g.d.push(Di { p: q, n, uv: [q[0], q[2]] });
            }
        }
        let c = nx as u32 + 1;
        for j in 0..nz as u32 {
            for i in 0..nx as u32 {
                let k = j * c + i;
                g.t.push(Tg { i: [k, k + 1, k + c], m, v });
                g.t.push(Tg { i: [k + 1, k + c + 1, k + c], m, v });
            }
        }
        let g = if self.b == Ba::Ps1 { g.phang() } else { g };
        self.l.them(&g, &Mt::ID);
        if self.b == Ba::Dochoi {
            for i in -7..=7 {
                for j in -7..=5 {
                    let (x, z) = (i as f32 * 0.62, j as f32 * 0.62 - 0.3);
                    let g = Luoi::tru(0.17, 0.17, 0.06, 10, m);
                    self.l.them(&g, &Mt::ID.di(x, 0.0, z));
                }
            }
        }
    }
    fn san(&mut self, m: u32, v: u8, k: f32) {
        let m = self.mm(m);
        let (x, z0, z1) = (9.0, -6.0, 6.0);
        self.l.bon(
            [[-x, 0.0, z1], [x, 0.0, z1], [x, 0.0, z0], [-x, 0.0, z0]],
            [[-x * k, z1 * k], [x * k, z1 * k], [x * k, z0 * k], [-x * k, z0 * k]],
            m,
            v,
        );
    }
    /// Phòng: sàn, tường sau, hai tường bên
    fn phong(&mut self, tuong: u32, san: u32, chan: u32, g: bool) {
        let v = if g { cl::VAN } else { cl::O_VUONG };
        self.san(san, v, if g { 1.0 } else { 1.4 });
        let c = self.cl();
        let zs = -2.7;
        let ht = if self.b == Ba::Nha { 2.9 } else { 5.6 };
        self.kv(0.0, 0.0, zs - 0.1, 9.4, ht, 0.2, tuong, c);
        self.kv(0.0, 0.0, zs + 0.03, 9.2, 0.16, 0.06, chan, c);
        let xb = if self.b == Ba::Nha { 2.35 } else { 3.4 };
        for d in [-1.0, 1.0] {
            self.kv(d * (xb + 0.1), 0.0, zs + 2.2, 0.2, ht, 4.6, u32m(h(tuong).toi(0.06)), c);
            self.kv(d * (xb - 0.02), 0.0, zs + 2.2, 0.05, 0.16, 4.6, chan, c);
        }
    }
    fn cua_so(&mut self, x: f32, y: f32, w: f32, hh: f32, m: u32) {
        let z = -2.66;
        self.k(x, y - 0.08, z, w + 0.2, hh + 0.16, 0.1, 0xffffff);
        self.s(x, y, z + 0.03, w, hh, 0.08, u32m(h(m).tron(TRANG, 0.1)));
        self.k(x, y, z + 0.06, 0.06, hh, 0.08, 0xffffff);
        self.k(x, y + hh / 2.0 - 0.03, z + 0.06, w, 0.06, 0.08, 0xffffff);
    }
    fn tranh(&mut self, x: f32, y: f32, w: f32, hh: f32, m: u32) {
        self.k(x, y, -2.62, w, hh, 0.07, 0xfdf9ee);
        self.k(x, y + 0.06, -2.59, w - 0.14, hh - 0.12, 0.07, m);
    }
    fn chau(&mut self, x: f32, z: f32, s: f32) {
        self.t(x, 0.0, z, s * 0.16, s * 0.24, s * 0.4, 0xd9764a);
        for i in 0..5 {
            let a = i as f32 * 1.3;
            self.ce(
                x + a.cos() * s * 0.16,
                s * (0.62 + 0.09 * (i % 3) as f32),
                z + a.sin() * s * 0.14,
                [s * 0.13, s * 0.24, s * 0.12],
                0x4a9d5b,
                true,
            );
        }
    }
    fn ban(&mut self, x: f32, z: f32, w: f32, hh: f32, d: f32, m: u32) {
        self.k(x, hh - 0.08, z, w, 0.08, d, m);
        for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            self.k(x + a * (w / 2.0 - 0.06), 0.0, z + b * (d / 2.0 - 0.06), 0.08, hh - 0.08, 0.08, u32m(h(m).toi(0.2)));
        }
    }
    fn may(&mut self, x: f32, y: f32, z: f32, s: f32) {
        let m = if self.b == Ba::Ps2 { 0x6a5a9a } else { 0xffffff };
        if la_khoi(self.b) {
            self.l.hop([x, y, z], [s * 2.2, s * 0.3, s * 1.2], [m; 6], [cl::TRON; 6]);
            self.l.hop([x + s * 0.5, y, z - s * 0.5], [s * 1.4, s * 0.3, s], [m; 6], [cl::TRON; 6]);
            return;
        }
        for (a, b, r) in [(-0.7, 0.0, 0.5), (0.0, 0.18, 0.72), (0.7, 0.02, 0.52)] {
            self.ce(x + a * s, y + b * s, z, [r * s, r * s * 0.62, r * s * 0.6], m, false);
        }
    }
}
/// Dựng thế giới cho nơi `ma`
pub fn dung_gioi(b: Ba, ma: &str) -> Gioi {
    let ma = if ma.is_empty() { "troi" } else { ma };
    let mut x = Xay {
        b,
        l: Luoi::default(),
        r: Hat::moi(crate::nhip::bam_chu(ma) % 991 + 5),
        den: vec![],
        trong: vec![],
        stud: true,
    };
    let mut tren = h(0x58b4ee);
    let mut duoi = h(0xd4effa);
    let mut nang = 1.0f32;
    let mut mat = Some((0.8, 0.12, 0.05, h(0xfff3b8)));
    let mut nha = false;
    let mut sao = false;
    let mut dem = matches!(b, Ba::Ps2 | Ba::KhoiDem);
    if b == Ba::ThanhPho {
        return thanh_pho_trang(x);
    }
    let rai = |x: &mut Xay, n: usize, f: &mut dyn FnMut(&mut Xay, f32, f32, f32)| {
        for i in 0..n {
            let d = if i % 2 == 0 { -1.0 } else { 1.0 };
            let q = i as f32 / n as f32;
            let z = lerp(-1.6, -13.0, q) + x.r.khoang(-0.5, 0.5);
            let xx = d * (x.r.khoang(1.75, 2.6) + q * x.r.khoang(1.2, 4.0));
            let s = x.r.khoang(0.85, 1.2);
            f(x, xx, z, s);
        }
    };
    match ma {
        "phong_khach" | "phong_ngu" | "bep" | "lop_hoc" | "van_phong" | "benh_vien" | "phong_lab" | "san_khau" => {
            nha = true;
            mat = None;
            tren = h(0xbfdcee);
            duoi = h(0xe8f2f7);
            let toi = b == Ba::Ps2 || b == Ba::KhoiDem || ma == "phong_ngu";
            match ma {
                "phong_khach" => {
                    x.phong(0xf0d3a8, 0xb9824f, 0xffffff, true);
                    x.cua_so(0.95, 1.5, 1.1, 1.2, 0x9fd6f2);
                    x.tranh(-0.75, 1.75, 0.7, 0.6, 0xe98b6d);
                    x.tranh(-1.45, 1.6, 0.42, 0.5, 0x6fa8c9);
                    x.k(0.0, 0.14, -2.0, 2.3, 0.34, 0.85, 0x4f8f8b);
                    x.k(0.0, 0.3, -2.36, 2.3, 0.72, 0.24, 0x4f8f8b);
                    for d in [-1.0, 1.0] {
                        x.k(d * 1.14, 0.12, -2.0, 0.26, 0.62, 0.9, 0x5fa29d);
                    }
                    x.chau(1.75, -1.9, 1.1);
                    x.san_tham(0.0, -0.4, 1.25, 0.85, 0xe9b7a0);
                }
                "phong_ngu" => {
                    x.phong(0x5a6bb0, 0x7c6a8f, 0x8e9ad0, true);
                    x.cua_so(-0.9, 1.5, 1.0, 1.1, 0x26336f);
                    x.k(0.5, 0.0, -1.75, 1.9, 0.4, 1.7, 0x8a5b47);
                    x.k(0.5, 0.36, -1.7, 1.8, 0.2, 1.6, 0xe0785f);
                    x.k(0.5, 0.42, -2.3, 1.7, 0.22, 0.45, 0xffffff);
                    x.k(0.5, 0.3, -2.58, 2.0, 0.85, 0.12, 0x8a5b47);
                    x.k(-0.75, 0.0, -2.2, 0.5, 0.5, 0.45, 0x8a5b47);
                    x.t(-0.75, 0.5, -2.2, 0.04, 0.04, 0.25, 0xd9c9a0);
                    x.s(-0.75, 0.74, -2.2, 0.3, 0.26, 0.3, 0xffe2a0);
                    x.den.push(([-0.75, 1.0, -1.7], [1.4, 0.95, 0.5], 4.2));
                }
                "bep" => {
                    x.phong(0xf7e3c0, 0xb9b2a6, 0xffffff, false);
                    x.k(0.0, 0.0, -2.35, 5.2, 0.9, 0.62, 0xd97a5f);
                    x.k(0.0, 0.9, -2.33, 5.3, 0.07, 0.68, 0xf6f2ea);
                    for i in -2..=2 {
                        let a = i as f32 * 0.95;
                        x.k(a, 0.12, -2.02, 0.84, 0.7, 0.05, 0xe98b6d);
                        x.k(a, 0.66, -1.98, 0.28, 0.05, 0.05, 0xfff3d6);
                        x.k(a, 1.95, -2.45, 0.9, 0.7, 0.4, 0xe98b6d);
                    }
                    x.k(1.75, 0.0, -2.2, 0.85, 1.9, 0.7, 0xdfe6ea);
                    x.k(1.4, 0.9, -1.83, 0.05, 0.5, 0.05, 0x8fa0aa);
                    x.t(-0.8, 0.97, -2.25, 0.2, 0.2, 0.22, 0x5f6b78);
                }
                "lop_hoc" => {
                    x.phong(0xf6e6b4, 0xc9a06c, 0xffffff, true);
                    x.k(0.0, 1.05, -2.62, 3.6, 1.6, 0.06, 0xa9713f);
                    x.k(0.0, 1.13, -2.59, 3.44, 1.44, 0.06, 0x2f6b52);
                    for (a, w) in [(-1.0, 0.7), (-1.1, 0.5)] {
                        let y = if w > 0.6 { 2.2 } else { 2.0 };
                        x.s(a, y, -2.55, w, 0.03, 0.02, 0xd9ebe0);
                    }
                    for d in [-1.0, 1.0] {
                        x.ban(d * 1.6, -1.5, 1.0, 0.72, 0.6, 0xc98a52);
                    }
                    x.k(1.5, 0.72, -1.5, 0.34, 0.09, 0.25, 0xd8412f);
                    x.k(1.52, 0.81, -1.5, 0.3, 0.08, 0.24, 0x3f6fb5);
                }
                "van_phong" => {
                    x.phong(0xdbe6ee, 0x8d98a6, 0xffffff, false);
                    for i in -1..=1 {
                        x.cua_so(i as f32 * 1.35, 1.2, 1.15, 1.6, 0xa9d5ee);
                    }
                    x.ban(-1.35, -1.6, 1.3, 0.75, 0.65, 0xb98a5e);
                    x.k(-1.35, 0.75, -1.75, 0.08, 0.2, 0.08, 0x2c3440);
                    x.k(-1.35, 0.92, -1.75, 0.7, 0.42, 0.05, 0x2c3440);
                    x.s(-1.35, 0.95, -1.71, 0.63, 0.35, 0.03, 0x7fd0ea);
                    x.chau(1.7, -1.9, 1.15);
                }
                "benh_vien" => {
                    x.phong(0xd6efec, 0xb7cfd0, 0xffffff, false);
                    x.k(-0.95, 1.6, -2.62, 0.62, 0.62, 0.06, 0xffffff);
                    x.k(-0.95, 1.7, -2.57, 0.14, 0.42, 0.05, 0xe5374c);
                    x.k(-0.95, 1.84, -2.57, 0.42, 0.14, 0.05, 0xe5374c);
                    x.cua_so(1.0, 1.5, 1.0, 1.1, 0xaee0f7);
                    x.k(0.9, 0.35, -1.9, 1.9, 0.2, 0.9, 0xffffff);
                    x.k(1.0, 0.55, -1.9, 1.6, 0.12, 0.86, 0x7fc4dc);
                    x.k(0.2, 0.55, -1.9, 0.4, 0.18, 0.7, 0xeaf6f5);
                    for d in [-0.8, 0.8] {
                        x.k(0.9 + d, 0.0, -1.55, 0.06, 0.4, 0.06, 0x8fa3ad);
                    }
                    x.t(-1.6, 0.0, -1.8, 0.03, 0.03, 1.9, 0x8fa3ad);
                    x.k(-1.5, 1.5, -1.8, 0.2, 0.34, 0.08, 0xbfe6f2);
                }
                "phong_lab" => {
                    x.phong(0xcfe0ee, 0x93a5b8, 0xffffff, false);
                    for j in 0..2 {
                        let y = 1.35 + j as f32 * 0.75;
                        x.k(0.0, y, -2.45, 3.6, 0.06, 0.4, 0x8ba0b5);
                        for i in 0..6 {
                            let a = -1.5 + i as f32 * 0.6;
                            let m = [0x7fd0c4, 0xf0a45a, 0xb48be0, 0x8fd07f, 0xe5788c][(i + j * 2) % 5];
                            x.t(a, y + 0.06, -2.45, 0.15, 0.05, 0.3, m);
                            x.t(a, y + 0.34, -2.45, 0.05, 0.05, 0.1, 0xeaf4fa);
                        }
                    }
                    x.k(0.0, 0.0, -2.2, 4.4, 0.85, 0.7, 0x7e93aa);
                    x.k(0.0, 0.85, -2.2, 4.5, 0.07, 0.78, 0xf3f6f9);
                }
                _ => {
                    x.san(0xb9763f, cl::VAN, 1.0);
                    x.k(0.0, 0.0, -3.0, 9.0, 6.0, 0.2, 0x7d2138);
                    for i in -9..=9 {
                        let a = i as f32 * 0.42;
                        if a.abs() > 1.1 {
                            x.t(a, 0.0, -2.6 + (i & 1) as f32 * 0.16, 0.24, 0.24, 5.4, 0xb42a42);
                        } else {
                            x.t(a, 0.0, -2.85, 0.24, 0.24, 5.4, 0x8c2239);
                        }
                    }
                    x.k(0.0, 3.5, -2.3, 9.0, 0.7, 0.3, 0xc8344d);
                    x.den.push(([0.0, 3.4, 1.6], [0.62, 0.5, 0.3], 6.5));
                    tren = h(0x3b1023);
                    duoi = h(0x5a1830);
                }
            }
            if toi {
                nang *= 0.5;
            }
            if b == Ba::Nha {
                x.l.bon(
                    [[-30.0, -0.06, 20.0], [30.0, -0.06, 20.0], [30.0, -0.06, -40.0], [-30.0, -0.06, -40.0]],
                    [[0.0; 2]; 4],
                    0x7cc05a,
                    cl::TRON,
                );
                tren = h(0x8fd0f2);
                duoi = h(0xbfe6b0);
            }
        }
        "thanh_pho" | "pho_viet" | "dem" | "duong" | "cho" | "nha_may" | "mua" | "the_thao" => {
            dem |= ma == "dem";
            let xam = ma == "mua";
            let rong = 1.95;
            if b == Ba::Khoi || b == Ba::KhoiDem || b == Ba::Dochoi {
                x.san_dai(0.0, 60.0, 0x8d9096, x.cl());
            }
            x.san_duong(if ma == "duong" || ma == "the_thao" { 0x79c06c } else { 0xc9c3b8 }, rong * 0.72);
            if ma == "the_thao" {
                for d in [-1.0, 1.0] {
                    for i in 0..5 {
                        let i = i as f32;
                        x.k(d * (3.0 + i * 0.6), 0.0, -6.0, 0.6, 0.5 + i * 0.5, 12.0, 0x8fa3bf);
                        for z in 0..14 {
                            let m = *x.r.chon(&[0xf4d6b8, 0xe5785f, 0xf5d04a, 0x5f9ae0]);
                            x.ce(
                                d * (3.0 + i * 0.6),
                                0.75 + i * 0.5,
                                -11.5 + z as f32 * 0.85,
                                [0.15, 0.2, 0.15],
                                m,
                                false,
                            );
                        }
                    }
                }
                x.k(0.0, 0.0, -13.0, 9.0, 3.2, 0.5, 0x2f63c9);
            } else if ma == "duong" {
                rai(&mut x, 12, &mut |x, a, z, s| x.cay(a + a.signum() * 0.4, z, 0.0, 2.2 * s, 0x4fa35a, false));
            } else {
                let pal: &[u32] = match ma {
                    "pho_viet" | "cho" => &[0xf2c14e, 0xe98b6d, 0x8ec6b8, 0xf4e2b0, 0x9bb7e0, 0xe6a5a1, 0xb8d08c],
                    "nha_may" => &[0x8b9dab, 0x7d8f9d, 0xa06a5a],
                    "mua" => &[0x7f96ab, 0x74899e, 0x8ba1b4],
                    _ => &[0xd98a5b, 0x7fa8c9, 0xe0c080, 0x9fb8a0, 0xc08bb0, 0xb0b8c4],
                };
                for d in [-1.0f32, 1.0] {
                    let mut z = 0.6;
                    let mut i = 0;
                    while z > -20.0 {
                        let w = x.r.khoang(1.5, 2.3);
                        let hh = match ma {
                            "pho_viet" | "cho" => x.r.khoang(2.4, 4.4),
                            "nha_may" => x.r.khoang(2.0, 3.4),
                            _ => x.r.khoang(3.0, 7.5),
                        };
                        let hh = if la_khoi(b) { hh.round() } else { hh };
                        let m = *x.r.chon(pal);
                        let sau = 2.4;
                        x.nha(
                            d * (rong + 0.55 + sau / 2.0),
                            z - w / 2.0,
                            sau,
                            hh,
                            w - 0.06,
                            m,
                            matches!(ma, "pho_viet") && i % 2 == 0 && hh < 3.6,
                            dem,
                        );
                        if matches!(ma, "pho_viet" | "cho") {
                            let c = *x.r.chon(&[0xd8412f, 0x2f7d5b, 0x2b5fae, 0xf0a43a]);
                            x.k(d * (rong + 0.38), 1.55, z - w / 2.0, 0.6, 0.12, w * 0.86, c);
                        }
                        z -= w;
                        i += 1;
                    }
                }
                for i in 0..6 {
                    let w = x.r.khoang(1.6, 2.6);
                    let hh = x.r.khoang(5.0, 11.0);
                    let m = *x.r.chon(pal);
                    x.nha(-5.0 + i as f32 * 2.0, -21.0, w, hh, 1.5, m, false, dem);
                }
                for i in 0..3 {
                    let d = if i % 2 == 0 { -1.0 } else { 1.0 };
                    x.den_duong(d * (rong - 0.12), -1.2 - i as f32 * 3.4, dem || xam);
                }
                if ma != "nha_may" && !dem {
                    rai(&mut x, 5, &mut |x, a, z, s| x.cay(a.signum() * 1.72, z, 0.0, 1.5 * s, 0x4fa35a, false));
                }
                if ma == "nha_may" {
                    for d in [-2.6, 3.0] {
                        x.t(d, 0.0, -9.0, 0.6, 0.4, 7.5, 0xb2716a);
                        x.may(d + 0.5, 8.6, -9.5, 0.9);
                    }
                }
                if ma == "cho" {
                    for i in 0..4 {
                        let d = if i % 2 == 0 { -1.0 } else { 1.0 };
                        let z = -0.9 - (i / 2) as f32 * 1.9;
                        x.k(d * 1.65, 0.0, z, 0.8, 0.55, 1.1, 0xb67c4d);
                        for j in 0..6 {
                            let m = [0xe5523f, 0xf0a43a, 0x7ab648, 0xf5d04a][j % 4];
                            x.c(
                                d * 1.65 - 0.24 + (j % 3) as f32 * 0.24,
                                0.64,
                                z - 0.25 + (j / 3) as f32 * 0.4,
                                0.12,
                                m,
                            );
                        }
                        for e in [-0.5, 0.5] {
                            x.k(d * 1.65, 0.0, z + e, 0.05, 1.6, 0.05, 0x7d5a3f);
                        }
                        x.k(d * 1.65, 1.6, z, 1.0, 0.1, 1.3, if i % 2 == 0 { 0xd8412f } else { 0x2f8d6b });
                    }
                }
            }
            if dem {
                tren = h(0x141b45);
                duoi = h(0x55468c);
                sao = true;
                mat = Some((0.74, 0.12, 0.045, h(0xfdf3cf)));
                nang = 0.42;
            } else if xam {
                tren = h(0x5d7690);
                duoi = h(0xa9bccb);
                mat = None;
                nang = 0.55;
            } else {
                for i in 0..3 {
                    x.may(-4.0 + i as f32 * 4.2, 6.6 + (i % 2) as f32, -16.0, 1.1);
                }
            }
        }
        "duoi_nuoc" => {
            x.dat(0xe2cf9a, false, 1.6, false);
            rai(&mut x, 14, &mut |x, a, z, s| {
                let m = *x.r.chon(&[0xe5647a, 0xf0a45a, 0xb46be0, 0x3fae7a]);
                let a = a * 0.86;
                for j in 0..4 {
                    let g = (j as f32 - 1.5) * 0.22;
                    x.t(a + g, 0.0, z + g * 0.4, 0.09, 0.05, s * (0.8 + 0.25 * (j % 2) as f32), m);
                    x.c(a + g, s * (0.85 + 0.25 * (j % 2) as f32), z + g * 0.4, 0.11, m);
                }
            });
            for i in 0..5 {
                let r = x.r.khoang(0.3, 0.6);
                x.ce(-3.0 + i as f32 * 1.5, 0.1, -3.2 - (i % 2) as f32, [r, r * 0.7, r], 0x5f7f92, false);
            }
            tren = h(0x2fb4d8);
            duoi = h(0x1a6fa8);
            mat = None;
            nang = 0.75;
        }
        "vu_tru" => {
            x.dat(0x9a93c0, false, 1.2, false);
            for i in 0..7 {
                let r = x.r.khoang(0.12, 0.35);
                let d = if i % 2 == 0 { -1.0 } else { 1.0 };
                let (qx, qz) = (x.r.khoang(1.0, 3.0), x.r.khoang(-6.0, -0.8));
                x.ce(d * qx, 0.04, qz, [r, r * 0.6, r], 0x7a72a8, false);
            }
            x.ce(-3.4, 6.4, -15.0, [1.7; 3], 0xe2814f, false);
            let g = Luoi::vanh(2.1, 2.9, 40, x.mm(0xe9c98a));
            let g = g.son(x.mm(0xe9c98a), cl::SANG);
            x.l.them(&g, &Mt::ID.di(-3.4, 6.4, -15.0).xx(1.2).xy(0.3));
            x.ce(4.0, 8.6, -17.0, [0.9; 3], 0x5ab0d6, false);
            tren = h(0x090c2c);
            duoi = h(0x2c1a55);
            sao = true;
            mat = None;
            nang = 0.85;
        }
        "trong_nguoi" => {
            x.dat(0xb8344e, false, 1.8, false);
            for i in 0..16 {
                let r = x.r.khoang(0.18, 0.42);
                let d = if i % 2 == 0 { -1.0 } else { 1.0 };
                let (a, y, z) = (d * x.r.khoang(1.2, 3.4), x.r.khoang(0.3, 4.6), x.r.khoang(-8.0, -1.4));
                let m = *x.r.chon(&[0xe8606a, 0xd84a5a, 0xf08a90]);
                x.ce(a, y, z, [r, r * 0.55, r], m, false);
            }
            tren = h(0x7d1f3f);
            duoi = h(0xc4475a);
            mat = None;
            nang = 0.85;
        }
        "hang_dong" => {
            x.dat(0x5a4868, false, 1.6, false);
            for i in 0..22 {
                let d = if i % 2 == 0 { -1.0 } else { 1.0 };
                let z = x.r.khoang(-9.0, -1.4);
                let a = d * x.r.khoang(1.7, 4.5);
                let s = x.r.khoang(0.8, 2.4);
                if i % 3 == 0 {
                    x.t(a, 6.4 - s, z, 0.02, 0.36, s, 0x4a3b55);
                } else {
                    x.t(a, 0.0, z, 0.36, 0.03, s, 0x544562);
                }
            }
            for (a, z, m, c) in [(-1.45, -1.3, 0x6fe0d0u32, [0.3, 1.1, 1.0]), (1.5, -1.9, 0xb98bf0, [0.8, 0.4, 1.3])] {
                for j in 0..3 {
                    let g = j as f32 * 0.16 - 0.16;
                    let hh = 0.75 - g.abs() * 1.6;
                    let k = Luoi::tru(0.09, 0.02, hh, 5, m).phang().son(m, cl::SANG);
                    x.l.them(&k, &Mt::ID.di(a + g, 0.0, z).xz(-g * 1.4));
                }
                x.den.push(([a, 0.7, z + 0.3], c, 4.0));
            }
            tren = h(0x1e182c);
            duoi = h(0x4a3b55);
            mat = None;
            nang = 0.45;
        }
        "tron" => {
            let m = match b {
                Ba::Bong => 0x3a3034,
                Ba::Ps2 => 0x2a1f55,
                Ba::Khoi | Ba::KhoiDem => 0x4f86cf,
                Ba::Ps1 => 0x5b5470,
                _ => 0xf2c14e,
            };
            x.l.bon(
                [[-40.0, 0.0, 12.0], [40.0, 0.0, 12.0], [40.0, 0.0, -60.0], [-40.0, 0.0, -60.0]],
                [[-40.0, 12.0], [40.0, 12.0], [40.0, -60.0], [-40.0, -60.0]],
                m,
                x.cl(),
            );
            tren = h(m).nhat(0.12);
            duoi = h(m).nhat(0.3);
            mat = None;
        }
        _ => {
            // ngoài trời
            let (m, co, cao): (u32, bool, f32) = match ma {
                "sa_mac" | "co_dai" => (0xe8bd74, false, 2.2),
                "bang_tuyet" => (0xf4f9ff, false, 3.0),
                "nui_lua" => (0x54404c, false, 2.6),
                "bien" => (0xf2dca0, false, 0.4),
                "nui" => (0x74b05a, true, 4.2),
                "rung" => (0x5fa24c, true, 2.2),
                "dong_que" => (0x93bf4d, true, 1.2),
                _ => (0x7cc05a, true, 2.4),
            };
            x.dat(m, co, cao, false);
            match ma {
                "rung" => rai(&mut x, 26, &mut |x, a, z, s| {
                    let t = x.r.so() > 0.5;
                    x.cay(a, z, 0.0, 3.0 * s, 0x3f8a4a, t)
                }),
                "nui" => {
                    rai(&mut x, 10, &mut |x, a, z, s| x.cay(a, z, 0.0, 2.0 * s, 0x3a7a4a, true));
                    for (a, z, r, hh) in [(-5.0, -17.0, 5.0, 8.5), (3.5, -19.0, 6.0, 10.5)] {
                        x.t(a, 0.0, z, r, 0.5, hh, 0x8a93a6);
                        x.t(a, hh * 0.7, z, r * 0.36, 0.3, hh * 0.32, 0xffffff);
                    }
                }
                "bien" => {
                    let z = -3.4;
                    let m = x.mm(0x2fa3cf);
                    let g = {
                        let mut g = Luoi::default();
                        g.bon(
                            [[-30.0, 0.05, z], [30.0, 0.05, z], [30.0, 0.05, -50.0], [-30.0, 0.05, -50.0]],
                            [[-30.0, z], [30.0, z], [30.0, -50.0], [-30.0, -50.0]],
                            m,
                            cl::NUOC,
                        );
                        g
                    };
                    x.l.them(&g, &Mt::ID);
                    x.l.hop([0.0, 0.0, z], [40.0, 0.07, 0.3], [0xffffff; 6], [cl::TRON; 6]);
                    x.dua(-1.7, -1.6, 0.0, 3.4);
                    x.dua(1.9, -2.3, 0.0, 2.8);
                    x.k(1.3, 0.0, -0.9, 0.06, 1.5, 0.06, 0xf4f4f4);
                    x.t(1.3, 1.35, -0.9, 0.95, 0.02, 0.4, 0xe5523f);
                }
                "sa_mac" => rai(&mut x, 7, &mut |x, a, z, s| {
                    x.t(a, 0.0, z, 0.18, 0.16, 1.7 * s, 0x4f9a5b);
                    x.k(a - 0.3, 0.7 * s, z, 0.5, 0.18, 0.2, 0x4f9a5b);
                    x.k(a - 0.5, 0.7 * s, z, 0.18, 0.6, 0.2, 0x4f9a5b);
                    x.k(a + 0.3, 1.0 * s, z, 0.4, 0.18, 0.2, 0x4f9a5b);
                    x.k(a + 0.45, 1.0 * s, z, 0.18, 0.5, 0.2, 0x4f9a5b);
                }),
                "co_dai" => {
                    for (a, z, r) in [(-3.6, -13.0, 3.6), (3.0, -16.0, 5.0)] {
                        let n = 7;
                        for i in 0..n {
                            let q = 1.0 - i as f32 / n as f32;
                            x.k(a, i as f32 * r * 0.18, z, r * 2.0 * q, r * 0.18, r * 2.0 * q, 0xe2b36c);
                        }
                    }
                    for d in [-1.75, 1.85] {
                        x.t(d, 0.0, -1.8, 0.26, 0.22, 2.5, 0xefd6a4);
                        x.k(d, 2.5, -1.8, 0.7, 0.2, 0.7, 0xf6e3ba);
                        x.k(d, 0.0, -1.8, 0.7, 0.18, 0.7, 0xf6e3ba);
                    }
                    x.dua(-2.6, -4.0, 0.0, 2.6);
                }
                "bang_tuyet" => {
                    rai(&mut x, 10, &mut |x, a, z, s| x.cay(a, z, 0.0, 2.0 * s, 0xdcecf6, true));
                    for (a, z, r, hh) in [(-4.4, -15.0, 4.2, 7.0), (4.0, -17.0, 5.0, 9.0)] {
                        x.t(a, 0.0, z, r, 0.4, hh, 0xcfe4f2);
                    }
                }
                "nui_lua" => {
                    x.t(1.4, 0.0, -16.0, 7.0, 1.6, 8.0, 0x4c3340);
                    x.s(1.4, 7.9, -16.0, 2.4, 0.3, 2.4, 0xff8a2b);
                    for i in 0..4 {
                        x.s(
                            1.4 + (i as f32 - 1.5) * 0.8,
                            5.6 - (i % 2) as f32,
                            -13.4 + (i % 2) as f32 * 0.5,
                            0.35,
                            2.4,
                            0.3,
                            0xff7a2b,
                        );
                    }
                    x.may(1.0, 10.6, -16.0, 1.6);
                    rai(&mut x, 8, &mut |x, a, z, s| x.ce(a, 0.1, z, [0.4 * s, 0.3 * s, 0.4 * s], 0x3a2a34, false));
                    for i in 0..3 {
                        x.s(-1.5 + i as f32 * 1.6, 0.0, -2.4 - i as f32, 0.7, 0.03, 0.4, 0xff7a2b);
                    }
                    x.den.push(([0.0, 0.6, -3.0], [1.4, 0.5, 0.15], 6.0));
                }
                "dong_que" => {
                    x.nha(-2.4, -4.6, 1.9, 1.5, 1.5, 0xf0d9a8, true, false);
                    x.cay(2.0, -2.6, 0.0, 2.4, 0x4f9a4a, false);
                    x.dua(2.9, -5.0, 0.0, 3.2);
                    for i in 0..5 {
                        for j in 0..9 {
                            x.t(-3.2 + j as f32 * 0.8, 0.0, -6.4 - i as f32 * 0.9, 0.12, 0.02, 0.5, 0xd8c85a);
                        }
                    }
                }
                _ => {
                    rai(&mut x, 11, &mut |x, a, z, s| x.cay(a, z, 0.0, 2.2 * s, 0x4f9f4a, false));
                    if b == Ba::Dochoi {
                        x.stud = true;
                        x.k(-2.2, 0.0, -2.6, 1.0, 0.8, 1.0, 0xe5523f);
                        x.k(-2.2, 0.8, -2.6, 0.7, 0.6, 0.7, 0xffd23a);
                        x.k(2.3, 0.0, -3.4, 1.2, 1.2, 1.0, 0x3f8fe0);
                    }
                }
            }
            match ma {
                "sa_mac" | "co_dai" => {
                    tren = h(0xf0a850);
                    duoi = h(0xfde6b8);
                }
                "nui_lua" => {
                    tren = h(0x3a1a2c);
                    duoi = h(0xb8442f);
                    nang = 0.6;
                    mat = None;
                }
                "bang_tuyet" => {
                    tren = h(0x7db9e4);
                    duoi = h(0xe9f5fc);
                }
                _ => {}
            }
            if !matches!(ma, "nui_lua" | "sa_mac" | "co_dai") {
                for i in 0..4 {
                    x.may(-5.5 + i as f32 * 3.8, 6.2 + (i * 7 % 3) as f32 * 0.8, -15.0 - (i % 2) as f32 * 2.0, 1.0);
                }
            }
            if b == Ba::KhoiDem {
                rai(&mut x, 5, &mut |x, a, z, _| {
                    let m = *x.r.chon(&[0xffa84a, 0xb45fff]);
                    let a = a.signum() * (1.35 + (z * 3.0).sin().abs() * 0.3);
                    x.k(a, 0.0, z + 0.7, 0.12, 0.5, 0.12, 0x6a5a4a);
                    x.s(a, 0.5, z + 0.7, 0.34, 0.34, 0.34, m);
                    if x.den.len() < 3 {
                        let c = if m == 0xffa84a { [1.9, 1.0, 0.35] } else { [1.1, 0.4, 1.9] };
                        x.den.push(([a, 0.7, z + 1.0], c, 4.4));
                    }
                });
            }
        }
    }
    if b == Ba::KhoiDem && !nha {
        tren = h(0x120c2c).tron(tren, 0.12);
        duoi = h(0x5a3a8a).tron(duoi, 0.14);
        sao = true;
        mat = Some((0.76, 0.12, 0.05, h(0xf0e6ff)));
        nang = 0.34;
        if x.den.is_empty() {
            x.den.push(([-1.3, 1.2, 0.8], [1.5, 0.85, 0.35], 4.6));
            x.den.push(([1.5, 1.0, -0.8], [0.9, 0.35, 1.6], 4.6));
        }
    }
    if b == Ba::Ps2 {
        let q = if nha { 0.3 } else { 0.72 };
        tren = tren.tron(h(0x1a1040), q);
        duoi = duoi.tron(h(0xc84a9a), q * 0.72);
        if !nha {
            mat = None;
            sao = true;
        }
        nang *= 0.75;
        if x.den.len() < 3 {
            x.den.push(([-1.6, 1.8, 0.6], [1.5, 0.3, 0.9], 5.0));
        }
        if x.den.len() < 3 {
            x.den.push(([1.7, 1.6, 0.2], [0.25, 0.8, 1.7], 5.0));
        }
    }
    if !nha && nang < 0.6 {
        let (a, c) =
            if b == Ba::Ps2 { ([1.3, 0.35, 0.9], [0.4, 0.75, 1.5]) } else { ([0.95, 0.72, 0.42], [0.42, 0.45, 0.7]) };
        x.den.push(([-1.5, 2.1, 1.7], a, 5.2));
        x.den.push(([1.7, 1.9, 1.5], c, 5.2));
    }
    if b == Ba::Ps1 {
        let q = 0.35;
        tren = tren.tron(h(0x6a5a70), q);
        duoi = duoi.tron(h(0xd8a878), q);
    }
    let ts = |m: Mau, k: f32| nhan_s(tuyen(m), k);
    let toi = nang < 0.6;
    let sang = Sang {
        huong: donvi(if nha { [0.35, 0.95, 0.75] } else { [0.55, 0.9, 0.5] }),
        nang: nhan_s(
            match b {
                Ba::KhoiDem => [0.7, 0.75, 1.3],
                Ba::Ps1 => [1.5, 1.25, 0.95],
                Ba::Ps2 => [1.0, 0.7, 1.2],
                _ => [1.35, 1.24, 1.02],
            },
            nang * if nha { 0.72 } else { 1.0 },
        ),
        troi: cong(ts(tren.nhat(0.3), if toi { 0.42 } else { 0.5 }), if nha { [0.28; 3] } else { [0.1; 3] }),
        dat: if nha {
            [0.34, 0.31, 0.29]
        } else if toi {
            [0.1, 0.09, 0.14]
        } else {
            [0.24, 0.23, 0.2]
        },
        suong: tuyen(duoi),
        s0: match b {
            Ba::Ps1 => 7.0,
            _ => {
                if nha {
                    40.0
                } else {
                    11.0
                }
            }
        },
        s1: match b {
            Ba::Ps1 => 21.0,
            _ => {
                if nha {
                    80.0
                } else {
                    34.0
                }
            }
        },
        bong: match b {
            Ba::Bong => 0.42,
            Ba::Dochoi => 0.3,
            Ba::Nha => 0.12,
            Ba::Ps2 => 0.2,
            _ => 0.0,
        },
        sac: match b {
            Ba::Bong => 36.0,
            Ba::Dochoi => 42.0,
            _ => 16.0,
        },
        ria: match b {
            Ba::Bong => [0.3, 0.3, 0.34],
            Ba::Ps2 => [0.5, 0.16, 0.42],
            _ => [0.0; 3],
        },
        den: x.den,
        tam: [0.0, 1.0, -0.6],
        ban_kinh: 4.6,
        mem: match b {
            Ba::Khoi | Ba::KhoiDem | Ba::Ps1 => 0,
            Ba::Bong | Ba::Nha => 2,
            _ => 1,
        },
        vuong: b == Ba::Ps1,
    };
    Gioi { l: Rc::new(x.l), trong: x.trong, sang, tren, duoi, sao, mat, trong_nha: nha }
}
impl Xay {
    fn san_tham(&mut self, x: f32, z: f32, a: f32, b: f32, m: u32) {
        let mm = self.mm(m);
        if la_khoi(self.b) {
            self.l.hop([x, 0.0, z], [a * 1.8, 0.04, b * 1.8], [mm; 6], [cl::HAT; 6]);
        } else {
            let g = Luoi::tru(1.0, 1.0, 0.03, 28, mm);
            self.l.them(&g, &Mt::ID.di(x, 0.0, z).co(a, 1.0, b));
        }
    }
    fn san_dai(&mut self, z: f32, _k: f32, m: u32, v: u8) {
        let mm = self.mm(m);
        let _ = z;
        self.l.bon(
            [[-16.0, -0.02, 8.0], [16.0, -0.02, 8.0], [16.0, -0.02, -40.0], [-16.0, -0.02, -40.0]],
            [[-16.0, 8.0], [16.0, 8.0], [16.0, -40.0], [-16.0, -40.0]],
            mm,
            v,
        );
    }
    /// Lòng đường chạy ra xa và vỉa hè hai bên
    fn san_duong(&mut self, he: u32, rong: f32) {
        let (m1, m2) = (self.mm(0x5d626d), self.mm(he));
        let v = self.cl();
        self.l.bon(
            [[-rong, 0.0, 8.0], [rong, 0.0, 8.0], [rong, 0.0, -40.0], [-rong, 0.0, -40.0]],
            [[-rong, 8.0], [rong, 8.0], [rong, -40.0], [-rong, -40.0]],
            m1,
            cl::DUONG,
        );
        for d in [-1.0f32, 1.0] {
            let (a, b) = (d * rong, d * 12.0);
            let (a, b) = if a < b { (a, b) } else { (b, a) };
            self.l.bon(
                [[a, 0.09, 8.0], [b, 0.09, 8.0], [b, 0.09, -40.0], [a, 0.09, -40.0]],
                [[a, 8.0], [b, 8.0], [b, -40.0], [a, -40.0]],
                m2,
                v,
            );
            let x = d * rong;
            let p = if d > 0.0 {
                [[x, 0.0, -40.0], [x, 0.0, 8.0], [x, 0.09, 8.0], [x, 0.09, -40.0]]
            } else {
                [[x, 0.0, 8.0], [x, 0.0, -40.0], [x, 0.09, -40.0], [x, 0.09, 8.0]]
            };
            self.l.bon(p, [[0.0; 2]; 4], u32m(h(m2).toi(0.15)), cl::TRON);
        }
    }
}
/// Thành phố trắng nhìn từ trên cho dạng bản đồ
fn thanh_pho_trang(mut x: Xay) -> Gioi {
    let nen = 0xdfe4ea;
    x.l.bon(
        [[-40.0, 0.0, 14.0], [40.0, 0.0, 14.0], [40.0, 0.0, -50.0], [-40.0, 0.0, -50.0]],
        [[0.0; 2]; 4],
        nen,
        cl::TRON,
    );
    let b = 1.7;
    for i in -8..=8 {
        for j in -14..=4 {
            let (cx, cz) = (i as f32 * b, j as f32 * b - 0.3);
            let gan = cx.abs() < 2.7 && cz > -5.6 && cz < 3.4;
            let r = x.r.so();
            if r > 0.9 && !gan {
                x.l.hop([cx, 0.0, cz], [b * 0.8, 0.03, b * 0.8], [0xc4e6c0; 6], [cl::TRON; 6]);
                for _ in 0..4 {
                    let (a, d) = (x.r.khoang(-0.5, 0.5), x.r.khoang(-0.5, 0.5));
                    let g = Luoi::cau(0.17, 8, 0x9fd49a);
                    x.l.them(&g, &Mt::ID.di(cx + a, 0.2, cz + d));
                }
                continue;
            }
            if gan {
                x.l.hop(
                    [cx, 0.0, cz],
                    [b * 0.8, 0.018, b * 0.8],
                    [if r > 0.72 { 0xcdeac9 } else { 0xf7f9fb }, 0xd5dbe2, 0xd5dbe2, 0xd5dbe2, 0xd5dbe2, 0xd5dbe2],
                    [cl::TRON; 6],
                );
                continue;
            }
            let n = if r > 0.55 { 2 } else { 1 };
            for q in 0..n {
                let w = if n == 2 { b * 0.36 } else { b * 0.76 };
                let hh = x.r.khoang(0.3, 1.5) * if (cz) < -5.0 { 1.5 } else { 1.0 };
                let m = *x.r.chon(&[0xfafbfc, 0xf3f5f8, 0xedf0f4]);
                x.l.hop(
                    [cx + if n == 2 { (q as f32 - 0.5) * b * 0.4 } else { 0.0 }, 0.0, cz],
                    [w, hh, b * 0.76],
                    [0xffffff, m, m, m, m, m],
                    [cl::TRON; 6],
                );
            }
        }
    }
    for i in -9..=8 {
        let a = (i as f32 + 0.5) * b;
        x.l.hop([a, 0.0, -18.0], [0.24, 0.012, 64.0], [0xffffff; 6], [cl::TRON; 6]);
    }
    for j in -15..=4 {
        let z = (j as f32 + 0.5) * b - 0.3;
        x.l.hop([0.0, 0.0, z], [80.0, 0.013, 0.24], [0xffffff; 6], [cl::TRON; 6]);
    }
    let mm = 0xa8d4f5;
    let mut g = Luoi::default();
    let p: Vec<(f32, f32)> = (0..=24)
        .map(|i| {
            let z = 8.0 - i as f32 * 2.0;
            (6.4 + (z * 0.23).sin() * 1.6, z)
        })
        .collect();
    for w in p.windows(2) {
        let ((a, z0), (c, z1)) = (w[0], w[1]);
        g.bon(
            [[a - 0.9, 0.02, z0], [a + 0.9, 0.02, z0], [c + 0.9, 0.02, z1], [c - 0.9, 0.02, z1]],
            [[0.0; 2]; 4],
            mm,
            cl::TRON,
        );
    }
    x.l.them(&g, &Mt::ID);
    let duoi = h(0xf2f5f8);
    Gioi {
        l: Rc::new(x.l),
        trong: vec![],
        sang: Sang {
            huong: donvi([0.6, 1.0, 0.35]),
            nang: [0.62, 0.6, 0.56],
            troi: [0.52, 0.55, 0.6],
            dat: [0.42, 0.44, 0.48],
            suong: tuyen(duoi),
            s0: 14.0,
            s1: 40.0,
            bong: 0.05,
            sac: 20.0,
            ria: [0.0; 3],
            den: vec![],
            tam: [0.0, 0.8, -1.0],
            ban_kinh: 6.4,
            mem: 1,
            vuong: false,
        },
        tren: h(0xcfe3f5),
        duoi,
        sao: false,
        mat: None,
        trong_nha: false,
    }
}

// ───────────── Hình 2D thành khối ─────────────
fn la_mau(p: u32) -> (Mau, f32) {
    let a = (p >> 24) as f32;
    if a < 1.0 {
        return (DEN, 0.0);
    }
    let f = |s: u32| ((p >> s & 255) as f32 / a).min(1.0);
    (Mau { r: f(0), g: f(8), b: f(16), a: 1.0 }, a / 255.0)
}
pub fn khoi_hinh(b: Ba, k: &Kieu, hi: &Hinh) -> HinhBa {
    if let Some(a) = &hi.anh {
        let (w, hh) = (a.w as f32, a.h as f32);
        let z = 1.0 / w.max(hh);
        let (w, hh) = (w * z, hh * z);
        let n = if la_khoi(b) || b == Ba::Ps1 { 72.0 } else { 420.0 };
        let t = a.thu((w * n).max(8.0) as i32, (hh * n).max(8.0) as i32);
        let mut l = Luoi::default();
        let kh = if b == Ba::Dochoi { 0x101014 } else { 0xfbf8f0 };
        l.hop([0.0, -hh / 2.0 - 0.03, 0.0], [w + 0.07, hh + 0.07, 0.09], [kh; 6], [cl::TRON; 6]);
        let zz = 0.05;
        l.bon(
            [[-w / 2.0, -hh / 2.0, zz], [w / 2.0, -hh / 2.0, zz], [w / 2.0, hh / 2.0, zz], [-w / 2.0, hh / 2.0, zz]],
            [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
            0xffffff,
            cl::ANH,
        );
        return HinhBa { l: Rc::new(l), anh: Some(Rc::new(t)), tho: la_khoi(b) || b == Ba::Ps1 };
    }
    let ve = |co: f32| {
        let t = co::hinh(&Kieu { ba: None, ..*k }, hi, co, 1, 1.0);
        let n = t.w;
        let c = co as i32;
        let mut a = Tam::moi(c, c);
        a.dan(&t, (c - n) / 2, (c - n) / 2, 1.0);
        a
    };
    if la_khoi(b) {
        let n = 24usize;
        let t = ve(n as f32 * 8.0);
        let p = t.pxr();
        let w = t.w as usize;
        let mut o = vec![None; n * n];
        for y in 0..n {
            for x in 0..n {
                let (mut s, mut a) = ([0.0f32; 3], 0.0);
                for j in 0..8 {
                    for i in 0..8 {
                        let (m, q) = la_mau(p[(y * 8 + j) * w + x * 8 + i]);
                        s[0] += m.r * q;
                        s[1] += m.g * q;
                        s[2] += m.b * q;
                        a += q;
                    }
                }
                if a > 28.0 {
                    let f = |v: f32| ((v / a * 15.0).round() / 15.0).min(1.0);
                    o[y * n + x] = Some(u32m(Mau { r: f(s[0]), g: f(s[1]), b: f(s[2]), a: 1.0 }));
                }
            }
        }
        let mut l = Luoi::default();
        let e = 1.0 / n as f32;
        let zz = e * 1.1;
        let g = |x: i32, y: i32| {
            if x < 0 || y < 0 || x >= n as i32 || y >= n as i32 {
                None
            } else {
                o[y as usize * n + x as usize]
            }
        };
        let uv = [[0.0; 2]; 4];
        for y in 0..n as i32 {
            for x in 0..n as i32 {
                let Some(m) = g(x, y) else { continue };
                let (x0, x1) = (x as f32 * e - 0.5, (x + 1) as f32 * e - 0.5);
                let (y1, y0) = (0.5 - y as f32 * e, 0.5 - (y + 1) as f32 * e);
                l.bon([[x0, y0, zz], [x1, y0, zz], [x1, y1, zz], [x0, y1, zz]], uv, m, 0);
                l.bon([[x1, y0, -zz], [x0, y0, -zz], [x0, y1, -zz], [x1, y1, -zz]], uv, m, 0);
                if g(x - 1, y).is_none() {
                    l.bon([[x0, y0, -zz], [x0, y0, zz], [x0, y1, zz], [x0, y1, -zz]], uv, m, 0);
                }
                if g(x + 1, y).is_none() {
                    l.bon([[x1, y0, zz], [x1, y0, -zz], [x1, y1, -zz], [x1, y1, zz]], uv, m, 0);
                }
                if g(x, y - 1).is_none() {
                    l.bon([[x0, y1, zz], [x1, y1, zz], [x1, y1, -zz], [x0, y1, -zz]], uv, m, 0);
                }
                if g(x, y + 1).is_none() {
                    l.bon([[x0, y0, -zz], [x1, y0, -zz], [x1, y0, zz], [x0, y0, zz]], uv, m, 0);
                }
            }
        }
        return HinhBa { l: Rc::new(l), anh: None, tho: true };
    }
    // phồng lên như đồ chơi: độ dày theo khoảng cách tới mép
    let (tx, n, day, bk) = match b {
        Ba::Ps1 => (40.0, 12usize, 0.13, 0.2),
        Ba::Ps2 => (128.0, 26, 0.12, 0.16),
        Ba::Bong => (300.0, 44, 0.17, 0.2),
        Ba::Dochoi => (300.0, 40, 0.15, 0.13),
        _ => (300.0, 36, 0.13, 0.15),
    };
    let t = ve(tx);
    let m = n * 2;
    let nho = t.thu(m as i32, m as i32);
    let p = nho.pxr();
    let r0 = 1.0 / m as f32;
    let mut kc = vec![0.0f32; (m + 2) * (m + 2)];
    let w = m + 2;
    for y in 0..m {
        for x in 0..m {
            if p[y * m + x] >> 24 > 110 {
                kc[(y + 1) * w + x + 1] = 9.0;
            }
        }
    }
    for y in 1..=m {
        for x in 1..=m {
            let i = y * w + x;
            if kc[i] > 0.0 {
                kc[i] = kc[i]
                    .min(kc[i - 1] + r0)
                    .min(kc[i - w] + r0)
                    .min(kc[i - w - 1] + r0 * 1.41)
                    .min(kc[i - w + 1] + r0 * 1.41);
            }
        }
    }
    for y in (1..=m).rev() {
        for x in (1..=m).rev() {
            let i = y * w + x;
            if kc[i] > 0.0 {
                kc[i] = kc[i]
                    .min(kc[i + 1] + r0)
                    .min(kc[i + w] + r0)
                    .min(kc[i + w + 1] + r0 * 1.41)
                    .min(kc[i + w - 1] + r0 * 1.41);
            }
        }
    }
    let lay = |x: i32, y: i32| -> f32 {
        let f = |i: i32, j: i32| {
            if i < 0 || j < 0 || i >= m as i32 || j >= m as i32 {
                0.0
            } else {
                kc[(j as usize + 1) * w + i as usize + 1]
            }
        };
        let (i, j) = (x * 2, y * 2);
        (f(i, j) + f(i - 1, j) + f(i, j - 1) + f(i - 1, j - 1)) / 4.0
    };
    let z: Vec<f32> = (0..=n)
        .flat_map(|y| (0..=n).map(move |x| (x, y)))
        .map(|(x, y)| {
            let d = (lay(x as i32, y as i32) / bk).min(1.0);
            day * 0.12 + day * (1.0 - (1.0 - d) * (1.0 - d)).sqrt()
        })
        .collect();
    let z2: Vec<f32> = (0..z.len())
        .map(|i| {
            let (x, y) = (i % (n + 1), i / (n + 1));
            if x == 0 || y == 0 || x == n || y == n {
                return z[i];
            }
            let s = n + 1;
            (z[i] * 4.0
                + (z[i - 1] + z[i + 1] + z[i - s] + z[i + s]) * 2.0
                + z[i - s - 1]
                + z[i - s + 1]
                + z[i + s - 1]
                + z[i + s + 1])
                / 16.0
        })
        .collect();
    let mut l = Luoi::default();
    let e = 1.0 / n as f32;
    for sau in [false, true] {
        let k = l.d.len() as u32;
        for y in 0..=n {
            for x in 0..=n {
                let i = y * (n + 1) + x;
                let zz = z2[i];
                let gx = (z2[if x < n { i + 1 } else { i }] - z2[if x > 0 { i - 1 } else { i }]) / (2.0 * e);
                let gy = (z2[if y < n { i + n + 1 } else { i }] - z2[if y > 0 { i - n - 1 } else { i }]) / (2.0 * e);
                let nn = donvi([-gx, gy, 1.0]);
                let s = if sau { -1.0 } else { 1.0 };
                l.d.push(Di {
                    p: [x as f32 * e - 0.5, 0.5 - y as f32 * e, zz * s],
                    n: [nn[0], nn[1], nn[2] * s],
                    uv: [x as f32 * e, y as f32 * e],
                });
            }
        }
        let s = n as u32 + 1;
        for y in 0..n {
            for x in 0..n {
                let co = (0..2).any(|j| (0..2).any(|i| p[(y * 2 + j) * m + x * 2 + i] >> 24 > 20));
                if !co {
                    continue;
                }
                let a = k + y as u32 * s + x as u32;
                let q = [a, a + s, a + s + 1, a + 1];
                let (t1, t2) = ([q[0], q[1], q[2]], [q[0], q[2], q[3]]);
                for t in [t1, t2] {
                    l.t.push(Tg { i: if sau { [t[0], t[2], t[1]] } else { t }, m: 0xffffff, v: cl::ANH });
                }
            }
        }
    }
    // thành bên: chỗ mép ngoài nối mặt trước với mặt sau
    let q =
        |x: i32, y: i32| x >= 0 && y >= 0 && x < m as i32 && y < m as i32 && p[(y * m as i32 + x) as usize] >> 24 > 110;
    let e2 = 1.0 / m as f32;
    let zb = day * 0.34;
    for y in 0..m as i32 {
        for x in 0..m as i32 {
            if !q(x, y) {
                continue;
            }
            let c = u32m(la_mau(p[(y * m as i32 + x) as usize]).0);
            let (x0, x1, y1, y0) =
                (x as f32 * e2 - 0.5, (x + 1) as f32 * e2 - 0.5, 0.5 - y as f32 * e2, 0.5 - (y + 1) as f32 * e2);
            let uv = [[0.0; 2]; 4];
            let s = e2 * 0.55;
            if !q(x - 1, y) {
                l.bon([[x0 + s, y0, -zb], [x0 + s, y0, zb], [x0 + s, y1, zb], [x0 + s, y1, -zb]], uv, c, 0);
            }
            if !q(x + 1, y) {
                l.bon([[x1 - s, y0, zb], [x1 - s, y0, -zb], [x1 - s, y1, -zb], [x1 - s, y1, zb]], uv, c, 0);
            }
            if !q(x, y - 1) {
                l.bon([[x0, y1 - s, zb], [x1, y1 - s, zb], [x1, y1 - s, -zb], [x0, y1 - s, -zb]], uv, c, 0);
            }
            if !q(x, y + 1) {
                l.bon([[x0, y0 + s, -zb], [x1, y0 + s, -zb], [x1, y0 + s, zb], [x0, y0 + s, zb]], uv, c, 0);
            }
        }
    }
    let l = if b == Ba::Ps1 { l.phang() } else { l };
    HinhBa { l: Rc::new(l), anh: Some(Rc::new(t)), tho: b == Ba::Ps1 }
}

// ───────────── Nhân vật ─────────────
/// Bộ khối rời để ráp người
pub struct Bo {
    b: Ba,
    hop: RL,
    cau: RL,
    tru: RL,
    non: RL,
    than: RL,
    dau: RL,
    chi: RL,
    noi: RL,
    toc: RL,
    vanh: RL,
    da: u32,
    cao_chan: f32,
    cao_than: f32,
    r_dau: f32,
    r_chi: f32,
    rong_vai: f32,
    day: f32,
}
fn bo(b: Ba, thua: bool) -> Bo {
    let mut hop = Luoi::default();
    hop.hop(
        [0.0, -0.5, 0.0],
        [1.0; 3],
        [0xffffff; 6],
        [if matches!(b, Ba::Khoi | Ba::KhoiDem) { cl::HAT } else { 0 }; 6],
    );
    hop.hop([0.0, -0.5, 0.0], [0.0; 3], [0; 6], [0; 6]);
    let (n, nn) = match b {
        Ba::Ps1 => (8, 6),
        Ba::Ps2 => (14, 8),
        _ if thua => (12, 7),
        _ => (22, 14),
    };
    let bc = if thua { 2 } else { 5 };
    let ph = |l: Luoi| if b == Ba::Ps1 { l.phang() } else { l };
    let (cc, ct, rd, rc, rv, dy) = match b {
        Ba::Khoi | Ba::KhoiDem => (0.375, 0.375, 0.125, 0.0625, 0.25, 0.125),
        Ba::Dochoi => (0.37, 0.37, 0.13, 0.092, 0.37, 0.19),
        Ba::Nha => (0.42, 0.32, 0.125, 0.043, 0.25, 0.15),
        Ba::Bong => (0.43, 0.33, 0.12, 0.046, 0.26, 0.16),
        Ba::ThanhPho => (0.4, 0.32, 0.14, 0.05, 0.26, 0.17),
        _ => (0.45, 0.33, 0.108, 0.045, 0.25, 0.14),
    };
    let co = |w: f32, h2: f32, d: f32, r: f32, m: usize| Rc::new(ph(Luoi::hop_bo(w, h2, d, r, m, 0xffffff)));
    let than = match b {
        Ba::Khoi | Ba::KhoiDem => {
            let mut l = Luoi::default();
            l.hop(
                [0.0, -ct / 2.0, 0.0],
                [rv, ct, dy],
                [0xffffff; 6],
                [cl::HAT, cl::HAT, cl::ANH, cl::HAT, cl::HAT, cl::HAT],
            );
            Rc::new(l)
        }
        Ba::Dochoi => co(rv, ct, dy, 0.03, if thua { 1 } else { 3 }),
        Ba::Ps1 => co(rv, ct, dy, 0.05, 1),
        _ => co(rv, ct, dy, 0.072, bc),
    };
    let dau = match b {
        Ba::Khoi | Ba::KhoiDem => {
            let mut l = Luoi::default();
            let d = rd * 2.0;
            l.hop([0.0, -rd, 0.0], [d, d, d], [0xffffff; 6], [cl::HAT, cl::HAT, cl::ANH, cl::HAT, cl::HAT, cl::HAT]);
            for q in &mut l.d {
                if q.n[2] > 0.5 {
                    q.uv = [q.p[0] / d + 0.5, 0.5 - q.p[1] / d];
                }
            }
            Rc::new(l)
        }
        Ba::Dochoi => {
            let mut l = Luoi::hop_bo(rd * 1.9, rd * 1.9, rd * 1.9, rd * 0.8, if thua { 3 } else { 6 }, 0xffffff);
            for q in &mut l.d {
                q.uv = [q.p[0] / (rd * 2.0) + 0.5, 0.5 - q.p[1] / (rd * 2.0)];
            }
            l.them(&Luoi::tru(rd * 0.42, rd * 0.42, rd * 0.22, 14, 0xffffff), &Mt::ID.di(0.0, rd * 0.93, 0.0));
            Rc::new(l)
        }
        _ => {
            let l = Luoi::cau(rd, n, 0xffffff);
            let mut o = Luoi::default();
            o.them(&l, &Mt::ID.co(0.96, 1.12, 1.0));
            for q in &mut o.d {
                q.uv = [q.p[0] / (rd * 2.0) + 0.5, 0.5 - q.p[1] / (rd * 2.0)];
            }
            let mut o = ph(o);
            if b == Ba::Ps1 {
                for q in &mut o.d {
                    q.uv = [q.p[0] / (rd * 2.0) + 0.5, 0.5 - q.p[1] / (rd * 2.0)];
                }
            }
            Rc::new(o)
        }
    };
    let mut dau2 = (*dau).clone();
    for t in &mut dau2.t {
        let z = t.i.iter().map(|i| dau2.d[*i as usize].p[2]).sum::<f32>();
        if !la_khoi(b) {
            t.v = if z > 0.0 { cl::ANH } else { 0 };
        }
    }
    let mut than2 = (*than).clone();
    for q in &mut than2.d {
        q.uv = [q.p[0] / rv + 0.5, 0.5 - q.p[1] / ct];
    }
    if !la_khoi(b) {
        for t in &mut than2.t {
            t.v = cl::ANH;
        }
    }
    // tóc: nửa cầu ôm đầu, chừa mặt
    let mut toc = Luoi::default();
    let r = rd * if la_khoi(b) { 1.0 } else { 1.07 };
    if !la_khoi(b) {
        let c = Luoi::cau(r, n + 2, 0xffffff);
        let mut q = Luoi::default();
        q.them(&c, &Mt::ID.co(0.98, 1.12, 1.03));
        for t in &q.t {
            let p: V3 = {
                let s = t.i.iter().fold([0.0; 3], |a, i| cong(a, q.d[*i as usize].p));
                nhan_s(s, 1.0 / 3.0 / rd)
            };
            if p[1] > 0.34 + (p[2].max(0.0)) * 0.34 || (p[2] < 0.12 && p[1] > -0.42) {
                toc.t.push(*t);
            }
        }
        toc.d = q.d;
    }
    let bt = if b == Ba::Ps1 { toc.phang() } else { toc };
    let da = match b {
        Ba::KhoiDem => 0xf4f2fa,
        Ba::Khoi => 0xdca27c,
        Ba::Dochoi => 0xffcf8a,
        Ba::Bong => 0xeab08c,
        Ba::Ps1 => 0xd9a27a,
        Ba::Ps2 => 0xc98f6e,
        Ba::ThanhPho => 0xffd9b8,
        _ => 0xf0bd96,
    };
    Bo {
        b,
        hop: Rc::new(hop),
        cau: Rc::new(ph(Luoi::cau(1.0, n, 0xffffff))),
        tru: Rc::new(ph(Luoi::tru(1.0, 1.0, 1.0, nn, 0xffffff))),
        non: Rc::new(ph(Luoi::tru(1.0, 0.0, 1.0, nn.max(8), 0xffffff))),
        than: Rc::new(than2),
        dau: Rc::new(dau2),
        chi: if b == Ba::Dochoi {
            co(rc * 2.0, 1.0, rc * 2.0, 0.03, if thua { 1 } else { 3 })
        } else {
            Rc::new(ph(Luoi::tru(1.0, 0.86, 1.0, nn, 0xffffff)))
        },
        noi: Rc::new(ph(Luoi::cau(1.0, (nn).max(6), 0xffffff))),
        toc: Rc::new(bt),
        vanh: Rc::new(Luoi::vanh(0.82, 1.0, 40, 0xffffff)),
        da,
        cao_chan: cc,
        cao_than: ct,
        r_dau: rd,
        r_chi: rc,
        rong_vai: rv,
        day: dy,
    }
}
/// Áo vẽ thành ảnh để dán lên thân
fn anh_ao(v: &Vai, b: Ba, ao: Mau) -> Tam {
    let (w, hh) = if la_khoi(b) { (8, 12) } else { (64, 84) };
    let mut t = Tam::moi(w, hh);
    t.aa = !la_khoi(b);
    let (fw, fh) = (w as f32, hh as f32);
    t.do_kin(ao);
    let mut f = |c: u32, x: f32, y: f32, ww: f32, h2: f32| t.to(&pcn(x * fw, y * fh, ww * fw, h2 * fh, 0.0), ID, h(c));
    match v.kieu_ao.as_str() {
        "soc" => {
            for i in 0..5 {
                f(0xffffff, 0.0, 0.1 + i as f32 * 0.2, 1.0, 0.1)
            }
        }
        "blouse" => {
            f(0xffffff, 0.0, 0.0, 0.38, 1.0);
            f(0xffffff, 0.62, 0.0, 0.38, 1.0);
        }
        "yem" => {
            f(0x3f6fb5, 0.16, 0.36, 0.68, 0.7);
            f(0x3f6fb5, 0.0, 0.66, 1.0, 0.4);
            f(0x3f6fb5, 0.18, 0.0, 0.13, 0.5);
            f(0x3f6fb5, 0.69, 0.0, 0.13, 0.5);
        }
        "ao_so" => f(0xffd23a, 0.0, 0.4, 1.0, 0.14),
        "vest" => {
            f(0xffffff, 0.34, 0.0, 0.32, 0.5);
            f(0xd8312b, 0.44, 0.0, 0.12, 0.46);
        }
        _ => {}
    }
    t
}
/// Mặt cho đầu vuông: chấm từng ô trên lưới 16 × 16
fn mat_vuong(mat: &str, noi: f32, t: f32, lech: f32, trang: bool) -> Tam {
    let mut a = Tam::moi(16, 16);
    a.aa = false;
    let mut o =
        |x: i32, y: i32, w: i32, h2: i32, m: u32| a.to(&pcn(x as f32, y as f32, w as f32, h2 as f32, 0.0), ID, h(m));
    let den = 0x241a1c;
    let nham = matches!(mat, "ngu" | "khoc" | "phe") || (t + lech).rem_euclid(3.3) < 0.12;
    let to = matches!(mat, "soc" | "so" | "choang");
    for x in [3, 10] {
        if nham {
            o(x, 8, 3, 1, den);
        } else {
            let (h2, y) = if to { (4, 6) } else { (3, 7) };
            o(x, y, 3, h2, if trang { 0x120e1c } else { 0xffffff });
            if !trang {
                let l = if (t * 0.6 + lech).sin() > 0.3 { 1 } else { 0 };
                o(x + l, y + if to { 1 } else { 0 }, 2, h2 - to as i32, 0x3a56a8);
                o(x + l, y + 1, 1, 1, 0x14182a);
            } else if mat != "gian" {
                o(x, y, 1, 1, 0xffffff);
            }
        }
        if matches!(mat, "gian") {
            o(if x < 8 { x + 1 } else { x }, 6, 2, 1, den);
            o(if x < 8 { x } else { x + 2 }, 5, 1, 1, den);
        } else if matches!(mat, "buon" | "so" | "khoc") {
            o(if x < 8 { x } else { x + 1 }, 5, 2, 1, den);
            o(if x < 8 { x + 2 } else { x }, 4, 1, 1, den);
        } else if mat == "soc" {
            o(x, 4, 3, 1, den);
        }
        if mat == "khoc" {
            o(x + 1, 9, 1, 4, 0x6cc8ff);
        }
    }
    if noi > 0.12 {
        let k = if noi > 0.55 { 3 } else { 2 };
        o(6, 12, 4, k, 0x6a2028);
        if k > 2 {
            o(7, 14, 2, 1, 0xe8707a);
        }
    } else {
        match mat {
            "buon" | "khoc" => {
                o(6, 12, 4, 1, den);
                o(5, 13, 1, 1, den);
                o(10, 13, 1, 1, den);
            }
            "soc" | "choang" => o(7, 11, 2, 3, 0x6a2028),
            "gian" | "so" | "dau" => {
                o(5, 12, 6, 2, 0xffffff);
                o(5, 14, 6, 1, den);
            }
            "cuoi" | "tham" | "yeu" => {
                o(5, 11, 6, 1, den);
                o(5, 12, 6, 2, 0x6a2028);
                o(6, 12, 4, 1, 0xffffff);
            }
            "binh_thuong" | "nghi" | "met" => o(6, 12, 4, 1, den),
            _ => {
                o(6, 13, 4, 1, den);
                o(5, 12, 1, 1, den);
                o(10, 12, 1, 1, den);
            }
        }
    }
    a
}
pub struct ViTri {
    pub p: V3,
    pub cao: f32,
    pub yaw: f32,
    pub ep: f32,
}
/// Ráp một người vào danh sách vẽ; trả về vị trí đỉnh đầu
#[allow(clippy::too_many_arguments)]
fn rap(
    ds: &mut Vec<Cai>,
    bo: &Bo,
    k: &Kieu,
    vai: &Vai,
    vt: &ViTri,
    dang: &str,
    mat: &str,
    noi: f32,
    t: f32,
    lech: f32,
    cam: Option<&HinhBa>,
) -> V3 {
    let b = bo.b;
    let kj = nguoi::khop(dang, t + lech);
    let s = vt.cao * vai.co;
    let ngang = matches!(dang, "chay" | "di");
    let yaw = vt.yaw + if ngang { 0.95 * if vt.yaw < 0.0 { -1.0 } else { 1.0 } } else { 0.0 };
    let ao = vai.ao;
    let quan = u32m(ao.tron(h(0x28324a), 0.72));
    let da = vai.da.map(u32m).unwrap_or(bo.da);
    let (ao, quan) = if b == Ba::KhoiDem { (ao.tron(h(0x14101e), 0.35), 0x1c1826) } else { (ao, quan) };
    let aou = u32m(ao);
    let ngoi = dang == "ngoi";
    let nga = matches!(dang, "nga" | "ngu");
    let goc = Mt::ID.di(vt.p[0], vt.p[1] - kj.nhun * s * 0.9 + if ngoi { -0.2 * s } else { 0.0 }, vt.p[2]).xy(yaw).co(
        s,
        s * vt.ep,
        s,
    );
    let goc = if nga {
        goc.di(0.35, 0.09, 0.0).xz(PI / 2.0 * 0.98)
    } else {
        goc.xz(-kj.nghieng * if ngang { 0.0 } else { 1.0 }).xx(if ngang { 0.13 } else { 0.0 })
    };
    let goc = goc.di(kj.lac, 0.0, 0.0);
    let dv = |ds: &mut Vec<Cai>, l: &RL, m: Mt, c: u32, spec: f32| {
        let mut q = Cai::moi(l, m).son(c);
        q.bong = spec;
        ds.push(q);
    };
    let hong = bo.cao_chan;
    let vai_y = hong + bo.cao_than - bo.r_chi * 0.9;
    let (la, lb) = if la_khoi(b) || b == Ba::Dochoi { (0.19, 0.19) } else { (0.16, 0.16) };
    let chi = |ds: &mut Vec<Cai>, p: [V3; 3], c1: u32, c2: u32, dau: u32, r: f32| {
        if la_khoi(b) {
            let (a, e) = (p[0], p[2]);
            let l = cham(tru(e, a), tru(e, a)).sqrt().max(1e-3);
            let e = cong(a, nhan_s(tru(e, a), 0.375 / l));
            let m = goc.nhan(&Mt::doc(a, e)).di(0.0, 0.5, 0.0).co(r * 2.0, 1.0, r * 2.0);
            dv(ds, &bo.hop, m, c1, 0.0);
            let m = goc.nhan(&Mt::doc(a, e)).di(0.0, 0.86, 0.0).co(r * 2.03, 0.29, r * 2.03);
            dv(ds, &bo.hop, m, dau, 0.0);
            return;
        }
        if b == Ba::Dochoi {
            let (a, e) = (p[0], p[2]);
            let l = cham(tru(e, a), tru(e, a)).sqrt().max(1e-3);
            let e = cong(a, nhan_s(tru(e, a), 0.37 / l));
            let m = goc.nhan(&Mt::doc(a, e));
            dv(ds, &bo.chi, m.di(0.0, 0.5, 0.0), c1, 1.0);
            dv(ds, &bo.chi, m.di(0.0, 0.89, 0.0).co(1.03, 0.24, 1.03), dau, 1.0);
            return;
        }
        for (i, c) in [(0, c1), (1, c2)] {
            dv(ds, &bo.chi, goc.nhan(&Mt::doc(p[i], p[i + 1])).co(r, 1.0, r), c, 0.7);
            dv(ds, &bo.noi, goc.di(p[i][0], p[i][1], p[i][2]).co(r, r, r), c, 0.7);
        }
    };
    // chân
    for (i, d) in [-1.0f32, 1.0].into_iter().enumerate() {
        let x0 = d * if la_khoi(b) {
            0.0625
        } else if b == Ba::Dochoi {
            0.094
        } else {
            0.062
        };
        let (a1, a2) = kj.chan[i];
        let l = hong / 2.0;
        let p: [V3; 3] = if ngoi {
            [[x0, hong, 0.0], [x0, hong, l], [x0, hong - l, l * 1.02]]
        } else if ngang {
            let g = d * a1;
            let e = [x0, hong - g.cos() * l, g.sin() * l];
            let g2 = g - a2.abs() * 0.9;
            [[x0, hong, 0.0], e, [x0, e[1] - g2.cos() * l, e[2] + g2.sin() * l]]
        } else {
            let g = a1 * d * 0.8;
            let e = [x0 + g.sin() * l, hong - g.cos() * l, a2.abs() * 0.12];
            let g2 = (a1 + a2) * d * 0.8;
            [[x0, hong, 0.0], e, [e[0] + g2.sin() * l, e[1] - g2.cos() * l, 0.0]]
        };
        let giay = u32m(h(quan).toi(0.45));
        chi(ds, p, quan, quan, giay, bo.r_chi * if la_khoi(b) || b == Ba::Dochoi { 1.0 } else { 1.12 });
        if !la_khoi(b) && b != Ba::Dochoi {
            dv(ds, &bo.noi, goc.di(p[2][0], p[2][1] + 0.012, p[2][2] + 0.028).co(0.05, 0.034, 0.078), giay, 0.8);
        }
    }
    // thân
    let anh = Rc::new(anh_ao(vai, b, ao));
    let mt = goc.di(0.0, hong + bo.cao_than / 2.0, 0.0);
    let mut q = Cai::moi(&bo.than, mt).son(aou);
    q.anh = Some(anh);
    q.tho = la_khoi(b);
    q.bong = 0.6;
    ds.push(q);
    if vai.kieu_ao == "vay" {
        dv(ds, &bo.non, goc.di(0.0, hong - 0.12, 0.0).co(bo.rong_vai * 0.72, 0.34, bo.day * 1.25), aou, 0.5);
    }
    // tay
    let mut ban = [[0.0; 3]; 2];
    for (i, d) in [-1.0f32, 1.0].into_iter().enumerate() {
        let x0 = d
            * (bo.rong_vai / 2.0
                + if la_khoi(b) {
                    bo.r_chi
                } else if b == Ba::Dochoi {
                    bo.r_chi
                } else {
                    bo.r_chi * 0.35
                });
        let (a1, a2, truoc) = kj.tay[i];
        let p: [V3; 3] = if ngang {
            let g = -d * a1.abs().min(0.9) * a1.signum();
            let e = [x0, vai_y - g.cos() * la, g.sin() * la];
            let g2 = g + 1.0;
            [[x0, vai_y, 0.0], e, [x0, e[1] - g2.cos() * lb, e[2] + g2.sin() * lb]]
        } else {
            let g = a1;
            let zz = if truoc { 0.55 } else { 0.0 };
            let e = [x0 + d * g.sin() * la * (1.0 - zz * 0.35), vai_y - g.cos() * la, zz * la * 0.8];
            let g2 = a1 + a2;
            [
                [x0, vai_y, 0.0],
                e,
                [
                    e[0] + d * g2.sin() * lb * if truoc { 0.92 } else { 1.0 },
                    e[1] - g2.cos() * lb,
                    e[2] + if truoc { lb * 0.62 } else { 0.02 },
                ],
            ]
        };
        let tay_ao = if la_khoi(b) || b == Ba::Dochoi { aou } else { aou };
        chi(
            ds,
            p,
            tay_ao,
            if b == Ba::Nha || b == Ba::Bong || b == Ba::Ps1 || b == Ba::Ps2 { da } else { aou },
            da,
            bo.r_chi * if la_khoi(b) || b == Ba::Dochoi { 1.0 } else { 0.9 },
        );
        ban[i] = p[2];
        if !la_khoi(b) && b != Ba::Dochoi {
            dv(ds, &bo.noi, goc.di(p[2][0], p[2][1], p[2][2]).co(0.05, 0.055, 0.05), da, 0.8);
        } else if b == Ba::Khoi || b == Ba::KhoiDem || b == Ba::Dochoi {
            let v = tru(p[2], p[0]);
            let l = cham(v, v).sqrt().max(1e-3);
            ban[i] = cong(p[0], nhan_s(v, 0.375 / l));
        }
    }
    if let Some(c) = cam {
        let q = if matches!(dang, "cam") { nhan_s(cong(ban[0], ban[1]), 0.5) } else { ban[1] };
        let mut v = Cai::moi(&c.l, goc.di(q[0], q[1] + 0.06, q[2] + 0.07).co(0.27, 0.27, 0.27));
        v.anh = c.anh.clone();
        v.tho = c.tho;
        v.bong = 0.8;
        ds.push(v);
    }
    // đầu
    let rd = bo.r_dau;
    let rc = rd
        * if la_khoi(b) {
            1.0
        } else if b == Ba::Dochoi {
            0.95
        } else {
            1.12
        };
    let gd = goc
        .di(0.0, hong + bo.cao_than + if la_khoi(b) || b == Ba::Dochoi { 0.0 } else { 0.022 }, 0.0)
        .xz(-kj.dau)
        .xx(0.03 * (t * 1.3 + lech).sin())
        .xy(0.1 * (t * 0.7 + lech).sin())
        .di(0.0, rc, 0.0);
    if !la_khoi(b) && b != Ba::Dochoi {
        dv(ds, &bo.tru, goc.di(0.0, hong + bo.cao_than - 0.03, 0.0).co(0.04, 0.09, 0.04), da, 0.5);
    }
    let mut q = Cai::moi(&bo.dau, gd).son(da);
    q.anh = Some(Rc::new(if la_khoi(b) {
        mat_vuong(mat, noi, t, lech, b == Ba::KhoiDem)
    } else {
        nguoi::anh_mat(
            &KN {
                mat: if b == Ba::Dochoi || b == Ba::ThanhPho { nguoi::MatK::Cham } else { nguoi::MatK::Trang },
                ma: None,
                ..k.ng
            },
            vai,
            mat,
            noi,
            t,
            lech,
            if b == Ba::Ps1 { 40 } else { 128 },
        )
    }));
    q.tho = la_khoi(b) || b == Ba::Ps1;
    q.bong = 0.8;
    ds.push(q);
    let mt = u32m(vai.mau_toc);
    if b != Ba::KhoiDem {
        let toc = vai.toc.as_str();
        if la_khoi(b) {
            if !toc.is_empty() {
                let d = rd * 2.0;
                let hp = |ds: &mut Vec<Cai>, x: f32, y: f32, z: f32, w: f32, h2: f32, dd: f32| {
                    dv(ds, &bo.hop, gd.di(x * d, y * d, z * d).co(w * d, h2 * d, dd * d), mt, 0.0)
                };
                hp(ds, 0.0, 0.42, -0.01, 1.05, 0.2, 1.06);
                hp(ds, 0.0, 0.1, -0.44, 1.05, 0.84, 0.2);
                for x in [-0.46, 0.46] {
                    hp(ds, x, 0.18, -0.12, 0.13, 0.5, 0.75);
                }
                if toc == "dai" {
                    hp(ds, 0.0, -0.45, -0.44, 1.05, 0.9, 0.2);
                    for x in [-0.46, 0.46] {
                        hp(ds, x, -0.35, -0.2, 0.13, 1.0, 0.5);
                    }
                }
                if toc == "duoi_ga" || toc == "bui" {
                    hp(ds, 0.0, 0.2, -0.72, 0.4, 0.4, 0.4);
                }
            }
        } else if b == Ba::Bong && toc.is_empty() {
        } else if !toc.is_empty() && toc != "hoi" && toc != "mot_soi" {
            dv(ds, &bo.toc, gd, mt, 0.5);
            match toc {
                "dai" => {
                    dv(ds, &bo.noi, gd.di(0.0, -rd * 0.7, -rd * 0.5).co(rd * 1.02, rd * 1.25, rd * 0.55), mt, 0.5);
                }
                "dung" => {
                    for i in 0..7 {
                        let a = i as f32 * TAU / 7.0;
                        let m = gd
                            .di(a.cos() * rd * 0.55, rd * 0.85, a.sin() * rd * 0.5 - rd * 0.1)
                            .xz(-a.cos() * 0.6)
                            .xx(a.sin() * 0.6)
                            .co(rd * 0.3, rd * 0.62, rd * 0.3);
                        dv(ds, &bo.non, m, mt, 0.5);
                    }
                }
                "bui" => dv(ds, &bo.noi, gd.di(0.0, rd * 1.35, -rd * 0.2).co(rd * 0.42, rd * 0.4, rd * 0.42), mt, 0.5),
                "duoi_ga" => {
                    dv(ds, &bo.noi, gd.di(0.0, rd * 0.3, -rd * 1.2).co(rd * 0.32, rd * 0.32, rd * 0.32), mt, 0.5);
                    dv(ds, &bo.noi, gd.di(0.0, -rd * 0.35, -rd * 1.35).co(rd * 0.26, rd * 0.75, rd * 0.24), mt, 0.5);
                }
                "xoan" => {
                    for i in 0..9 {
                        let a = i as f32 * TAU / 9.0;
                        dv(
                            ds,
                            &bo.noi,
                            gd.di(
                                a.cos() * rd * 0.75,
                                rd * (0.62 + 0.16 * (i % 2) as f32),
                                a.sin() * rd * 0.7 - rd * 0.12,
                            )
                            .co(rd * 0.42, rd * 0.4, rd * 0.42),
                            mt,
                            0.5,
                        );
                    }
                }
                _ => {}
            }
        }
    }
    if !vai.kinh.is_empty() && !la_khoi(b) {
        let m = if vai.kinh == "ram" { 0x15151a } else { 0x2a2a30 };
        for d in [-1.0f32, 1.0] {
            if vai.kinh == "ram" {
                dv(ds, &bo.hop, gd.di(d * rd * 0.42, rd * 0.06, rd * 0.96).co(rd * 0.66, rd * 0.44, rd * 0.12), m, 1.6);
            } else {
                let mut q =
                    Cai::moi(&bo.vanh, gd.di(d * rd * 0.4, rd * 0.05, rd * 1.04).co(rd * 0.36, rd * 0.36, 1.0)).son(m);
                q.che = false;
                ds.push(q);
            }
        }
        dv(ds, &bo.hop, gd.di(0.0, rd * 0.06, rd * 1.02).co(rd * 0.24, rd * 0.07, rd * 0.06), m, 0.5);
    }
    // mũ
    let mm = |x: u32| vai.mau_mu.map(u32m).unwrap_or(x);
    let dinh = rc * 0.86;
    let kho = la_khoi(b);
    let trong = if kho { &bo.hop } else { &bo.noi };
    match vai.mu.as_str() {
        "" => {}
        "non_la" => dv(ds, &bo.non, gd.di(0.0, dinh * 0.62, 0.0).co(rd * 1.9, rd * 0.95, rd * 1.9), 0xeed9a0, 0.3),
        "len" | "luoi_trai" | "bao_ho" => {
            let c = mm(match vai.mu.as_str() {
                "len" => 0xd8483b,
                "bao_ho" => 0xf6b52a,
                _ => 0x2f63c9,
            });
            if kho {
                dv(ds, &bo.hop, gd.di(0.0, rd * 0.85, 0.0).co(rd * 2.16, rd * 0.7, rd * 2.16), c, 0.0);
            } else {
                dv(ds, &bo.noi, gd.di(0.0, dinh * 0.52, -rd * 0.02).co(rd * 1.1, rd * 0.86, rd * 1.12), c, 0.8);
                if vai.mu == "len" {
                    dv(
                        ds,
                        &bo.tru,
                        gd.di(0.0, dinh * 0.42, 0.0).co(rd * 1.13, rd * 0.26, rd * 1.15),
                        u32m(h(c).nhat(0.2)),
                        0.4,
                    );
                }
            }
            if vai.mu != "len" {
                dv(
                    ds,
                    trong,
                    gd.di(0.0, dinh * 0.56, rd * 1.05).co(
                        rd * if kho { 1.7 } else { 0.85 },
                        rd * 0.14,
                        rd * if kho { 1.0 } else { 0.72 },
                    ),
                    u32m(h(c).toi(0.18)),
                    0.6,
                );
            }
        }
        "dau_bep" => {
            dv(ds, &bo.tru, gd.di(0.0, dinh * 0.7, 0.0).co(rd * 0.82, rd * 0.6, rd * 0.82), 0xfbfaf6, 0.3);
            dv(
                ds,
                trong,
                gd.di(0.0, dinh * 0.7 + rd * 0.8, 0.0).co(
                    rd * if kho { 2.2 } else { 1.12 },
                    rd * 0.62,
                    rd * if kho { 2.2 } else { 1.12 },
                ),
                0xfbfaf6,
                0.3,
            );
        }
        "vuong_mien" => {
            for i in 0..6 {
                let a = i as f32 * TAU / 6.0;
                dv(
                    ds,
                    &bo.non,
                    gd.di(a.cos() * rd * 0.72, dinh * 0.72, a.sin() * rd * 0.72).co(rd * 0.34, rd * 0.7, rd * 0.34),
                    0xffcc33,
                    1.5,
                );
            }
        }
        "tot_nghiep" => {
            dv(ds, &bo.tru, gd.di(0.0, dinh * 0.6, 0.0).co(rd * 0.85, rd * 0.4, rd * 0.85), 0x2b2b3a, 0.4);
            dv(
                ds,
                &bo.hop,
                gd.di(0.0, dinh * 0.6 + rd * 0.44, 0.0).xy(0.6).co(rd * 2.3, rd * 0.1, rd * 2.3),
                0x34344a,
                0.4,
            );
        }
        "cao_boi" => {
            dv(ds, &bo.tru, gd.di(0.0, dinh * 0.66, 0.0).co(rd * 1.75, rd * 0.09, rd * 1.5), 0xa8683a, 0.3);
            dv(ds, &bo.tru, gd.di(0.0, dinh * 0.7, 0.0).co(rd * 0.8, rd * 0.72, rd * 0.8), 0xa8683a, 0.3);
        }
        "phu_thuy" => {
            let c = mm(0x5b3a9e);
            dv(ds, &bo.tru, gd.di(0.0, dinh * 0.66, 0.0).co(rd * 1.7, rd * 0.08, rd * 1.7), c, 0.3);
            dv(ds, &bo.non, gd.di(0.0, dinh * 0.7, 0.0).co(rd * 0.9, rd * 1.9, rd * 0.9), c, 0.3);
        }
        "tai_meo" => {
            for d in [-1.0, 1.0] {
                dv(
                    ds,
                    &bo.non,
                    gd.di(d * rd * 0.6, dinh * 0.7, 0.0).xz(-d * 0.3).co(rd * 0.42, rd * 0.75, rd * 0.26),
                    mm(0xf0a45a),
                    0.4,
                );
            }
        }
        "bang_do" => dv(
            ds,
            &bo.tru,
            gd.di(0.0, rd * 0.36, 0.0).co(
                rd * if kho { 1.15 } else { 1.09 },
                rd * 0.3,
                rd * if kho { 1.15 } else { 1.12 },
            ),
            mm(0xe23b2e),
            0.4,
        ),
        "phi_hanh" => {
            let mut q = Cai::moi(&bo.cau, gd.co(rd * 1.5, rd * 1.5, rd * 1.5)).son(0xcfe6ff);
            q.mo = 0.24;
            q.che = false;
            q.bong = 3.0;
            ds.push(q);
        }
        _ => {}
    }
    if vai.rau && !la_khoi(b) {
        dv(ds, &bo.noi, gd.di(0.0, -rd * 0.72, rd * 0.42).co(rd * 0.7, rd * 0.62, rd * 0.6), u32m(vai.mau_rau), 0.3);
    }
    if ngoi {
        dv(ds, &bo.hop, goc.di(0.0, hong - 0.06, 0.03).co(0.36, 0.07, 0.34), 0xc98a52, 0.3);
        for (a, c) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            dv(ds, &bo.hop, goc.di(a * 0.15, hong - 0.21, 0.03 + c * 0.13).co(0.035, 0.26, 0.035), 0xa86f3e, 0.3);
        }
    }
    if b == Ba::Nha {
        let g = Luoi::tru(1.0, 0.0, 1.0, 6, 0xffffff).phang();
        let p = gd.d([0.0, rc * 1.35, 0.0]);
        let m = Mt::ID.di(p[0], p[1] + 0.2 * s + 0.02 * (t * 2.0).sin(), p[2]).xy(t * 1.6);
        let g = Rc::new(g);
        for d in [1.0, -1.0] {
            let mut q = Cai::moi(&g, m.co(0.058 * s, 0.12 * s * d, 0.058 * s))
                .son(if matches!(mat, "gian" | "buon" | "khoc" | "so") { 0xf0a030 } else { 0x6fe03a });
            q.sang = 0.45;
            q.che = false;
            ds.push(q);
        }
    }
    gd.d([0.0, rc, 0.0])
}

// ───────────── Một cảnh 3D ─────────────
pub struct Canh3 {
    b: Ba,
    k: &'static Kieu,
    kh: Khung,
    goc: Cam,
    che_do: Goc3,
    gioi: Rc<Gioi>,
    bo: Rc<Bo>,
    vat: Vec<(Rc<HinhBa>, V3, f32, f32, Lac, usize)>,
    nguoi: Vec<(DatNguoi, V3, f32, Option<Rc<HinhBa>>)>,
    cot: Vec<(V3, f32, f32, f32, u32, f32)>,
    vang: Vec<(V3, f32, f32)>,
    duong: Option<(Vec<V3>, DatDuong, Option<Rc<HinhBa>>, f32)>,
    dam: Option<(String, String, bool)>,
    quay: String,
    i: usize,
    dai: f32,
    a: f32,
    hat: u32,
}
impl Canh3 {
    /// Phép đổi toạ độ từ khung bố cục sang khung hình lúc `t`
    pub fn quay(&self, t: f32) -> Quay {
        let n = cam_luc(&self.goc, self.kh, self.a, &self.quay, self.i, t, self.dai, self.che_do);
        let p = [0.0, 0.9, 0.0];
        let z = (n.f / n.sau(p)) / (self.goc.f / self.goc.sau(p));
        Quay {
            z,
            cx: self.kh.w / 2.0,
            cy: self.kh.h / 2.0,
            dx: 0.0,
            dy: 0.0,
            ba: Some((self.goc, n, self.che_do == Goc3::Dat)),
        }
    }
}
pub fn goc_canh(b: Ba, dat: bool) -> Goc3 {
    if dat {
        Goc3::Dat
    } else if matches!(b, Ba::Nha | Ba::ThanhPho) {
        Goc3::Cao
    } else {
        Goc3::Dung
    }
}
impl Kho3 {
    pub fn bo(&self, b: Ba) -> Rc<Bo> {
        let mut q = self.bo.borrow_mut();
        if q.as_ref().map(|x| x.b) != Some(b) {
            *q = Some(Rc::new(bo(b, false)));
        }
        q.as_ref().unwrap().clone()
    }
    fn bo_thua(&self, b: Ba) -> Rc<Bo> {
        let mut q = self.bo_thua.borrow_mut();
        if q.as_ref().map(|x| x.b) != Some(b) {
            *q = Some(Rc::new(bo(b, true)));
        }
        q.as_ref().unwrap().clone()
    }
    pub fn khoi(&self, b: Ba, k: &Kieu, hi: &Hinh) -> Rc<HinhBa> {
        if let Some(h) = self.hinh.borrow().get(&hi.ma) {
            return h.clone();
        }
        let r = Rc::new(khoi_hinh(b, k, hi));
        let mut m = self.hinh.borrow_mut();
        if m.len() > 40 {
            m.clear();
        }
        m.insert(hi.ma.clone(), r.clone());
        r
    }
    pub fn gioi(&self, b: Ba, ma: &str) -> Rc<Gioi> {
        let ma = if b == Ba::ThanhPho { "@" } else { ma };
        if let Some(g) = self.gioi.borrow().iter().find(|g| g.0 == ma) {
            return g.1.clone();
        }
        let r = Rc::new(dung_gioi(b, ma));
        let mut m = self.gioi.borrow_mut();
        if m.len() > 3 {
            m.remove(0);
        }
        m.push((ma.into(), r.clone()));
        r
    }
    /// Dựng cảnh từ các món đã đặt theo bố cục 2D
    #[allow(clippy::too_many_arguments)]
    pub fn dung(&self, k: &'static Kieu, kh: Khung, ba: Ba3, noi: &str, quay: &str, i: usize, dai: f32) -> Canh3 {
        let b = k.ba.unwrap();
        let che_do = goc_canh(b, ba.dat);
        let goc = cam_goc(b, kh, che_do);
        let gioi = self.gioi(b, noi);
        let bo = self.bo(b);
        let dv = |z: f32| goc.f / z;
        let co_nguoi = !ba.nguoi.is_empty();
        let vat = ba
            .vat
            .into_iter()
            .map(|v| {
                let h3 = self.khoi(b, k, &v.hi);
                let (p, co) = if che_do == Goc3::Dat {
                    let p = goc.toi_dat(v.x, v.y + v.co * 0.3);
                    let co = v.co / dv(goc.sau(p));
                    ([p[0], co * 0.55, p[2]], co)
                } else {
                    let zz = if co_nguoi { 0.12 } else { 0.0 } + (v.j % 3) as f32 * 0.05;
                    let p = goc.toi_z(v.x, v.y, zz);
                    let co = v.co / dv(goc.sau(p));
                    ([p[0], p[1].max(co * 0.52), p[2]], co)
                };
                (h3, p, co * 0.96, v.luc, v.lac, v.j)
            })
            .collect();
        let nguoi = ba
            .nguoi
            .into_iter()
            .map(|n| {
                let p = goc.toi_dat(n.x, n.y);
                let p = if p[2] > 2.4 || p[2] < -8.0 {
                    let q = goc.toi_z(n.x, n.y, 0.3);
                    [q[0], 0.0, 0.3]
                } else {
                    p
                };
                let cao = n.s * 0.93 / dv(goc.sau([p[0], 0.8, p[2]]));
                let c = n.cam.as_ref().map(|h2| self.khoi(b, k, h2));
                (n, p, cao, c)
            })
            .collect();
        let cot = ba
            .cot
            .into_iter()
            .map(|c| {
                let p = goc.toi_z(c.x, c.y, 0.0);
                let s = dv(goc.sau(p));
                ([p[0], p[1].max(0.0), 0.0], c.w / s, c.h / s, (c.w / s * 0.7).min(0.5), u32m(c.mau), c.luc)
            })
            .collect();
        let vang = ba
            .vang
            .into_iter()
            .map(|(x, y, r, l)| {
                let p = goc.toi_z(x, y, -0.35);
                let s = dv(goc.sau(p));
                (p, r / s, l)
            })
            .collect();
        let duong = ba.duong.map(|d| {
            let p: Vec<V3> = d.p.iter().map(|q| goc.toi_dat(q.0, q.1)).collect();
            let di = d.di.as_ref().map(|h2| self.khoi(b, k, h2));
            let s = 1.0 / dv(goc.sau(p[p.len() / 2]));
            (p, d, di, s * kh.u)
        });
        Canh3 {
            b,
            k,
            kh,
            goc,
            che_do,
            gioi,
            bo,
            vat,
            nguoi,
            cot,
            vang,
            duong,
            dam: ba.dam,
            quay: quay.into(),
            i,
            dai,
            a: k.quay,
            hat: i as u32,
        }
    }
    /// Ảnh một món 3D trên nền trong, để đặt lên thẻ và bảng
    pub fn anh(&self, b: Ba, k: &Kieu, hi: &Hinh, co: f32, t: f32) -> Tam {
        let h3 = self.khoi(b, k, hi);
        let n = (co * 1.3).ceil().max(8.0) as i32;
        let ti = if b == Ba::Ps1 { 3 } else { 1 };
        let m = (n / ti).max(8);
        let mut g = Tam::moi(m, m);
        let c = Cam::moi(6.0, 0.5, 0.0, 0.08, 0.0, m as f32 / 1.3 * 6.0, m as f32 / 2.0, m as f32 / 2.0);
        let s = Sang {
            huong: donvi([0.4, 0.8, 0.9]),
            nang: [1.0, 0.95, 0.85],
            troi: [0.55, 0.57, 0.62],
            dat: [0.36; 3],
            suong: [0.0; 3],
            s0: 90.0,
            s1: 99.0,
            bong: if matches!(b, Ba::Bong | Ba::Dochoi) { 0.35 } else { 0.08 },
            sac: 36.0,
            ria: [0.0; 3],
            den: vec![],
            tam: [0.0; 3],
            ban_kinh: 1.2,
            mem: 1,
            vuong: b == Ba::Ps1,
        };
        let khoa = 0x00ff01u32 | 0xff000000;
        for p in g.px() {
            *p = khoa;
        }
        let mut q = Cai::moi(&h3.l, Mt::ID.xy(0.42 * (t * 1.1).sin() + 0.12).co(0.97, 0.97, 0.97));
        q.anh = h3.anh.clone();
        q.tho = h3.tho;
        self.may.borrow_mut().ve(&mut g, &c, &s, &[q], b == Ba::Ps1);
        for p in g.px() {
            if *p == khoa {
                *p = 0;
            }
        }
        vien_mem(&mut g);
        if ti > 1 {
            let mut o = Tam::moi(n, n);
            o.aa = false;
            o.dat(&g, Transform::from_scale(n as f32 / m as f32, n as f32 / m as f32), 1.0);
            o
        } else {
            g
        }
    }
    pub fn ve(&self, c: &Canh3, g: &mut Tam, l: &Luc) {
        let k = c.k;
        let b = c.b;
        let mut cam = cam_luc(&c.goc, c.kh, c.a, &c.quay, c.i, l.t, c.dai, c.che_do);
        let (w, hh) = (g.w, g.h);
        let ti = match b {
            Ba::Ps1 => ((w.min(hh) as f32 / 270.0).round() as i32).max(1),
            Ba::Ps2 => ((w.min(hh) as f32 / 540.0).round() as i32).max(1),
            _ => 1,
        };
        let mut dem = self.dem.borrow_mut();
        let nho = ti > 1;
        if nho {
            let (a, e) = (w / ti, hh / ti);
            if dem.0.as_ref().map(|t| (t.w, t.h)) != Some((a, e)) {
                dem.0 = Some(Tam::moi(a, e));
            }
            let k2 = 1.0 / ti as f32;
            cam = cam.doi_co(k2, cam.cx * k2, cam.cy * k2);
        }
        let g2: &mut Tam = if nho { dem.0.as_mut().unwrap() } else { g };
        troi(g2, &c.gioi, &cam, b, l.tt);
        let ds = self.gom(c, l);
        self.may.borrow_mut().ve(g2, &cam, &c.gioi.sang, &ds, b == Ba::Ps1);
        if b != Ba::Ps1 {
            min_mep(g2);
        }
        if nho {
            let o = dem.0.as_ref().unwrap();
            if b == Ba::Ps1 {
                let (a, w2) = (o.w as usize, g.w as usize);
                let s = o.pxr();
                let d = g.px();
                for (y, r) in d.chunks_mut(w2).enumerate() {
                    let yy = (y / ti as usize).min(o.h as usize - 1);
                    let sr = &s[yy * a..(yy + 1) * a];
                    for (x, p) in r.iter_mut().enumerate() {
                        *p = sr[(x / ti as usize).min(a - 1)];
                    }
                }
            } else {
                g.dat_nhanh(o, Transform::from_scale(w as f32 / o.w as f32, hh as f32 / o.h as f32), 1.0);
            }
        }
        let _ = k;
    }
    /// Gom mọi thứ cần vẽ lúc này
    fn gom(&self, c: &Canh3, l: &Luc) -> Vec<Cai> {
        let mut ds = vec![{
            let mut g = Cai::moi(&c.gioi.l, Mt::ID);
            g.tinh = true;
            g.bong = if c.gioi.trong_nha { 0.5 } else { 0.25 };
            g
        }];
        ds.extend(c.gioi.trong.iter().cloned());
        let (b, k) = (c.b, c.k);
        let u1 = 1.0 / 340.0;
        let nhin = l.tt;
        for (p, w, hc, d, m, luc) in &c.cot {
            let q = l.t - luc;
            if q <= 0.0 {
                continue;
            }
            let e = ra(kep(q / 0.8));
            let mut v =
                Cai::moi(&c.bo.hop, Mt::ID.di(p[0], p[1] + hc * e / 2.0, p[2]).co(*w, (hc * e).max(0.004), *d)).son(*m);
            v.bong = 0.8;
            ds.push(v);
        }
        for (p, r, luc) in &c.vang {
            let q = l.t - luc;
            if q <= 0.0 {
                continue;
            }
            match b {
                Ba::Bong => {
                    for i in 0..3 {
                        let e = (q * 0.55 + i as f32 / 3.0).fract();
                        let s = r * (0.35 + e * 1.1);
                        let mut v = Cai::moi(&c.bo.vanh, Mt::ID.di(p[0], p[1], p[2]).co(s, s, 1.0)).son(0xff2a2a);
                        v.mo = (1.0 - e) * 0.85 * kep(q / 0.3);
                        v.che = false;
                        ds.push(v);
                    }
                }
                Ba::Ps2 => {
                    let g = Rc::new(Luoi::tru(1.0, 1.0, 1.0, 26, 0xff4fa0).son(0xff4fa0, cl::SANG));
                    for (s, a) in [(0.72, 0.3), (0.62, 0.22)] {
                        let mut v = Cai::moi(
                            &g,
                            Mt::ID.di(p[0], 0.02, p[2] + 0.35).co(r * s, 0.5 + 0.06 * (nhin * 3.0).sin(), r * s * 0.6),
                        );
                        v.mo = a;
                        v.che = false;
                        ds.push(v);
                    }
                }
                Ba::Dochoi | Ba::Khoi => {
                    let mut t = Luoi::default();
                    for i in 0..10 {
                        let a = i as f32 * TAU / 10.0 + l.t * 0.3;
                        let e = TAU / 40.0;
                        let f = |a: f32| [a.cos() * r * 1.25, a.sin() * r * 1.25, 0.0];
                        t.tam([[0.0; 3], f(a - e), f(a + e)], [[0.0; 2]; 3], u32m(k.nhan), cl::SANG);
                    }
                    let e = bat(kep(q / 0.4)).max(0.02);
                    let mut v = Cai::moi(&Rc::new(t), Mt::ID.di(p[0], p[1], p[2]).co(e, e, 1.0));
                    v.mo = 0.5;
                    v.che = false;
                    ds.push(v);
                }
                Ba::ThanhPho => {
                    let e = (q * 0.6).fract();
                    let s = r * (0.3 + e * 0.9);
                    let mut v =
                        Cai::moi(&c.bo.vanh, Mt::ID.di(p[0], 0.05, 0.0).xx(-PI / 2.0).co(s, s, 1.0)).son(0x2f7bf6);
                    v.mo = (1.0 - e) * 0.6;
                    v.che = false;
                    ds.push(v);
                }
                _ => {}
            }
        }
        for (h3, p, co, luc, lac, j) in &c.vat {
            let q = l.t - luc;
            let Some(d) = hien(k.vao, q, 1.0, *j) else { continue };
            let ph = *j as f32 * 1.7;
            let (mut y, mut s) = (p[1] - d.dy * u1, d.s.max(0.02));
            let x = p[0] + d.dx * u1;
            let g;
            match lac {
                Lac::Noi | Lac::Khong => {
                    y += (l.t * 1.9 + ph).sin() * 0.03;
                    g = 0.38 * (l.t * 1.15 + ph).sin();
                }
                Lac::Lac => g = 0.5 * (l.t * 2.0 + ph).sin(),
                Lac::Dap => {
                    s *= 1.0 + 0.04 * (l.t * 4.4 + ph).sin().max(0.0);
                    g = 0.28 * (l.t * 1.1 + ph).sin();
                }
            }
            let g = if b == Ba::Khoi && *lac == Lac::Noi { g * 1.5 } else { g } + (1.0 - kep(q / 0.5)) * 2.4;
            let nghieng = if c.che_do == Goc3::Dat {
                -0.5
            } else if c.che_do == Goc3::Cao {
                -0.22
            } else {
                0.0
            };
            let y = if y < s * co * 0.5 && d.dy.abs() < 1.0 { s * co * 0.5 } else { y };
            let mut v = Cai::moi(&h3.l, Mt::ID.di(x, y, p[2]).xx(nghieng).xy(g).co(co * s, co * s, co * s));
            v.anh = h3.anh.clone();
            v.tho = h3.tho;
            v.bong = 1.0;
            if d.a < 1.0 {
                v.mo = d.a.min(0.99);
            }
            ds.push(v);
        }
        for (n, p, cao, cam) in &c.nguoi {
            let q = if n.hien { l.t - n.luc } else { 9.0 };
            if q < 0.0 {
                continue;
            }
            let (mut ep, mut y, mut x) = (1.0, p[1], p[0]);
            let mut dg = n.dang.as_str();
            match k.vao {
                Vao::Bat | Vao::Diem => ep = (0.1 + 0.9 * bat(kep(q / 0.45))).max(0.1),
                Vao::Roi => y += (1.0 - nay(kep(q / 0.6))) * 2.4,
                Vao::Truot => {
                    let e = ra(kep(q / 0.8));
                    x += (1.0 - e) * if p[0] < 0.0 { -1.6 } else { 1.6 };
                    if e < 0.93 {
                        dg = "di";
                    }
                }
                _ => {}
            }
            if !n.vai.manh.is_empty() {
                self.bia(&mut ds, c, n, [x, y, p[2]], *cao, dg, l, ep);
                continue;
            }
            let yaw = if n.lat {
                -0.42
            } else if c.nguoi.len() > 1 {
                0.42
            } else if p[0] < -0.12 {
                0.24
            } else if p[0] > 0.12 {
                -0.24
            } else {
                0.06
            };
            rap(
                &mut ds,
                &c.bo,
                k,
                &n.vai,
                &ViTri { p: [x, y, p[2]], cao: *cao, yaw, ep },
                dg,
                &n.mat,
                if n.noi { l.m.mo(l.t) } else { 0.0 },
                l.tt,
                n.j as f32 * 0.9,
                cam.as_deref(),
            );
        }
        if let Some((dang, mat, chua)) = &c.dam {
            let thua = self.bo_thua(b);
            let n = if c.kh.doc { 5 } else { 11 };
            for hg in 0..3 {
                for i in 0..n {
                    let x = (i as f32 - (n - 1) as f32 / 2.0 + if hg % 2 == 0 { 0.0 } else { 0.5 }) * 0.66;
                    let z = 0.2 - hg as f32 * 0.85;
                    if *chua && hg == 0 && x.abs() < 0.6 {
                        continue;
                    }
                    let v = Vai::tu(&do_san(k, i * 3 + hg * 5 + (bam(i as i32, hg as i32) * 7.0) as usize));
                    rap(
                        &mut ds,
                        &thua,
                        k,
                        &v,
                        &ViTri {
                            p: [x, 0.0, z],
                            cao: 1.35 * (0.94 + 0.12 * bam(i as i32, hg as i32 + 9)),
                            yaw: bam(i as i32, hg as i32 + 3) - 0.5,
                            ep: 1.0,
                        },
                        dang,
                        mat,
                        0.0,
                        l.tt,
                        bam(i as i32, hg as i32) * 3.0,
                        None,
                    );
                }
            }
        }
        if let Some((p, d, di, u)) = &c.duong {
            self.con_duong(&mut ds, c, p, d, di.as_deref(), *u, l);
        }
        let _ = c.hat;
        ds
    }
    /// Nhân vật có phần vẽ riêng: dựng thành bìa cắt dày đứng trong cảnh
    #[allow(clippy::too_many_arguments)]
    fn bia(&self, ds: &mut Vec<Cai>, c: &Canh3, n: &DatNguoi, p: V3, cao: f32, dg: &str, l: &Luc, ep: f32) {
        let tho = la_khoi(c.b) || c.b == Ba::Ps1;
        let co = if tho { 96.0 } else { 420.0 };
        let (w, h2) = ((co * 1.1) as i32, (co * 1.35) as i32);
        let mut t = Tam::moi(w, h2);
        t.aa = !tho;
        nguoi::ve(
            &mut t,
            &c.k.ng,
            &nguoi::Nv {
                vai: &n.vai,
                x: w as f32 / 2.0,
                y: h2 as f32 - co * 0.07,
                s: co,
                t: l.tt,
                lech: n.j as f32 * 0.9,
                dang: dg,
                mat: &n.mat,
                noi: if n.noi { l.m.mo(l.t) } else { 0.0 },
                lat: n.lat,
                a: 1.0,
                nghieng: 0.0,
                ep: 1.0,
                nhin: None,
                cam: None,
                khong_bong: true,
                hat: 1,
            },
        );
        let t = Rc::new(t);
        let k = cao / 0.93;
        let (fw, fh) = (1.1 * k, 1.35 * k);
        let y0 = -0.07 * k;
        let mut g = Luoi::default();
        g.bon(
            [[-fw / 2.0, y0, 0.0], [fw / 2.0, y0, 0.0], [fw / 2.0, y0 + fh, 0.0], [-fw / 2.0, y0 + fh, 0.0]],
            [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
            0xffffff,
            cl::ANH,
        );
        let g = Rc::new(g);
        let ya = if n.lat { -0.2 } else { 0.16 };
        let day = if tho { 5 } else { 7 };
        for i in 0..day {
            let z = -0.012 * i as f32 * if tho { 1.8 } else { 1.0 };
            let mut q = Cai::moi(
                &g,
                Mt::ID.di(p[0], p[1], p[2]).xy(ya + 0.1 * (l.t * 0.8).sin()).co(1.0, ep, 1.0).di(0.0, 0.0, z),
            );
            q.anh = Some(t.clone());
            q.tho = tho;
            q.bong = 0.1;
            q.sang = if i == 0 { 0.35 } else { 0.0 };
            q.che = i == 0;
            ds.push(q);
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn con_duong(&self, ds: &mut Vec<Cai>, c: &Canh3, p: &[V3], d: &DatDuong, di: Option<&HinhBa>, u: f32, l: &Luc) {
        let b = c.b;
        let dai = |w: f32, y: f32, m: u32, v: u8, toi: f32| -> Luoi {
            let mut g = Luoi::default();
            let n = p.len();
            let f = toi * (n - 1) as f32;
            let mut dl = 0.0;
            for i in 0..n - 1 {
                if i as f32 >= f {
                    break;
                }
                let e = (f - i as f32).min(1.0);
                let (a, q) = (p[i], lv(p[i], p[i + 1], e));
                let h1 = donvi(tru(p[i + 1], if i > 0 { p[i - 1] } else { p[i] }));
                let h3 = donvi(tru(p[(i + 2).min(n - 1)], p[i]));
                let (s1, s2) = ([-h1[2] * w, 0.0, h1[0] * w], [-h3[2] * w, 0.0, h3[0] * w]);
                let l2 = dl + cham(tru(q, a), tru(q, a)).sqrt();
                let r = |a: V3, s: V3, k: f32| [a[0] + s[0] * k, y, a[2] + s[2] * k];
                g.bon(
                    [r(a, s1, 1.0), r(q, s2, 1.0), r(q, s2, -1.0), r(a, s1, -1.0)],
                    [[0.5, dl], [0.5, l2], [-0.5, l2], [-0.5, dl]],
                    m,
                    v,
                );
                let k = g.d.len();
                for q in &mut g.d[k - 4..] {
                    q.n = [0.0, 1.0, 0.0];
                }
                dl = l2;
            }
            g
        };
        let xanh = b == Ba::ThanhPho;
        let mut the = |g: Luoi, s: f32| {
            let mut q = Cai::moi(&Rc::new(g), Mt::ID);
            q.che = false;
            q.sang = s;
            q.bong = 0.2;
            ds.push(q);
        };
        if xanh {
            the(dai(30.0 * u, 0.03, 0xffffff, 0, 1.0), 0.3);
        } else {
            the(
                dai(
                    40.0 * u,
                    0.025,
                    if la_khoi(b) { 0x9a7b4f } else { 0x5a5e6a },
                    if la_khoi(b) { cl::HAT } else { cl::DUONG },
                    1.0,
                ),
                0.0,
            );
        }
        let t = (d.toi)(l.t);
        let mv = if xanh { 0x2f7bf6 } else { u32m(c.k.nhan) };
        if t > 0.002 {
            the(dai(if xanh { 20.0 } else { 9.0 } * u, 0.045, mv, 0, t), if xanh { 0.35 } else { 0.8 });
        }
        for (x, y, luc) in &d.diem {
            let q = c.goc.toi_dat(*x, *y);
            let e = bat(kep((l.t - luc) / 0.35)).max(0.3);
            let m = if l.t > *luc { mv } else { 0xffffff };
            let mut v = Cai::moi(&c.bo.tru, Mt::ID.di(q[0], 0.02, q[2]).co(34.0 * u, 0.05, 34.0 * u)).son(0xffffff);
            v.sang = 0.3;
            ds.push(v);
            let mut v = Cai::moi(&c.bo.tru, Mt::ID.di(q[0], 0.03, q[2]).co(23.0 * u * e, 0.06, 23.0 * u * e)).son(m);
            v.sang = 0.3;
            ds.push(v);
        }
        let n = p.len();
        let f = t * (n - 1) as f32;
        let i = (f as usize).min(n - 2);
        let q = lv(p[i], p[i + 1], f - i as f32);
        let huong = tru(p[i + 1], p[i]);
        if let Some(h3) = di {
            let co = 170.0 * u;
            let mut v = Cai::moi(
                &h3.l,
                Mt::ID
                    .di(q[0], co * 0.5 + 0.05 + 0.015 * (l.t * 14.0).sin(), q[2])
                    .xx(-0.5)
                    .xy(if huong[0] > 0.0 { -0.35 } else { 0.35 })
                    .co(co, co, co),
            );
            v.anh = h3.anh.clone();
            v.tho = h3.tho;
            ds.push(v);
        } else if let Some(vai) = &d.vai {
            let chay = t > 0.01 && t < 0.99 && ((d.toi)(l.t + 0.05) - t).abs() > 1e-4;
            let yaw =
                if chay { huong[0].atan2(huong[2]) - 0.95 * if huong[0] < 0.0 { -1.0 } else { 1.0 } } else { 0.0 };
            let yaw = if chay && huong[0] < 0.0 { yaw.min(-0.01) } else { yaw };
            rap(
                ds,
                &c.bo,
                c.k,
                vai,
                &ViTri { p: [q[0], 0.05, q[2]], cao: 215.0 * u, yaw, ep: 1.0 },
                if chay { "chay" } else { "dung" },
                "vui",
                0.0,
                l.tt,
                0.0,
                None,
            );
        }
    }
}
/// Làm mềm mép của ảnh nền trong
fn vien_mem(g: &mut Tam) {
    let (w, h2) = (g.w as usize, g.h as usize);
    let s: Vec<u32> = g.pxr().to_vec();
    let o = g.px();
    for y in 1..h2 - 1 {
        for x in 1..w - 1 {
            let i = y * w + x;
            let v = [s[i - 1], s[i + 1], s[i - w], s[i + w]];
            let co = v.iter().filter(|p| **p >> 24 > 0).count();
            if (s[i] >> 24 == 0 && co > 0) || (s[i] >> 24 > 0 && co < 4) {
                let mut t = [0u32; 4];
                for p in v.iter().chain([&s[i], &s[i]]) {
                    for (k, q) in t.iter_mut().enumerate() {
                        *q += p >> (8 * k) & 255;
                    }
                }
                o[i] = t.iter().enumerate().fold(0, |a, (k, q)| a | (q / 6) << (8 * k));
            }
        }
    }
}
/// Nền trời: dải màu, sao, mặt trời
fn troi(g: &mut Tam, gi: &Gioi, cam: &Cam, b: Ba, t: f32) {
    let (w, h2) = (g.w as usize, g.h as usize);
    let chan = cam.cy + cam.truoc[1].asin().tan() * cam.f;
    let (a, z) = (gi.tren, gi.duoi);
    let cao = (h2 as f32 * 0.62).max(1.0);
    let bac = b == Ba::Ps1;
    let mut hg = vec![0u32; h2];
    for (y, p) in hg.iter_mut().enumerate() {
        let q = kep((chan - y as f32) / cao);
        let q = if bac { (q * 14.0).floor() / 14.0 } else { q.sqrt() * 0.4 + q * 0.6 };
        *p = mu(z.tron(a, q));
    }
    for (r, c) in g.px().chunks_mut(w).zip(&hg) {
        r.fill(*c);
    }
    let khoi = la_khoi(b) || b == Ba::Ps1;
    let lech = -(cam.phai[2]).asin() * cam.f;
    if gi.sao {
        let mut r = Hat::moi(77);
        let n = 110;
        let c = (h2 as f32 / 540.0).max(0.8);
        let px = g.px();
        for i in 0..n {
            let x = (r.so() * 1.5 - 0.25) * w as f32 + lech;
            let y = r.so() * chan.max(1.0);
            let s = (1.0 + r.so() * 1.6) * c * if khoi { 1.5 } else { 1.0 };
            let al = (0.4 + 0.6 * (t * (1.0 + r.so()) + i as f32).sin().abs()) * kep((chan - y) / (h2 as f32 * 0.2));
            let e = s.round().max(1.0) as i32;
            for j in 0..e {
                for k in 0..e {
                    let (xx, yy) = (x as i32 + k, y as i32 + j);
                    if xx >= 0 && yy >= 0 && (xx as usize) < w && (yy as usize) < h2 {
                        let o = &mut px[yy as usize * w + xx as usize];
                        *o = tron2(*o, 0xffffffff, (al * 230.0) as u32);
                    }
                }
            }
        }
    }
    if let Some((x, y, r, m)) = gi.mat {
        let (x, y, r) =
            (x * w as f32 + lech, y * h2 as f32, r * h2 as f32 * if (w as f32) > h2 as f32 { 1.5 } else { 1.0 });
        let aa = g.aa;
        g.aa = !khoi;
        if khoi {
            g.to(&pcn(x - r, y - r, 2.0 * r, 2.0 * r, 0.0), ID, m);
            g.to(&pcn(x - r * 1.35, y - r * 1.35, 2.7 * r, 2.7 * r, 0.0), ID, m.mo(0.25));
        } else {
            let kin = g.kin();
            g.to_toa(
                &kin,
                ID,
                (x, y),
                r * 4.0,
                &[(0.0, m.mo(0.55)), (0.3, m.mo(0.2)), (1.0, m.mo(0.0))],
                tiny_skia::BlendMode::SourceOver,
            );
            g.to(&pvong(x, y, r), ID, m);
        }
        g.aa = aa;
    }
}
