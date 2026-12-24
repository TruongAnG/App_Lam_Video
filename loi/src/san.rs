//! Sân khấu của một cảnh: máy quay, kho hình vẽ sẵn, cách xuất hiện, và các món vẽ dùng chung cho mọi bố cục.
use crate::{
    ba_d::*,
    ba_may::Cam,
    canh::*,
    chu_ve::*,
    co::{self, *},
    duong::*,
    hinh::{self, Hinh},
    kieu::*,
    mau::*,
    nguoi::{self, *},
    nhip::*,
    tam::*,
};
use std::{cell::RefCell, collections::HashMap, rc::Rc};
/// Máy quay: phóng `z` quanh (cx, cy) rồi dời (dx, dy)
#[derive(Clone, Copy, Debug)]
pub struct Quay {
    pub z: f32,
    pub cx: f32,
    pub cy: f32,
    pub dx: f32,
    pub dy: f32,
    pub ba: Option<(Cam, Cam, bool)>,
}
impl Quay {
    pub const YEN: Quay = Quay { z: 1.0, cx: 0.0, cy: 0.0, dx: 0.0, dy: 0.0, ba: None };
    pub fn p(&self, x: f32, y: f32) -> (f32, f32) {
        if let Some((g, n, d)) = &self.ba {
            let w = if *d { g.toi_dat(x, y) } else { g.toi_z(x, y, 0.0) };
            let q = n.chieu(w);
            return (q.0, q.1);
        }
        ((x - self.cx) * self.z + self.cx + self.dx, (y - self.cy) * self.z + self.cy + self.dy)
    }
    pub fn tr(&self) -> Transform {
        Transform::from_row(
            self.z,
            0.0,
            0.0,
            self.z,
            self.cx * (1.0 - self.z) + self.dx,
            self.cy * (1.0 - self.z) + self.dy,
        )
    }
}
/// Thời điểm đang vẽ: giây trong cảnh, giây trong phim, máy quay, mốc lời
pub struct Luc<'a> {
    pub t: f32,
    pub tt: f32,
    pub q: Quay,
    pub m: &'a Moc,
}
pub type Phan = Box<dyn Fn(&mut Tam, &Luc)>;
/// Vùng đặt nội dung
#[derive(Clone, Copy, Debug)]
pub struct V {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}
impl V {
    pub fn w(&self) -> f32 {
        self.x1 - self.x0
    }
    pub fn h(&self) -> f32 {
        self.y1 - self.y0
    }
    pub fn cx(&self) -> f32 {
        (self.x0 + self.x1) / 2.0
    }
    pub fn cy(&self) -> f32 {
        (self.y0 + self.y1) / 2.0
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lac {
    Khong,
    Noi,
    Lac,
    Dap,
}
/// Trạng thái xuất hiện của một món
#[derive(Clone, Copy, Debug)]
pub struct Dat {
    pub s: f32,
    pub a: f32,
    pub dx: f32,
    pub dy: f32,
    pub g: f32,
}
/// `q` là số giây kể từ lúc món đó được gọi tới
pub fn hien(v: Vao, q: f32, u: f32, j: usize) -> Option<Dat> {
    if q < 0.0 {
        return None;
    }
    let l = if j % 2 == 0 { 1.0 } else { -1.0 };
    let d = Dat { s: 1.0, a: 1.0, dx: 0.0, dy: 0.0, g: 0.0 };
    Some(match v {
        Vao::Bat => {
            let p = kep(q / 0.42);
            Dat { s: bat(p).max(0.02), a: kep(q / 0.07), g: (1.0 - ra(p)) * -0.14 * l, ..d }
        }
        Vao::Mo => {
            let p = ra(kep(q / 0.5));
            Dat { s: 0.95 + 0.05 * p, a: p, dy: (1.0 - p) * 30.0 * u, ..d }
        }
        Vao::Ve => Dat { a: kep(q / 0.05), ..d },
        Vao::Roi => {
            let p = kep(q / 0.55);
            Dat { a: kep(q / 0.06), dy: -(1.0 - nay(p)) * 460.0 * u, g: (1.0 - ra(p)) * 0.2 * l, ..d }
        }
        Vao::Truot => {
            let p = ra(kep(q / 0.55));
            Dat { a: kep(q / 0.18), dx: (1.0 - p) * 260.0 * u * l, ..d }
        }
        Vao::Diem => Dat {
            s: if q < 0.09 {
                0.4
            } else if q < 0.18 {
                0.75
            } else if q < 0.27 {
                1.12
            } else {
                1.0
            },
            ..d
        },
    })
}
/// Các hình đã vẽ sẵn, dùng lại giữa các khung
#[derive(Default)]
pub struct Kho {
    hinh: RefCell<HashMap<(String, i32, u32), Rc<Tam>>>,
}
impl Kho {
    pub fn xoa(&self) {
        self.hinh.borrow_mut().clear()
    }
    /// Hình kèm bóng, tâm ở giữa tấm
    pub fn hinh(&self, k: &Kieu, hi: &Hinh, co: f32, hat: u32, u: f32) -> Rc<Tam> {
        let m = (hi.ma.clone(), co.round() as i32, hat);
        if let Some(t) = self.hinh.borrow().get(&m) {
            return t.clone();
        }
        let a = ve_hinh(k, hi, co, hat, 1.0);
        let (mb, nb, by) = bong_vat(k);
        let t = if mb.a > 0.0 {
            let mut b = Tam::moi(a.w, a.h);
            b.aa = a.aa;
            let z = (co / u / 420.0).clamp(0.35, 1.2);
            b.bong(&a, 0.0, by * u * z, nb * u * z, mb);
            b.dan(&a, 0, 0, 1.0);
            b
        } else {
            a
        };
        let t = Rc::new(t);
        let mut h = self.hinh.borrow_mut();
        if h.len() > 90 {
            h.clear();
        }
        h.insert(m, t.clone());
        t
    }
}
/// Vẽ hình; dạng điểm ảnh to thì vẽ nửa cỡ rồi nhân đôi từng điểm
pub fn ve_hinh(k: &Kieu, hi: &Hinh, co: f32, hat: u32, t: f32) -> Tam {
    if k.hau.diem >= 2 {
        co::hinh(k, hi, (co / 2.0).max(8.0), hat, t).doi2()
    } else {
        co::hinh(k, hi, co, hat, t)
    }
}
/// Vẽ người; dạng điểm ảnh to thì vẽ nửa cỡ rồi nhân đôi
pub fn ve_nguoi(t: &mut Tam, k: &Kieu, n: &Nv) {
    ve_nguoi_ng(t, k, &k.ng, n)
}
pub fn ve_nguoi_ng(t: &mut Tam, k: &Kieu, ng: &KN, n: &Nv) {
    if k.hau.diem < 2 {
        return nguoi::ve(t, ng, n);
    }
    let mut a = Tam::moi((t.w + 1) / 2, (t.h + 1) / 2);
    a.aa = false;
    nguoi::ve(&mut a, ng, &Nv { x: n.x / 2.0, y: n.y / 2.0, s: n.s / 2.0, ..*n });
    t.dan2(&a);
}
pub fn dat_tr(t: &Tam, x: f32, y: f32, s: f32, g: f32) -> Transform {
    let (sn, cs) = g.sin_cos();
    let (a, b, c, d) = (cs * s, sn * s, -sn * s, cs * s);
    let (w, h) = (t.w as f32 / 2.0, t.h as f32 / 2.0);
    Transform::from_row(a, b, c, d, x - a * w - c * h, y - b * w - d * h)
}
pub struct San<'a> {
    pub k: &'static Kieu,
    pub kh: Khung,
    pub da: &'a DuAn,
    pub c: &'a Canh,
    pub m: &'a Moc,
    pub i: usize,
    pub n: usize,
    pub kho: &'a Kho,
    pub kho3: &'a Kho3,
    pub ba: Option<Ba3>,
    pub ds: Vec<Phan>,
    pub nen: Mau,
    pub chu: Mau,
    pub nhan: Mau,
}
impl<'a> San<'a> {
    pub fn u(&self) -> f32 {
        self.kh.u
    }
    pub fn them(&mut self, f: impl Fn(&mut Tam, &Luc) + 'static) {
        self.ds.push(Box::new(f))
    }
    pub fn canh_nen(&self) -> bool {
        tren_canh(self.k)
    }
    /// Lúc món thứ `i` trong `n` món được nhắc tới; lời gợi lấy từ `luc` hoặc chữ của món
    pub fn luc(&self, i: usize, n: usize) -> f32 {
        let Some(h) = self.c.hinh.get(i) else { return self.m.luc("", i, n) };
        let k = if h.luc.trim().is_empty() { &h.chu } else { &h.luc };
        self.m.luc(k, i, n)
    }
    /// Các mốc theo thứ tự tăng dần, cách nhau ít nhất một chút
    pub fn cac_luc(&self, n: usize) -> Vec<f32> {
        crate::canh::cac_luc(self.c, self.m, n)
    }
    pub fn vat(&mut self, e: &str, x: f32, y: f32, co: f32, luc: f32, lac: Lac, goc: f32) -> bool {
        let Some(hi) = hinh::lay(e) else { return false };
        let (k, u) = (self.k, self.kh.u);
        if let Some(b3) = &mut self.ba {
            if !b3.bi_che(x, y) {
                let j = b3.vat.len();
                b3.vat.push(DatVat { hi, x, y, co, luc, lac, j });
                return true;
            }
        }
        let ban: Vec<Rc<Tam>> = if let Some(b) = k.ba {
            vec![Rc::new(self.kho3.anh(b, k, &hi, co, 0.0))]
        } else {
            (0..if k.run > 0.0 { 3 } else { 1 }).map(|h| self.kho.hinh(k, &hi, co, 1 + h, u)).collect()
        };
        let j = self.ds.len();
        let v = k.vao;
        let ph = j as f32 * 1.7;
        self.them(move |t, l| {
            let q = l.t - luc;
            let Some(d) = hien(v, q, u, j) else { return };
            let (mut s, mut g, mut dy) = (d.s * l.q.z, goc + d.g, d.dy);
            match lac {
                Lac::Noi => {
                    dy += (l.t * 1.9 + ph).sin() * 7.0 * u;
                    g += (l.t * 1.3 + ph).sin() * 0.02
                }
                Lac::Lac => g += (l.t * 2.7 + ph).sin() * 0.07,
                Lac::Dap => s *= 1.0 + 0.04 * (l.t * 4.4 + ph).sin().max(0.0),
                _ => {}
            }
            let (x, y) = l.q.p(x + d.dx, y + dy);
            if v == Vao::Ve && q < 0.75 && hi.anh.is_none() {
                let b = ve_hinh(k, &hi, co, 1, em(kep(q / 0.75)).max(0.02));
                t.dat_nhanh(&b, dat_tr(&b, x, y, s, g), 1.0)
            } else {
                let b = &ban[(l.tt * 4.0) as usize % ban.len()];
                t.dat_nhanh(b, dat_tr(b, x, y, s, g), d.a)
            }
        });
        true
    }
    /// Hình đặt nằm nghiêng trên một tấm (dạng mổ xẻ từng lớp và khối nét mảnh)
    pub fn vat_nghieng(&mut self, e: &str, x: f32, y: f32, co: f32, luc: f32, day: f32, tu_y: f32) -> bool {
        let (k, u) = (self.k, self.kh.u);
        let w = co * 1.08;
        let mut a = Tam::moi((w * 1.12) as i32, (w * 1.12) as i32);
        let id = Transform::identity();
        let m = w * 0.06;
        let c = if k.chat == Chat::Net { (TRANG, k.muc) } else { (h(0x1b2126), h(0x46515a)) };
        a.to(&pcn(m, m, w, w, 26.0 * u), id, c.0);
        a.net(&pcn(m, m, w, w, 26.0 * u), id, 3.0 * u, c.1);
        let co_hinh = if let Some(hi) = hinh::lay(e) {
            let b = self.kho.hinh(k, &hi, co * 0.72, 1, u);
            let q = (a.w - b.w) / 2;
            a.dan(&b, q, q, 1.0);
            true
        } else {
            false
        };
        let tr = |x: f32, y: f32, s: f32, w: f32| {
            let (p, q) = (0.82 * s, 0.4 * s);
            Transform::from_row(p, q, -p, q, x, y - q * w)
        };
        self.them(move |t, l| {
            let q = l.t - luc;
            if q < 0.0 {
                return;
            }
            let p = ra(kep(q / 0.7));
            let (x, y) = l.q.p(x, lerp(tu_y, y, p));
            let z = l.q.z;
            let g = w * z;
            if day > 0.0 {
                let (hx, hy) = (0.82 * g, 0.4 * g);
                let d = day * z;
                let mau = if c.0.sang() > 0.5 { h(0xf4f4f7) } else { c.0.toi(0.3) };
                for o in [
                    pdg(&[(x - hx, y), (x, y + hy), (x, y + hy + d), (x - hx, y + d)]),
                    pdg(&[(x + hx, y), (x, y + hy), (x, y + hy + d), (x + hx, y + d)]),
                ] {
                    t.to(&o, id, mau.mo(p));
                    t.net(&o, id, 1.8 * u, c.1.mo(p));
                }
            }
            t.dat_nhanh(&a, tr(x, y, z, a.w as f32), kep(q / 0.25));
        });
        co_hinh
    }
    pub fn vai(&self, ai: &str, j: usize) -> (Rc<Vai>, bool) {
        let n = ai.trim();
        let tim = |s: &str| {
            self.da
                .nhan_vat
                .iter()
                .find(|v| !s.is_empty() && (v.ma == s || crate::chu::bo_dau(&v.ten) == crate::chu::bo_dau(s)))
        };
        if let Some(v) = tim(n).or_else(|| if n.is_empty() || j == 0 { self.da.nhan_vat.get(j) } else { None }) {
            return (Rc::new(Vai::tu(v)), true);
        }
        let i = if n.is_empty() { j } else { (bam_chu(&crate::chu::bo_dau(n)) % 97) as usize };
        (Rc::new(Vai::tu(&do_san(self.k, i))), false)
    }
    /// Nhân vật thứ `j` của cảnh, chân đặt tại (x, y), cao chừng `s`
    #[allow(clippy::too_many_arguments)]
    pub fn nguoi(&mut self, j: usize, x: f32, y: f32, s: f32, luc: f32, lat: bool, dang0: &str) {
        let c = self.c.nguoi.get(j).cloned().unwrap_or_default(); /* người nổi bật giữa đám đông là nhân vật chính của video */
        let giua = self.c.bo_cuc == "dam_dong" && !self.da.nhan_vat.is_empty();
        let (vai, _) = self.vai(&c.ai, if giua { 0 } else { j });
        let (k, u) = (self.k, self.kh.u);
        let dang = if nguoi::TEN_DANG.iter().any(|d| d.0 == c.dang) { c.dang.clone() } else { dang0.to_string() };
        let mat = if nguoi::TEN_MAT.iter().any(|d| d.0 == c.mat) { c.mat.clone() } else { "vui".into() };
        let ai_noi = self.c.nguoi.iter().any(|n| co_noi(&n.noi));
        let noi = co_noi(&c.noi) || (!ai_noi && j == 0 && !matches!(dang.as_str(), "ngu" | "nga" | "an"));
        let cam = hinh::lay(&c.cam).map(|hi| Rc::new(co::hinh(k, &hi, (s * 0.3).max(24.0), 1, 1.0)));
        let dang = if cam.is_some() && !matches!(dang.as_str(), "cam" | "cam_tay" | "dien_thoai" | "an") {
            "cam_tay".to_string()
        } else {
            dang
        };
        let hien = luc > 0.3 || self.i == 0;
        if let Some(b3) = &mut self.ba {
            b3.nguoi.push(DatNguoi { vai, j, x, y, s, luc, hien, lat, dang, mat, noi, cam: hinh::lay(&c.cam) });
            return;
        }
        let v = k.vao;
        let que = !self.canh_nen() && k.ng.bong.is_none() && k.ba.is_none();
        let nhip = matches!(k.nen, Nen::Rieng(R::ChuDong));
        let net = if nhip { self.chu } else { self.k.muc };
        let mut ng = k.ng;
        if nhip {
            ng.muc = self.chu;
            if self.chu.sang() > 0.5 {
                ng.da = self.chu;
                ng.muc_mat = h(0x0e0f0e);
            } else {
                ng.da = h(0xf1eee6);
            }
        }
        let so = if k.ng.run > 0.0 { 3 } else { 1 };
        self.them(move |t, l| {
            let q = if hien { l.t - luc } else { 9.0 };
            if q < 0.0 {
                return;
            }
            let (mut a, mut ep, mut dx, mut dy) = (1.0, 1.0, 0.0, 0.0);
            let mut dg = dang.as_str();
            match v {
                Vao::Bat | Vao::Diem => ep = (0.15 + 0.85 * bat(kep(q / 0.45))).max(0.15),
                Vao::Mo | Vao::Ve => a = kep(q / 0.4),
                Vao::Roi => {
                    dy = -(1.0 - nay(kep(q / 0.6))) * 700.0 * u;
                }
                Vao::Truot => {
                    let p = ra(kep(q / 0.8));
                    dx = (1.0 - p) * if x < 540.0 * u { -500.0 } else { 500.0 } * u;
                    if p < 0.93 {
                        dg = "di"
                    }
                }
            }
            let (px, py) = l.q.p(x + dx, y + dy);
            if que {
                let (gx, gy) = l.q.p(x, y + 6.0 * u);
                let w = s * 0.3 * kep(q / 0.4);
                t.net(
                    &But::moi().m(gx - w, gy).q(gx, gy + 5.0 * u, gx + w, gy - 2.0 * u).xong(),
                    Transform::identity(),
                    2.6 * u,
                    net.mo(0.55),
                );
            }
            ve_nguoi_ng(
                t,
                k,
                &ng,
                &Nv {
                    vai: &vai,
                    x: px,
                    y: py,
                    s: s * l.q.z,
                    t: l.tt,
                    lech: j as f32 * 0.9,
                    dang: dg,
                    mat: &mat,
                    noi: if noi { l.m.mo(l.t) } else { 0.0 },
                    lat,
                    a,
                    nghieng: 0.0,
                    ep,
                    nhin: None,
                    cam: cam.as_deref(),
                    khong_bong: dy < -20.0 * u,
                    hat: 1 + (l.tt * 5.0) as u32 % so,
                },
            );
        });
    }
    /// Đặt một khối chữ đã dựng, tâm tại (x, y)
    pub fn khoi(&mut self, b: Rc<KhoiChu>, x: f32, y: f32, luc: f32, v: Vao, theo_may: bool) {
        let u = self.kh.u;
        let j = self.ds.len();
        self.them(move |t, l| {
            let q = l.t - luc;
            let Some(d) = hien(v, q, u, j) else { return };
            let (px, py) = if theo_may { l.q.p(x + d.dx, y + d.dy) } else { (x + d.dx, y + d.dy) };
            let s = if v == Vao::Bat { 0.7 + 0.3 * d.s } else { d.s };
            let dy = if v == Vao::Roi { d.dy * 0.6 } else { d.dy };
            let m = dat_tr(&b.t, px, py - d.dy + dy, s, d.g * 0.4);
            if v == Vao::Ve {
                t.dat_quet(&b.t, m, 1.0, em(kep(q / 0.6)))
            } else {
                t.dat_nhanh(&b.t, m, d.a)
            }
        });
    }
    pub fn vao_chu(&self) -> Vao {
        match (self.k.chu.k, self.k.vao) {
            (KC::Giay, _) => Vao::Roi,
            (_, v) => v,
        }
    }
    /// Tiêu đề phía trên; trả về vùng còn lại cho nội dung
    pub fn tieu_de(&mut self) -> V {
        let (kh, u, k) = (self.kh, self.kh.u, self.k);
        let q = &k.chu;
        let (tren, w, hm) = if kh.doc {
            (if matches!(k.nen, Nen::Rieng(_)) { 168.0 } else { 150.0 } * u, 0.86 * kh.w, 2.25 * q.co * q.gian * u)
        } else if kh.ngang {
            (if matches!(k.nen, Nen::Rieng(_)) { 104.0 } else { 54.0 } * u, 0.8 * kh.w, 1.15 * q.co * q.gian * u)
        } else {
            (if matches!(k.nen, Nen::Rieng(_)) { 104.0 } else { 58.0 } * u, 0.86 * kh.w, 1.9 * q.co * q.gian * u * 0.8)
        };
        let day = if self.canh_nen() || !self.c.nguoi.is_empty() || k.ba.is_some() {
            kh.g
        } else {
            kh.phu - if kh.doc { 120.0 } else { 96.0 } * u
        };
        let le = if kh.ngang { 0.09 } else { 0.06 } * kh.w;
        let s = self.c.chu.trim();
        if s.is_empty() {
            return V { x0: le, x1: kh.w - le, y0: tren + 70.0 * u, y1: day };
        }
        let co = q.co
            * u
            * if kh.doc {
                1.0
            } else if kh.ngang {
                0.9
            } else {
                0.76
            };
        let b = Rc::new(dung(
            k,
            q.p,
            q.k,
            self.chu,
            self.nhan,
            &doi_hoa(s, q.hoa),
            &self.c.nhan,
            w,
            hm,
            co,
            q.gian,
            q.trai,
            u,
        ));
        let (h2, r) = (b.cao, b.rong);
        let x = if q.trai { 0.07 * kh.w + r / 2.0 } else { kh.w / 2.0 };
        let v = self.vao_chu();
        self.khoi(b, x, tren + h2 / 2.0, 0.08, v, false);
        V { x0: le, x1: kh.w - le, y0: tren + h2 + 34.0 * u, y1: day }
    }
    /// Nhãn dưới hình; (x, y) là giữa mép trên. Trả về chiều cao
    pub fn nhan(&mut self, s: &str, x: f32, y: f32, w: f32, co: f32, luc: f32, i: usize) -> f32 {
        self.nhan_mau(s, x, y, w, co, luc, i, None)
    }
    /// Như `nhan`, tự chọn màu chữ (dùng khi nhãn nằm trên một mảng màu)
    #[allow(clippy::too_many_arguments)]
    pub fn nhan_mau(&mut self, s: &str, x: f32, y: f32, w: f32, co: f32, luc: f32, i: usize, mau: Option<Mau>) -> f32 {
        if s.trim().is_empty() {
            return 0.0;
        }
        let mau = mau.or(if matches!(self.k.nen, Nen::Rieng(R::ChuDong)) { Some(self.chu) } else { None });
        let b = Rc::new(nhan_chu(self.k, s.trim(), co * self.kh.u, w, i, mau, self.kh.u));
        let c = b.cao;
        let v = if self.k.vao == Vao::Roi { Vao::Bat } else { self.k.vao };
        self.khoi(b, x, y + c / 2.0, luc + 0.14, v, true);
        c
    }
    /// Màu nét phụ (mũi tên, trục, đường) và màu viền ngoài nếu cần nổi trên cảnh
    pub fn net_mau(&self) -> (Mau, Option<Mau>) {
        if self.canh_nen() {
            // nền trơn màu vàng: nét gần màu nền thì chìm mất, đổi sang trắng
            let nen = (self.k.troi)(h(0xf7cf57), h(0xf2b632), false)[1];
            let chim = self.c.boi_canh == "tron" && self.k.nhan.cach(nen) < 0.3;
            (if self.k.nhan.sang() > 0.45 && !chim { self.k.nhan } else { TRANG }, Some(self.k.muc))
        } else if matches!(self.k.nen, Nen::Rieng(R::ChuDong)) {
            (self.nhan, None)
        } else if self.k.chat == Chat::Vox {
            (self.k.nhan2, None)
        } else {
            (self.chu, None)
        }
    }
    pub fn mui(&mut self, a: (f32, f32), b: (f32, f32), cong: f32, luc: f32) {
        let (k, u) = (self.k, self.kh.u);
        let (m, v) = self.net_mau();
        let m = if self.canh_nen() { m } else { k.nhan2.tron(m, if k.nhan2.sang() > 0.85 { 1.0 } else { 0.0 }) };
        let w = if k.chat == Chat::Net { 2.6 } else { 11.0 } * u;
        self.them(move |t, l| {
            let p = em(kep((l.t - luc) / 0.45));
            if p <= 0.0 {
                return;
            }
            let (a, b) = (l.q.p(a.0, a.1), l.q.p(b.0, b.1));
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let c = ((a.0 + b.0) / 2.0 - dy * cong, (a.1 + b.1) / 2.0 + dx * cong);
            let f = |t: f32| {
                let s = 1.0 - t;
                (s * s * a.0 + 2.0 * s * t * c.0 + t * t * b.0, s * s * a.1 + 2.0 * s * t * c.1 + t * t * b.1)
            };
            let n = (18.0 * p).ceil() as i32;
            let q: Vec<_> = (0..=n).map(|i| f(p * i as f32 / n as f32)).collect();
            let e = q[q.len() - 1];
            let g = f((p - 0.06).max(0.0));
            let r = (e.1 - g.1).atan2(e.0 - g.0);
            let z = (w * 2.3).max(13.0 * u);
            let dau = pdg(&[
                (e.0 + r.cos() * z, e.1 + r.sin() * z),
                (e.0 + (r + 2.45).cos() * z, e.1 + (r + 2.45).sin() * z),
                (e.0 + (r - 2.45).cos() * z, e.1 + (r - 2.45).sin() * z),
            ]);
            let d = pgap(&q);
            let id = Transform::identity();
            let d = if k.run > 0.0 { d.as_ref().and_then(|p| run(p, k.run * u, 26.0 * u, 7)) } else { d };
            if let Some(v) = v {
                t.net(&d, id, w + 9.0 * u, v);
                t.net(&dau, id, 9.0 * u, v);
            }
            t.net(&d, id, w, m);
            t.to(&dau, id, m);
        });
    }
    /// Thẻ nền cho một nhóm chữ, hình; (x, y) là góc trên trái
    pub fn the(&mut self, x: f32, y: f32, w: f32, h2: f32, luc: f32, dam: bool) {
        let (k, u) = (self.k, self.kh.u);
        let mut q = co::the(k);
        if dam {
            q.vien = q.nhan;
            q.lw = q.lw.max(5.0);
        }
        let le = 44.0 * u;
        let mut a = Tam::moi((w + 2.0 * le) as i32, (h2 + 2.0 * le) as i32);
        a.aa = k.hau.diem == 0;
        if let Some(b3) = &mut self.ba {
            b3.che.push((x, y, x + w, y + h2));
        }
        ve_the(&mut a, k, &q, le, le, w, h2, u, (x + y) as u32);
        let j = self.ds.len();
        let v = if k.vao == Vao::Ve { Vao::Mo } else { k.vao };
        self.them(move |t, l| {
            let Some(d) = hien(v, l.t - luc, u, j) else { return };
            let (px, py) = l.q.p(x + w / 2.0 + d.dx, y + h2 / 2.0 + d.dy);
            t.dat_nhanh(&a, dat_tr(&a, px, py, d.s * l.q.z, d.g * 0.25), d.a);
        });
    }
    /// Con số chạy từ 0 lên, tâm tại (x, y)
    #[allow(clippy::too_many_arguments)]
    pub fn so(&mut self, gt: &str, x: f32, y: f32, w: f32, co: f32, luc: f32, lau: f32, mau: Option<Mau>) {
        let (k, u) = (self.k, self.kh.u);
        let q = &k.chu;
        let kc = if self.canh_nen() || k.ba.is_some() {
            match q.k {
                KC::Hop(..) if !matches!(k.ba, Some(Ba::Khoi)) => q.k,
                KC::Hop(..) => KC::Vien(0.12, k.muc),
                KC::Gach | KC::Tran | KC::To => KC::Vien(0.12, k.giay),
                v => v,
            }
        } else {
            match q.k {
                KC::Giay => KC::Giay,
                KC::Phat(m) => KC::Phat(m),
                _ => KC::Tran,
            }
        };
        let m = mau.unwrap_or(if matches!(kc, KC::Giay | KC::Hop(..)) { self.chu } else { self.nhan });
        let m = match kc {
            KC::Giay => ro(m, h(0xfbf6e8), h(0x241f1c)),
            KC::Hop(n, _) if n.a > 0.5 && !matches!(k.ba, Some(Ba::Khoi)) => ro(m, n, self.chu),
            KC::Vien(_, v) => ro(m, v, self.chu),
            _ => m,
        };
        let p = match q.p {
            P2::Patrick | P2::Pangolin | P2::Itim | P2::Mali => q.p,
            P2::Bvp4 | P2::Bvp6 => P2::Bvp8,
            p => p,
        };
        let gt = gt.trim().to_string();
        let co = {
            let v = crate::chu::vua(p, &gt, w, co * 1.4, co, 1.12, 40.0 * u);
            v.co
        };
        let nho: RefCell<Option<Rc<KhoiChu>>> = RefCell::new(None);
        self.them(move |t, l| {
            let q = l.t - luc;
            if q < 0.0 {
                return;
            }
            let pr = ra(kep(q / lau));
            let ve = |s: &str| dung(k, p, kc, m, m, s, "", w * 1.3, co * 2.0, co, 1.12, false, u);
            let b = if pr >= 1.0 {
                nho.borrow_mut().get_or_insert_with(|| Rc::new(ve(&gt))).clone()
            } else {
                Rc::new(ve(&dem(&gt, pr)))
            };
            let s =
                if pr >= 1.0 { 1.0 + 0.07 * (1.0 - kep((q - lau) / 0.25)) } else { bat(kep(q / 0.3)).clamp(0.3, 1.08) };
            let (px, py) = l.q.p(x, y);
            t.dat_nhanh(&b.t, dat_tr(&b.t, px, py, s * l.q.z, 0.0), kep(q / 0.08));
        });
    }
    /// Vầng trang trí phía sau vật chính
    pub fn vang(&mut self, x: f32, y: f32, r: f32, luc: f32) {
        if let Some(b3) = &mut self.ba {
            b3.vang.push((x, y, r, luc));
            return;
        }
        let (k, u) = (self.k, self.kh.u);
        let id = Transform::identity();
        let nhan = if matches!(k.nen, Nen::Rieng(R::ChuDong)) { self.nhan } else { k.nhan };
        let tinh: Option<Tam> = {
            let n = (r * 2.5) as i32;
            let c = n as f32 / 2.0;
            let mut a = Tam::moi(n, n);
            a.aa = k.hau.diem == 0;
            let v = pvong(c, c, r);
            match k.chat {
                Chat::Giay | Chat::Vox => {
                    do_bong(&mut a, &v, id, 0.0, 8.0 * u, 14.0 * u, ha(0x28190f, 0.4));
                    a.to(&v, id, nhan);
                    Some(a)
                }
                Chat::But | Chat::Chi | Chat::Gach => {
                    let d = v.as_ref().and_then(|p| run(p, 7.0 * u, 70.0 * u, 3));
                    a.to(&d, id, nhan.mo(0.45));
                    Some(a)
                }
                Chat::Nuoc | Chat::Mem => {
                    let d = v.as_ref().and_then(|p| run(p, 12.0 * u, 90.0 * u, 5));
                    co::chat(&mut a, k, &d, id, nhan.nhat(0.3).mo(0.6), false, u);
                    Some(a)
                }
                Chat::Bong => {
                    a.to_toa(
                        &a.kin(),
                        id,
                        (c, c),
                        r * 1.2,
                        &[(0.0, nhan.mo(0.5)), (0.5, nhan.mo(0.16)), (1.0, nhan.mo(0.0))],
                        tiny_skia::BlendMode::SourceOver,
                    );
                    Some(a)
                }
                Chat::Phang if !matches!(k.nen, Nen::Canh) => {
                    a.to_toa(
                        &v,
                        id,
                        (c, c),
                        r,
                        &[(0.0, k.nhan.mo(0.16)), (1.0, k.nhan.mo(0.07))],
                        tiny_skia::BlendMode::SourceOver,
                    );
                    a.net(&v, id, 2.0 * u, k.nhan.mo(0.3));
                    Some(a)
                }
                _ => None,
            }
        };
        if let Some(a) = tinh {
            self.them(move |t, l| {
                let q = kep((l.t - luc) / 0.4);
                if q <= 0.0 {
                    return;
                }
                let (px, py) = l.q.p(x, y);
                t.dat_nhanh(&a, dat_tr(&a, px, py, bat(q).max(0.05) * l.q.z, 0.0), kep(q * 4.0));
            });
            return;
        }
        if k.chat == Chat::Net {
            let m = k.muc.mo(0.5);
            self.them(move |t, l| {
                let q = em(kep((l.t - luc) / 0.7));
                if q <= 0.0 {
                    return;
                }
                let (px, py) = l.q.p(x, y);
                t.net_dut(
                    &But::moi().cung(px, py, r, r, -PI / 2.0, -PI / 2.0 + TAU * q, 0.0).xong(),
                    id,
                    1.6 * u,
                    m,
                    &[2.0 * u, 12.0 * u],
                    l.t * 14.0 * u,
                );
            });
            return;
        }
        let (m1, m2) = if k.nhan.sang() > 0.6 { (TRANG, k.nhan) } else { (k.nhan, TRANG) };
        self.them(move |t, l| {
            let q = bat(kep((l.t - luc) / 0.45));
            if q <= 0.02 {
                return;
            }
            let (px, py) = l.q.p(x, y);
            let r = r * q * l.q.z;
            let g0 = l.t * 0.16;
            let mut b = vec![];
            for i in 0..12 {
                let a = g0 + i as f32 * TAU / 12.0;
                let d = TAU / 48.0;
                b.push(pdg(&[
                    (px, py),
                    (px + (a - d).cos() * r * 1.32, py + (a - d).sin() * r * 1.32),
                    (px + (a + d).cos() * r * 1.32, py + (a + d).sin() * r * 1.32),
                ]));
            }
            let tia = gop(&b);
            t.to_toa(
                &tia,
                id,
                (px, py),
                r * 1.34,
                &[(0.0, m2.mo(0.75)), (0.6, m2.mo(0.5)), (1.0, m2.mo(0.0))],
                tiny_skia::BlendMode::SourceOver,
            );
            t.to(&pvong(px, py, r * 0.82), id, m1.mo(0.5));
        });
    }
}
use crate::chu::P as P2;
pub fn co_noi(s: &str) -> bool {
    !matches!(s.trim().to_lowercase().as_str(), "" | "0" | "false" | "khong" | "không")
}
/// Nhân vật mặc định của dạng, dựng từ bộ đồ có sẵn
pub fn do_san(k: &Kieu, i: usize) -> NhanVat {
    let m = k.mac[i % k.mac.len()];
    NhanVat {
        ao: h(m.ao).hex(),
        kieu_ao: m.kieu_ao.into(),
        toc: m.toc.into(),
        mau_toc: h(m.mau_toc).hex(),
        mu: m.mu.into(),
        mau_mu: if m.mau_mu == 0 { String::new() } else { h(m.mau_mu).hex() },
        kinh: m.kinh.into(),
        ..Default::default()
    }
}
/// Chia vùng thành các ô cho `n` hình: (tâm x, tâm y, rộng, cao)
pub fn o_luoi(v: &V, n: usize, doc: bool) -> Vec<(f32, f32, f32, f32)> {
    let hang: &[usize] = if doc {
        match n {
            1 => &[1],
            2 => &[2],
            3 => &[1, 2],
            4 => &[2, 2],
            5 => &[2, 1, 2],
            _ => &[2, 2, 2],
        }
    } else {
        match n {
            1 => &[1],
            2 => &[2],
            3 => &[3],
            4 => &[4],
            5 => &[3, 2],
            _ => &[3, 3],
        }
    };
    let ch = v.h() / hang.len() as f32;
    let mut o = vec![];
    for (j, c) in hang.iter().enumerate() {
        let cw = v.w() / (*c).max(if hang.len() > 1 { hang.iter().copied().max().unwrap() } else { 1 }) as f32;
        let x0 = v.cx() - cw * *c as f32 / 2.0;
        for i in 0..*c {
            o.push((x0 + cw * (i as f32 + 0.5), v.y0 + ch * (j as f32 + 0.5), cw, ch));
        }
    }
    o
}
