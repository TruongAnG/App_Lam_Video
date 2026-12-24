//! Dựng phim: từ dự án và mốc thời gian, vẽ ra khung hình tại một giây bất kỳ.
use crate::{
    ba_d::{Ba3, Canh3, Kho3},
    bo_cuc,
    boi_canh::Hu,
    canh::*,
    chu_ve::{self, KhoiChu},
    co::*,
    duong::*,
    kieu::*,
    mau::*,
    nen_rieng,
    nhip::*,
    san::*,
    tam::*,
};
use std::{cell::RefCell, collections::HashMap, rc::Rc};
const ID: Transform = Transform { sx: 1.0, kx: 0.0, ky: 0.0, sy: 1.0, tx: 0.0, ty: 0.0 };
/// Nền đã vẽ của một nơi
pub struct NenVe {
    lop: Vec<Lop>,
    hu: Vec<Hu>,
    sang: Vec<(f32, f32, f32, Mau)>,
    toi: bool,
}
/// Một cảnh đã dựng xong, chỉ còn việc vẽ theo giờ
pub struct CanhVe {
    ba: Option<Canh3>,
    nen: Option<Rc<NenVe>>,
    phan: Vec<Phan>,
    cum: Vec<(usize, usize)>,
    tu: RefCell<HashMap<(usize, bool), Rc<KhoiChu>>>,
    co_hinh: bool,
    phu: bool,
}
pub struct May {
    pub da: DuAn,
    pub moc: Vec<Moc>,
    pub k: &'static Kieu,
    pub w: i32,
    pub h: i32,
    pub kh: Khung,
    kho: Kho,
    kho3: Kho3,
    nen: Vec<(String, Rc<NenVe>)>,
    canh: Vec<(usize, Rc<CanhVe>)>,
    khung: Tam,
    truoc: Option<(usize, Tam)>,
    phu_len: Option<Tam>,
    to: Option<Tam>,
    ra: Option<Tam>,
    cuoi: i64,
}
/// Kiểu chuyển sang cảnh `i`
pub fn chuyen(k: &Kieu, da: &DuAn, i: usize) -> Ch {
    if i == 0 {
        return Ch::Cat;
    }
    let c = k.chuyen;
    let (a, b) = (&da.canh[i - 1], &da.canh[i]);
    if k.nen == Nen::Canh && a.boi_canh == b.boi_canh && c.contains(&Ch::Cat) && i % 3 != 0 {
        return Ch::Cat;
    }
    c[(i - 1) % c.len()]
}
pub fn dai_chuyen(c: Ch) -> f32 {
    match c {
        Ch::Cat => 0.0,
        Ch::Trang => 0.28,
        Ch::Nhieu => 0.3,
        Ch::Phong | Ch::Sap | Ch::Diem => 0.42,
        Ch::Den | Ch::Mo => 0.5,
        _ => 0.45,
    }
}
impl May {
    /// `w`, `h` là cỡ khung xuất ra
    pub fn moi(da: DuAn, moc: Vec<Moc>, w: i32, h2: i32) -> May {
        let k = lay(&da.kieu);
        let d = if k.hau.diem > 0 { 2 } else { 1 };
        let kh = Khung::moi(w / d, h2 / d);
        let mut khung = Tam::moi(w / d, h2 / d);
        khung.aa = k.hau.diem == 0;
        let mut m = May {
            da,
            moc,
            k,
            w,
            h: h2,
            kh,
            kho: Kho::default(),
            kho3: Kho3::default(),
            nen: vec![],
            canh: vec![],
            khung,
            truoc: None,
            phu_len: None,
            to: None,
            ra: None,
            cuoi: -1,
        };
        m.phu_len = m.lop_phu();
        m
    }
    pub fn dai(&self) -> f32 {
        self.moc.last().map(|m| m.dau + m.dai).unwrap_or(0.0)
    }
    pub fn so_canh(&self, t: f32) -> usize {
        self.moc.iter().rposition(|m| t >= m.dau - 1e-4).unwrap_or(0)
    }
    /// Số khung thật sự khác nhau trong một giây của dạng này
    pub fn nhip(&self) -> f32 {
        self.k.fps.min(30.0)
    }
    /// Vẽ khung tại giây `t` của phim
    pub fn ve(&mut self, t: f32) -> &Tam {
        crate::loi_van::dat_ngu(&self.da.ngu);
        let f = self.nhip();
        let khoa = (t.max(0.0) * f + 1e-3).floor() as i64;
        if khoa == self.cuoi {
            if let Some(r) = &self.ra {
                return r;
            }
            return self.to.as_ref().unwrap_or(&self.khung);
        }
        let tt = (khoa as f32 / f).min((self.dai() - 0.001).max(0.0));
        if self.moc.is_empty() {
            self.khung.do_kin(self.k.giay);
            return &self.khung;
        }
        let i = self.so_canh(tt);
        let lt = tt - self.moc[i].dau;
        let c = self.dung(i);
        let mut g = std::mem::replace(&mut self.khung, Tam::moi(1, 1));
        self.ve_canh(&mut g, i, &c, lt, tt);
        let ch = chuyen(self.k, &self.da, i);
        let dc = dai_chuyen(ch).min(self.moc[i].dai * 0.4);
        if dc > 0.0 && lt < dc {
            if self.truoc.as_ref().map(|t| t.0) != Some(i) {
                let mut a = Tam::moi(g.w, g.h);
                a.aa = g.aa;
                let j = i - 1;
                let p = self.dung(j);
                let l = self.moc[j].dai;
                self.ve_canh(&mut a, j, &p, l - 1e-3, self.moc[j].dau + l);
                self.truoc = Some((i, a));
            }
            let a = &self.truoc.as_ref().unwrap().1;
            chuyen_canh(&mut g, a, ch, lt / dc, self.k, self.kh, i);
        } else if self.truoc.is_some() && self.truoc.as_ref().map(|t| t.0) != Some(i + 1) {
            self.truoc = None;
        }
        if self.da.phu_de && c.phu {
            self.phu_de(&mut g, &c, i, lt);
        }
        self.hau_ky(&mut g, khoa, tt);
        self.cuoi = khoa;
        self.khung = g;
        if self.k.hau.diem > 0 {
            let a = self.khung.doi2();
            self.to = Some(a);
            return self.to.as_ref().unwrap();
        }
        &self.khung
    }
    /// Bỏ các cảnh đã dựng để dựng lại (sau khi sửa dự án)
    pub fn dung_lai(&mut self) {
        self.canh.clear();
        self.truoc = None;
        self.cuoi = -1;
    }
    fn nen(&mut self, ma: &str, i: usize) -> Option<Rc<NenVe>> {
        let (k, kh) = (self.k, self.kh);
        if k.ba.is_some() {
            return None;
        }
        let khoa = match k.nen {
            Nen::Canh => ma.to_string(),
            Nen::Rieng(R::ChuDong | R::ChanTroi) => format!("@{}{}", i % 20, if ma.ends_with('^') { "^" } else { "" }),
            _ => "@".into(),
        };
        if let Some(j) = self.nen.iter().position(|n| n.0 == khoa) {
            let n = self.nen.remove(j);
            let r = n.1.clone();
            self.nen.push(n);
            return Some(r);
        }
        let n = match k.nen {
            Nen::Canh => {
                let d = k.hau.diem >= 2;
                let k2 = if d { Khung::moi(kh.w as i32 / 2, kh.h as i32 / 2) } else { kh };
                let ten = ma.trim_end_matches('^');
                let mut v = VeNen::moi(k, k2);
                v.tieu = ma.ends_with('^');
                let v = v.canh(if ten.is_empty() { "troi" } else { ten }, bam_chu(ten) % 97 + 3);
                let z = if d { 2.0 } else { 1.0 };
                NenVe {
                    hu: v.hu,
                    sang: v.sang.into_iter().map(|(x, y, r, m)| (x * z, y * z, r * z, m)).collect(),
                    toi: v.toi,
                    lop: v.lop.into_iter().map(|l| Lop::moi(if d { l.doi2() } else { l })).collect(),
                }
            }
            n => {
                let (mx, my) = ((kh.w * 0.08).ceil(), (kh.h * 0.06).ceil());
                let mut t = Tam::moi((kh.w + 2.0 * mx) as i32, (kh.h + 2.0 * my) as i32);
                t.aa = k.hau.diem == 0;
                match n {
                    Nen::Rieng(r) => nen_rieng::tinh(&mut t, k, r, kh, i, ma.ends_with('^')),
                    Nen::Toi => {
                        t.do_kin(k.giay);
                        let kin = t.kin();
                        t.to_toa(
                            &kin,
                            ID,
                            (t.w as f32 / 2.0, t.h as f32 * 0.45),
                            t.h as f32 * 0.6,
                            &[(0.0, k.giay.tron(TRANG, 0.09)), (1.0, k.giay)],
                            tiny_skia::BlendMode::SourceOver,
                        );
                    }
                    _ => t.do_kin(k.giay),
                }
                NenVe { lop: vec![Lop::moi(t)], hu: vec![], sang: vec![], toi: k.giay.sang() < 0.4 }
            }
        };
        let n = Rc::new(n);
        if self.nen.len() > 1 {
            self.nen.remove(0);
        }
        self.nen.push((khoa, n.clone()));
        Some(n)
    }
    fn dung(&mut self, i: usize) -> Rc<CanhVe> {
        if let Some(c) = self.canh.iter().find(|c| c.0 == i) {
            return c.1.clone();
        }
        let c = self.da.canh[i].clone();
        let ma = if c.boi_canh.is_empty() {
            self.da.canh[..i].iter().rev().map(|c| c.boi_canh.clone()).find(|b| !b.is_empty()).unwrap_or_default()
        } else {
            c.boi_canh.clone()
        };
        let nen = self.nen(
            &if self.kh.doc && !c.chu.trim().is_empty() && c.bo_cuc != "so_lon" {
                format!("{ma}^")
            } else {
                ma.clone()
            },
            i,
        );
        let k = self.k;
        let (chu, nhan) = if k.nen == Nen::Rieng(R::ChuDong) {
            let m = nen_rieng::mau_nhip(i);
            (m.1, m.2)
        } else {
            (k.chu.mau, k.chu.nhan)
        };
        let mut s = San {
            k,
            kh: self.kh,
            da: &self.da,
            c: &c,
            m: &self.moc[i],
            i,
            n: self.moc.len(),
            kho: &self.kho,
            kho3: &self.kho3,
            ba: k.ba.map(|_| Ba3::default()),
            ds: vec![],
            nen: k.giay,
            chu,
            nhan,
        };
        bo_cuc::dung_canh(&mut s);
        let ba = s.ba.take();
        let phan = s.ds;
        let ba = ba.map(|b| self.kho3.dung(k, self.kh, b, &ma, &c.may_quay, i, self.moc[i].dai));
        let q = &k.phu;
        let dai = (0.86 * self.kh.w / (q.co * self.kh.u) / 0.54) as usize;
        let cum =
            chu_ve::cum(&self.moc[i].tu, q.tu as usize, if self.kh.ngang { (dai / 2).max(34) } else { dai * 3 / 2 });
        let g = |s: &str| crate::chu::bo_dau(s).chars().filter(|c| c.is_alphanumeric()).collect::<String>();
        let trung = matches!(c.bo_cuc.as_str(), "chu_lon" | "mo_man" | "ket")
            && (c.chu.trim().is_empty() || g(&c.chu).contains(&g(&c.loi)) || g(&c.loi) == g(&c.chu));
        let phu = !trung && c.bo_cuc != "doi_thoai";
        let r = Rc::new(CanhVe {
            ba,
            nen,
            phan,
            cum,
            tu: Default::default(),
            co_hinh: !c.hinh.is_empty() || !c.nguoi.is_empty(),
            phu,
        });
        if self.canh.len() > 2 {
            self.canh.remove(0);
        }
        self.canh.push((i, r.clone()));
        r
    }
    fn quay(&self, i: usize, t: f32) -> Quay {
        let (k, kh, m) = (self.k, self.kh, &self.moc[i]);
        let u = kh.u;
        let p = kep(t / m.dai.max(0.5));
        let p = lerp(p, p * p * (3.0 - 2.0 * p), 0.5);
        let a = k.quay;
        let kieu = self.da.canh[i].may_quay.as_str();
        let kieu = if kieu.is_empty() || kieu == "tu" { ["vao", "phai", "ra", "trai"][i % 4] } else { kieu };
        let (cx, cy) = (kh.w / 2.0, if kh.doc { kh.h * 0.44 } else { kh.h * 0.5 });
        let s = Quay { z: 1.0, cx, cy, dx: 0.0, dy: 0.0, ba: None };
        if k.hau.diem > 0 {
            let d = k.hau.diem as f32;
            let n = |v: f32| (v / d).round() * d;
            return match kieu {
                "trai" | "vao" => Quay { dx: n((0.5 - p) * 40.0 * u * a), ..s },
                "phai" | "ra" => Quay { dx: n((p - 0.5) * 40.0 * u * a), ..s },
                "rung" if t < 0.6 => {
                    Quay { dx: n((t * 70.0).sin() * 10.0 * u), dy: n((t * 53.0).cos() * 10.0 * u), ..s }
                }
                _ => s,
            };
        }
        match kieu {
            "ra" => Quay { z: 1.0 + 0.075 * a * (1.0 - p), ..s },
            "trai" => Quay { z: 1.0 + 0.035 * a, dx: (0.5 - p) * 46.0 * u * a, ..s },
            "phai" => Quay { z: 1.0 + 0.035 * a, dx: (p - 0.5) * 46.0 * u * a, ..s },
            "rung" => {
                let r = (1.0 - t / 0.7).max(0.0) * 26.0 * u;
                Quay { z: 1.03 + 0.04 * a * p, dx: (t * 71.0).sin() * r, dy: (t * 57.0 + 1.0).sin() * r, ..s }
            }
            "dung" => s,
            _ => Quay { z: 1.0 + 0.075 * a * p, ..s },
        }
    }
    fn ve_canh(&self, g: &mut Tam, i: usize, c: &CanhVe, t: f32, tt: f32) {
        let (k, kh, m) = (self.k, self.kh, &self.moc[i]);
        let q = match &c.ba {
            Some(b) => b.quay(t),
            _ => self.quay(i, t),
        };
        if let Some(n) = &c.nen {
            let a = k.quay;
            let giua = |z: f32| 1.0 + (q.z - 1.0) * z;
            let l: Vec<(&Lop, f32, f32, f32)> = n
                .lop
                .iter()
                .enumerate()
                .map(|(j, l)| {
                    let z = if n.lop.len() == 1 { 0.35 } else { [0.4, 0.7, 1.0][j.min(2)] };
                    let _ = a;
                    let d = if k.hau.diem > 0 {
                        let e = k.hau.diem as f32;
                        ((q.dx * z / e).round() * e, (q.dy * z / e).round() * e)
                    } else {
                        (q.dx * z, q.dy * z)
                    };
                    (l, giua(z), d.0, d.1)
                })
                .collect();
            ghep(g, &l, q.cx, q.cy);
            if k.nen == Nen::Canh {
                hat_bay(g, k, kh, &n.hu, &n.sang, tt, &q, n.toi, false);
            }
        } else if k.ba.is_none() {
            g.do_kin(k.giay);
        }
        if let Nen::Rieng(r) = k.nen {
            if k.ba.is_none() {
                nen_rieng::dong(
                    g,
                    k,
                    r,
                    kh,
                    tt,
                    t,
                    self.dai(),
                    i,
                    self.moc.len(),
                    c.co_hinh,
                    self.da.phu_de && c.phu,
                    &self.da.ten,
                );
            }
        }
        let l = Luc { t, tt, q, m };
        if let Some(b) = &c.ba {
            self.kho3.ve(b, g, &l);
        }
        for f in &c.phan {
            f(g, &l);
        }
        if let (Some(n), true) = (&c.nen, k.nen == Nen::Canh) {
            hat_bay(g, k, kh, &n.hu, &[], tt, &q, n.toi, true);
        }
    }
    fn phu_de(&self, g: &mut Tam, c: &CanhVe, i: usize, t: f32) {
        let (k, kh, m) = (self.k, self.kh, &self.moc[i]);
        let q = &k.phu;
        let u = kh.u;
        let Some(j) = c.cum.iter().rposition(|x| t >= m.tu[x.0].a - 0.06) else { return };
        let (a, b) = c.cum[j];
        if t > m.tu[b - 1].b + 0.45 {
            return;
        }
        let co = q.co
            * u
            * if kh.ngang {
                0.8
            } else if kh.doc {
                1.0
            } else {
                0.84
            };
        let mau = if k.nen == Nen::Rieng(R::ChuDong) { nen_rieng::mau_nhip(i).1 } else { q.mau };
        let nay = m.tu[a..b].iter().rposition(|w| t >= w.a - 0.03).unwrap_or(0) + a;
        let lay = |w: usize, s: bool| -> Rc<KhoiChu> {
            if let Some(x) = c.tu.borrow().get(&(w, s)) {
                return x.clone();
            }
            let x = chu_ve::tu(
                k,
                &chu_ve::doi_hoa(&m.tu[w].s, q.hoa),
                co,
                if s {
                    Some(if k.nen == Nen::Rieng(R::ChuDong) { nen_rieng::mau_nhip(i).2 } else { q.nhan.unwrap_or(mau) })
                } else {
                    None
                },
                mau,
                u,
            );
            c.tu.borrow_mut().insert((w, s), x.clone());
            x
        };
        let ds: Vec<Rc<KhoiChu>> = (a..b).map(|w| lay(w, w == nay && q.nhan.is_some())).collect();
        let sat = |s: &str| {
            s.chars().next_back().map(|c| c as u32 > 0x2e80 && !(0xac00..0xd7b0).contains(&(c as u32))).unwrap_or(false)
        };
        let kg = |w: usize| if sat(&m.tu[w].s) { 0.0 } else { chu_ve::rong_chu(q.p, co, " ").max(co * 0.2) };
        let w: Vec<f32> = ds.iter().map(|d| d.rong).collect();
        let tong: f32 = w.iter().sum::<f32>() + (a..b).map(kg).sum::<f32>();
        let max = if kh.ngang { 0.74 } else { 0.88 } * kh.w;
        let mut dong: Vec<(usize, usize)> = vec![];
        if tong <= max || ds.len() < 2 {
            dong.push((0, ds.len()));
        } else {
            let mut tot = (f32::MAX, 1);
            for c in 1..ds.len() {
                let x: f32 = (0..c).map(|z| w[z] + kg(a + z)).sum();
                let d = x.max(tong - x);
                if d < tot.0 {
                    tot = (d, c);
                }
            }
            dong.push((0, tot.1));
            dong.push((tot.1, ds.len()));
        }
        let ln = dong.iter().map(|(x, y)| (*x..*y).map(|z| w[z] + kg(a + z)).sum::<f32>()).fold(0.0, f32::max);
        let z = (max / ln).min(1.0);
        let dc = co * 1.22 * z;
        let y0 = kh.phu - dc * (dong.len() as f32 - 1.0) / 2.0;
        let q0 = kep((t - m.tu[a].a + 0.06) / 0.12);
        let ph = if matches!(q.k, KP::Vien(..)) { 0.86 + 0.14 * bat(q0) } else { 1.0 };
        for (n, (x, y)) in dong.iter().enumerate() {
            let r: f32 = (*x..*y).map(|e| w[e] * z + kg(a + e) * z).sum::<f32>() - kg(a + y - 1) * z;
            let cy = y0 + n as f32 * dc;
            let mut px = kh.w / 2.0 - r / 2.0;
            if let KP::Hop(nm) | KP::Giay(nm) = q.k {
                let (bx, by) = (24.0 * u, 7.0 * u);
                let d = pcn(
                    px - bx,
                    cy - dc / 2.0 - by,
                    r + 2.0 * bx,
                    dc + 2.0 * by,
                    if k.hau.diem > 0 || matches!(q.k, KP::Giay(_)) || k.chat == Chat::Vox { 0.0 } else { 16.0 * u },
                );
                let d = if matches!(q.k, KP::Giay(_)) || k.run > 0.0 {
                    d.as_ref().and_then(|p| run(p, 2.4 * u, 40.0 * u, 3))
                } else {
                    d
                };
                if k.hau.diem == 0 && nm.a > 0.9 && nm.sang() > 0.5 {
                    do_bong(g, &d, ID, 0.0, 4.0 * u, 9.0 * u, ha(0x140c06, 0.28));
                }
                g.to(&d, ID, nm.mo(kep(q0 * 2.0)));
            }
            for e in *x..*y {
                let b = &ds[e];
                let cx = px + w[e] * z / 2.0;
                let nh = if a + e == nay && q.nhan.is_some() && matches!(q.k, KP::Vien(..)) && k.hau.diem == 0 {
                    1.0 + 0.07 * bat(kep((t - m.tu[nay].a + 0.03) / 0.14))
                } else {
                    1.0
                };
                g.dat_nhanh(
                    &b.t,
                    dat_tr(&b.t, kh.w / 2.0 + (cx - kh.w / 2.0) * ph, cy, z * nh * ph, 0.0),
                    kep(q0 * 3.0),
                );
                px += (w[e] + kg(a + e)) * z;
            }
        }
    }
    /// Lớp phủ đứng yên: mép tối, viền, vạch quét
    fn lop_phu(&self) -> Option<Tam> {
        let (k, kh) = (self.k, self.kh);
        let q = &k.hau;
        let u = kh.u;
        if q.mep.1 <= 0.0 && q.vien == Vien::Khong && q.quet <= 0.0 && q.am.is_none() {
            return None;
        }
        let (w, hh) = (kh.w, kh.h);
        let mut t = Tam::moi(w as i32, hh as i32);
        if let Some((m, a)) = q.am {
            t.do_kin(m.mo(a));
        }
        if q.mep.1 > 0.0 {
            t.mep_toi(q.mep.0, 0.42, q.mep.1);
        }
        if q.quet > 0.0 {
            let b = (4.0 * u).max(2.0);
            let mut y = 0.0;
            while y < hh {
                t.to(&pcn(0.0, y, w, b * 0.5, 0.0), ID, DEN.mo(q.quet));
                y += b;
            }
        }
        let vong = |d: &D| But::moi().them(&pcn(-20.0, -20.0, w + 40.0, hh + 40.0, 0.0)).them(d).xong();
        match q.vien {
            Vien::Giay => {
                let m = 26.0 * u;
                let trong = xe(m, m, w - 2.0 * m, hh - 2.0 * m, 7.0 * u, 11);
                let mut b = Tam::moi(t.w, t.h);
                b.to_l(&vong(&trong), ID, k.giay, true);
                t.bong(&b, 0.0, 5.0 * u, 12.0 * u, ha(0x140a04, 0.5));
                b.van_nhan(van(TenVan::Loang), 2.0 * u, 0.16, 0, 0);
                t.dan(&b, 0, 0, 1.0);
            }
            Vien::Phim => {
                let m = 22.0 * u;
                let d = pcn(m, m, w - 2.0 * m, hh - 2.0 * m, 70.0 * u);
                let mut b = Tam::moi(t.w, t.h);
                b.to_l(&vong(&d), ID, h(0x0a0b09), true);
                t.bong(&b, 0.0, 0.0, 26.0 * u, ha(0x050604, 0.9));
                t.dan(&b, 0, 0, 1.0);
            }
            Vien::Muc => {
                let m = 24.0 * u;
                let d = pcn(m, m, w - 2.0 * m, hh - 2.0 * m, 0.0);
                let d = d.as_ref().and_then(|p| run(p, 2.0 * u, 60.0 * u, 3));
                t.net(&d, ID, 5.0 * u, k.muc);
            }
            Vien::Goc => {
                let (m, l) = (44.0 * u, 58.0 * u);
                if k.nen != Nen::Rieng(R::ChuDong) {
                    for (sx, sy) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0f32)] {
                        let (x, y) = (lerp(m, w - m, sx), lerp(m, hh - m, sy));
                        let (a, b) = (if sx > 0.5 { -l } else { l }, if sy > 0.5 { -l } else { l });
                        t.net_k(&pgap(&[(x + a, y), (x, y), (x, y + b)]), ID, 3.0 * u, k.chu.mau.mo(0.55), false);
                    }
                }
            }
            _ => {}
        }
        Some(t)
    }
    fn hau_ky(&self, g: &mut Tam, khoa: i64, tt: f32) {
        let k = self.k;
        let q = &k.hau;
        let u = self.kh.u;
        if q.riso {
            riso(g, u, self.kh);
        }
        if q.giay > 0.0 {
            let v = van(TenVan::Giay);
            let d = if k.run > 0.0 || k.fps < 20.0 { (khoa / 3) as i32 } else { 0 };
            g.van_nhan(v, u * 1.5, q.giay, d * 173 & 511, d * 91 & 511);
        }
        if q.phim {
            let mut r = Hat::moi(khoa as u32 + 5);
            let s = r.khoang(-0.05, 0.05);
            let kin = g.kin();
            g.to(&kin, ID, if s < 0.0 { DEN.mo(-s) } else { TRANG.mo(s) });
            for _ in 0..3 {
                if r.so() < 0.45 {
                    let x = r.so() * self.kh.w;
                    g.net(
                        &pgap(&[(x, 0.0), (x + r.khoang(-8.0, 8.0) * u, self.kh.h)]),
                        ID,
                        r.khoang(1.0, 2.6) * u,
                        TRANG.mo(0.2),
                    );
                }
            }
            for _ in 0..5 {
                let (x, y) = (r.so() * self.kh.w, r.so() * self.kh.h);
                g.to(
                    &pbauq(x, y, r.khoang(2.0, 7.0) * u, r.khoang(1.0, 4.0) * u, r.so() * 3.0),
                    ID,
                    if r.so() < 0.5 { DEN.mo(0.5) } else { TRANG.mo(0.4) },
                );
            }
            let _ = tt;
        }
        if let Some(p) = &self.phu_len {
            g.dan(p, 0, 0, 1.0);
        }
        if q.hat > 0.0 {
            g.hat(q.hat, khoa as u32);
        }
    }
}
/// In ba mực: hồng, xanh, vàng, chấm tròn ở chỗ nhạt và lệch bản nhẹ
fn riso(g: &mut Tam, u: f32, _kh: Khung) {
    let (w, h2) = (g.w as usize, g.h as usize);
    let s = g.pxr().to_vec();
    let o = (3.4 * u).round() as i32;
    let lech = [(o, 0i32), (-o / 2, o), (0, 0)];
    let muc = [[255u32, 76, 120], [0, 108, 190], [255, 226, 30]];
    let c = 9.0 * u.max(0.45);
    let n = 64usize;
    let luoi: Vec<Vec<u8>> = [0.26f32, 1.31, 0.785]
        .iter()
        .map(|g| {
            let (sn, cs) = g.sin_cos();
            let b = TAU / c;
            (0..n * n)
                .map(|i| {
                    let (x, y) = ((i % n) as f32, (i / n) as f32);
                    let v = ((x * cs - y * sn) * b).cos() * 0.25 + ((x * sn + y * cs) * b).cos() * 0.25 + 0.5;
                    (v * 235.0 + 10.0) as u8
                })
                .collect()
        })
        .collect();
    let giay = [250u32, 246, 236];
    let bang = |v: i32| -> u32 { ((v * 5 + 128).clamp(0, 255)) as u32 };
    let dst = g.px();
    for y in 0..h2 {
        for x in 0..w {
            let mut r = giay;
            for i in 0..3 {
                let sx = (x as i32 - lech[i].0).clamp(0, w as i32 - 1) as usize;
                let sy = (y as i32 - lech[i].1).clamp(0, h2 as i32 - 1) as usize;
                let p = s[sy * w + sx].to_le_bytes();
                let v = match i {
                    0 => 255 - p[1] as i32 - (255 - p[0].max(p[1]) as i32) / 3,
                    1 => 255 - p[0] as i32,
                    _ => (255 - p[2] as i32) - (255 - p[0].max(p[1]) as i32) / 2,
                };
                if v < 12 {
                    continue;
                }
                let a = if v > 236 { 255 } else { bang(v - luoi[i][(y & 63) * n + (x & 63)] as i32) };
                if a == 0 {
                    continue;
                }
                for q in 0..3 {
                    r[q] = r[q] * (255 * 255 - a * (255 - muc[i][q])) / (255 * 255);
                }
            }
            dst[y * w + x] = u32::from_le_bytes([r[0] as u8, r[1] as u8, r[2] as u8, 255]);
        }
    }
}
/// Mây, sao, lá, tuyết, mưa, tàn lửa… bay trong cảnh. `truoc` = phần nằm trước nhân vật
#[allow(clippy::too_many_arguments)]
fn hat_bay(
    t: &mut Tam,
    k: &Kieu,
    kh: Khung,
    hu: &[Hu],
    sang: &[(f32, f32, f32, Mau)],
    tt: f32,
    q: &Quay,
    toi: bool,
    truoc: bool,
) {
    let (w, hh, u, g) = (kh.w, kh.h, kh.u, kh.g);
    let m = |c: u32, l: usize, d: bool| (k.mau)(h(c), l, d);
    let vong = |v: f32, n: f32| v.rem_euclid(n);
    let so = |i: i32, s: i32| bam(i, s + 40);
    let net = k.lw[1] * u * 0.7;
    if !truoc && k.chat != Chat::Giay && k.ma != "a1" {
        for (i, (x, y, r, c)) in sang.iter().enumerate() {
            let a = 0.13 + 0.07 * (tt * 1.3 + i as f32 * 2.0).sin();
            let (x, y) = q.p(*x, *y);
            let r = r * 3.4;
            t.to_toa(
                &pvong(x, y, r),
                ID,
                (x, y),
                r,
                &[(0.0, c.mo(a)), (1.0, c.mo(0.0))],
                tiny_skia::BlendMode::SourceOver,
            );
        }
    }
    for e in hu {
        match (e, truoc) {
            (Hu::Sao, false) => {
                for i in 0..34 {
                    let (x, y) = (so(i, 1) * w, so(i, 2) * g * 0.72);
                    let a = 0.35 + 0.65 * (tt * (0.8 + so(i, 3) * 1.6) + so(i, 4) * 6.0).sin().max(0.0);
                    let r = (1.4 + 2.6 * so(i, 5)) * u;
                    let c = if k.nhan.sang() > 0.5 && i % 4 == 0 { k.nhan } else { m(0xffffff, 0, true) };
                    if i % 9 == 0 && k.hau.diem == 0 {
                        t.to(&psao(x, y, r * 3.4, r * 0.9, 4, 0.0), ID, c.mo(a));
                    } else {
                        t.to(&pvong(x, y, r.max(0.8)), ID, c.mo(a));
                    }
                }
            }
            (Hu::May, false) => {
                for i in 0..3 {
                    let s = (120.0 + 90.0 * so(i, 1)) * u;
                    let x = vong(so(i, 2) * w + tt * (7.0 + 9.0 * so(i, 3)) * u, w + s * 3.0) - s * 1.5;
                    let y = (0.1 + 0.13 * i as f32) * hh;
                    let d = gop(&[
                        pbau(x - s * 0.55, y, s * 0.42, s * 0.3),
                        pbau(x, y - s * 0.16, s * 0.55, s * 0.42),
                        pbau(x + s * 0.55, y, s * 0.45, s * 0.3),
                        pcn(x - s * 0.9, y, s * 1.8, s * 0.28, s * 0.14),
                    ]);
                    t.to(&d, ID, m(if toi { 0x8a94b8 } else { 0xffffff }, 0, false).mo(0.5));
                }
            }
            (Hu::La, _) => {
                for i in 0..12 {
                    if (i % 3 == 0) != truoc {
                        continue;
                    }
                    let v = 60.0 + 60.0 * so(i, 1);
                    let y = vong(so(i, 2) * hh + tt * v * u, hh + 80.0 * u) - 40.0 * u;
                    let x = vong(so(i, 3) * w + tt * 26.0 * u + (tt * 1.4 + i as f32).sin() * 40.0 * u, w + 60.0 * u)
                        - 30.0 * u;
                    let s = (13.0 + 9.0 * so(i, 4)) * u;
                    let r = tt * (1.0 + so(i, 5)) + i as f32;
                    let l = (tt * 2.4 + i as f32 * 1.3).cos();
                    let (sn, cs) = r.sin_cos();
                    let tr = Transform::from_row(cs * l, sn * l, -sn, cs, x, y);
                    let d =
                        But::moi().m(0.0, -s).q(s * 0.9, -s * 0.2, 0.0, s).q(-s * 0.9, -s * 0.2, 0.0, -s).z().xong();
                    let c = m([0x6faa4a, 0xd8a23a, 0x9bc45a][i as usize % 3], 2, false);
                    t.to(&d, tr, c);
                    if net > 0.0 {
                        t.net(&d, tr, net * 0.8, k.muc);
                    }
                }
            }
            (Hu::BongBong, _) => {
                for i in 0..14 {
                    if (i % 4 == 0) != truoc {
                        continue;
                    }
                    let v = 50.0 + 70.0 * so(i, 1);
                    let y = hh - vong(so(i, 2) * hh + tt * v * u, hh + 60.0 * u);
                    let x = so(i, 3) * w + (tt * 1.6 + i as f32).sin() * 14.0 * u;
                    let r = (6.0 + 16.0 * so(i, 4)) * u;
                    let c = m(0xe8faff, 1, true);
                    t.to(&pvong(x, y, r), ID, c.mo(0.18));
                    t.net(&pvong(x, y, r), ID, 2.4 * u, c.mo(0.75));
                    t.to(&pvong(x - r * 0.35, y - r * 0.35, r * 0.2), ID, TRANG.mo(0.9));
                }
            }
            (Hu::Bui, _) => {
                for i in 0..22 {
                    if (i % 4 == 0) != truoc {
                        continue;
                    }
                    let x = vong(so(i, 1) * w + tt * (8.0 + 14.0 * so(i, 2)) * u, w);
                    let y = so(i, 3) * g + (tt * 0.6 + i as f32).sin() * 24.0 * u;
                    let r = (1.8 + 3.2 * so(i, 4)) * u;
                    let a = 0.18 + 0.32 * (tt * 1.1 + i as f32 * 1.9).sin().max(0.0);
                    t.to(&pvong(x, y, r.max(0.7)), ID, m(if toi { 0xffe2a0 } else { 0xffffff }, 2, true).mo(a));
                }
            }
            (Hu::Tuyet, _) => {
                for i in 0..52 {
                    if (i % 3 == 0) != truoc {
                        continue;
                    }
                    let v = 90.0 + 90.0 * so(i, 1);
                    let y = vong(so(i, 2) * hh + tt * v * u, hh + 20.0 * u) - 10.0 * u;
                    let x = vong(so(i, 3) * w + (tt * 0.9 + i as f32).sin() * 30.0 * u + tt * 22.0 * u, w);
                    let r = (2.6 + 5.0 * so(i, 4)) * u * if truoc { 1.4 } else { 1.0 };
                    t.to(&pvong(x, y, r.max(0.8)), ID, m(0xffffff, 2, true).mo(0.9));
                }
            }
            (Hu::Mua, _) => {
                let mut p = vec![];
                for i in 0..64 {
                    if (i % 3 == 0) != truoc {
                        continue;
                    }
                    let v = 1500.0 + 700.0 * so(i, 1);
                    let y = vong(so(i, 2) * hh + tt * v * u, hh + 120.0 * u) - 60.0 * u;
                    let x = vong(so(i, 3) * (w + 200.0 * u) - tt * v * 0.12 * u, w + 200.0 * u);
                    let l = (34.0 + 34.0 * so(i, 4)) * u;
                    p.push(pgap(&[(x, y), (x - l * 0.13, y + l)]));
                }
                t.net(&gop(&p), ID, if truoc { 3.6 } else { 2.4 } * u, m(0xdff0ff, 1, true).mo(0.55));
            }
            (Hu::Khoi, false) => {
                for i in 0..7 {
                    let p = vong(tt * 0.16 + i as f32 / 7.0, 1.0);
                    let (x, y) =
                        ((0.76 + 0.05 * (p * 5.0 + i as f32).sin()) * w, lerp(g - 180.0 * u, g - 620.0 * u, p));
                    let r = lerp(26.0, 92.0, p) * u;
                    t.to(&pvong(x, y, r), ID, m(if toi { 0x6a6a78 } else { 0xd8dae2 }, 0, false).mo(0.32 * (1.0 - p)));
                }
            }
            (Hu::TanLua, _) => {
                for i in 0..30 {
                    if (i % 3 == 0) != truoc {
                        continue;
                    }
                    let v = 90.0 + 160.0 * so(i, 1);
                    let y = hh - vong(so(i, 2) * hh + tt * v * u, hh);
                    let x = vong(so(i, 3) * w + (tt * 2.0 + i as f32).sin() * 30.0 * u, w);
                    let r = (2.0 + 4.0 * so(i, 4)) * u;
                    let a = 0.4 + 0.6 * (tt * 7.0 + i as f32 * 2.0).sin().abs();
                    t.to(
                        &pcn(x, y, r * 1.6, r * 1.6, 0.0),
                        ID,
                        m([0xff9a3a, 0xffd25a, 0xff5a2a][i as usize % 3], 2, true).mo(a),
                    );
                }
            }
            (Hu::Tia, false) => {
                for i in 0..4 {
                    let x = w * (0.08 + 0.27 * i as f32) + (tt * 0.3 + i as f32).sin() * 22.0 * u;
                    let a = 0.07 + 0.05 * (tt * 0.7 + i as f32 * 1.7).sin();
                    let c = m(0xfff4c8, 0, true);
                    t.to_doc(
                        &pdg(&[(x, -10.0), (x + 90.0 * u, -10.0), (x + 330.0 * u, g), (x + 60.0 * u, g)]),
                        ID,
                        (0.0, 0.0),
                        (0.0, g),
                        &[(0.0, c.mo(a * 2.0)), (1.0, c.mo(0.0))],
                        tiny_skia::BlendMode::SourceOver,
                    );
                }
            }
            _ => {}
        }
    }
}
/// Chuyển từ hình `a` (cuối cảnh trước) sang hình đang có trong `g`; `p` chạy 0 → 1
fn chuyen_canh(g: &mut Tam, a: &Tam, c: Ch, p: f32, k: &Kieu, kh: Khung, i: usize) {
    let (w, h2) = (g.w as usize, g.h as usize);
    let u = kh.u;
    let (fw, fh) = (kh.w, kh.h);
    let kin = g.kin();
    match c {
        Ch::Cat => {}
        Ch::Mo => {
            let e = p * p * (3.0 - 2.0 * p);
            g.dan(a, 0, 0, 1.0 - e);
        }
        Ch::Den => {
            if p < 0.45 {
                g.chep(a);
                g.to(&kin, ID, DEN.mo(p / 0.45));
            } else {
                g.to(&kin, ID, DEN.mo(1.0 - (p - 0.45) / 0.55));
            }
        }
        Ch::Trang => {
            if p < 0.2 {
                g.chep(a);
            }
            g.to(&kin, ID, TRANG.mo(if p < 0.2 { p / 0.2 } else { (1.0 - (p - 0.2) / 0.8).powi(2) }));
        }
        Ch::Truot => {
            let e = em(p);
            let n = if k.hau.diem > 0 { 2 } else { 1 };
            if i % 3 == 2 {
                let d = ((e * fh) as usize / n * n).min(h2);
                let b = g.pxr().to_vec();
                let s = a.pxr();
                let o = g.px();
                for y in 0..h2 {
                    let r = y + d;
                    o[y * w..(y + 1) * w].copy_from_slice(if r < h2 {
                        &s[r * w..(r + 1) * w]
                    } else {
                        &b[(r - h2) * w..(r - h2 + 1) * w]
                    });
                }
            } else {
                let trai = i % 3 == 0;
                let d = ((e * fw) as usize / n * n).min(w);
                let s = a.pxr();
                let o = g.px();
                let mut hang = vec![0u32; w];
                for y in 0..h2 {
                    let r = &mut o[y * w..(y + 1) * w];
                    hang.copy_from_slice(r);
                    let s = &s[y * w..(y + 1) * w];
                    if trai {
                        r[..w - d].copy_from_slice(&s[d..]);
                        r[w - d..].copy_from_slice(&hang[..d]);
                    } else {
                        r[d..].copy_from_slice(&s[..w - d]);
                        r[..d].copy_from_slice(&hang[w - d..]);
                    }
                }
            }
            let nh = (p * PI).sin();
            if nh > 0.2 && k.hau.diem == 0 && k.fps > 20.0 {
                nhoe_ngang(g, (nh * 34.0 * u) as usize, i % 3 == 2);
            }
        }
        Ch::Tron => {
            let e = em(p);
            let r = fw.hypot(fh) * 0.56 * e;
            let (x, y) = (fw / 2.0, fh * 0.46);
            let d = pvong(x, y, r.max(1.0));
            let mut b = Tam::moi(g.w, g.h);
            b.aa = g.aa;
            b.chep(g);
            b.cat_theo(&d, ID);
            g.chep(a);
            g.dan(&b, 0, 0, 1.0);
            g.net(&d, ID, 26.0 * u * (1.0 - e * 0.6), k.nhan);
        }
        Ch::Phong => {
            if p < 0.5 {
                let e = vao(p * 2.0);
                let z = 1.0 + e * 1.4;
                g.dat_nhanh(a, dat_tr(a, fw / 2.0, fh * 0.46 + (fh * 0.04) * z, z, 0.0), 1.0);
                g.to(&kin, ID, TRANG.mo(e * 0.25));
            } else {
                let e = ra((p - 0.5) * 2.0);
                let z = 1.0 + (1.0 - e) * 0.32;
                let mut b = Tam::moi(g.w, g.h);
                b.aa = g.aa;
                b.chep(g);
                g.dat_nhanh(&b, dat_tr(&b, fw / 2.0, fh / 2.0, z, 0.0), 1.0);
                g.to(&kin, ID, TRANG.mo((1.0 - e) * 0.25));
            }
        }
        Ch::Diem => {
            let n = ((if k.hau.diem > 0 { 40.0 } else { 90.0 } * u) as usize).max(8);
            let mut s = Hat::moi(9 + i as u32);
            let cot = w.div_ceil(n);
            let hang = h2.div_ceil(n);
            let b: Vec<bool> = (0..cot * hang).map(|_| s.so() > p).collect();
            let s = a.pxr();
            let o = g.px();
            for y in 0..h2 {
                for (cx, r) in o[y * w..(y + 1) * w].chunks_mut(n).enumerate() {
                    if b[y / n * cot + cx] {
                        let x = cx * n;
                        let l = r.len();
                        r.copy_from_slice(&s[y * w + x..y * w + x + l]);
                    }
                }
            }
        }
        Ch::Nhieu => {
            let mut r = Hat::moi((p * 9.0) as u32 * 7 + i as u32);
            let b = if p < 0.4 { a.pxr().to_vec() } else { g.pxr().to_vec() };
            let o = g.px();
            let mut y = 0;
            while y < h2 {
                let c = ((r.khoang(14.0, 120.0) * u) as usize).max(2);
                let d = if r.so() < 0.55 { (r.khoang(-70.0, 70.0) * u * (1.0 - p)) as i32 } else { 0 };
                let l = (r.khoang(6.0, 16.0) * u * (1.0 - p)) as i32;
                for yy in y..(y + c).min(h2) {
                    let s = &b[yy * w..(yy + 1) * w];
                    for x in 0..w as i32 {
                        let f = |e: i32| s[(x + e).clamp(0, w as i32 - 1) as usize].to_le_bytes();
                        o[yy * w + x as usize] = u32::from_le_bytes([f(d + l)[0], f(d)[1], f(d - l)[2], 255]);
                    }
                }
                y += c;
            }
        }
        Ch::Sap => {
            let n = 5;
            let b = g.pxr().to_vec();
            let s = a.pxr();
            let o = g.px();
            for x in 0..w {
                let j = x * n / w;
                let e = ra(kep((p - j as f32 * 0.1) / 0.6));
                let d = (e * fh) as usize;
                for y in 0..h2 {
                    o[y * w + x] = if y < d.min(h2) { b[(y + h2 - d.min(h2)) * w + x] } else { s[y * w + x] };
                }
            }
        }
        Ch::Giay | Ch::Quet => {
            let e = em(p);
            let x = lerp(-120.0 * u, fw + 160.0 * u, e);
            let mut r = Hat::moi(5 + i as u32);
            let m = 40;
            let bien = if c == Ch::Giay { 16.0 } else { 46.0 } * u;
            let ng = if c == Ch::Giay { 60.0 } else { 260.0 } * u;
            let mut v: Vec<(f32, f32)> = (0..=m)
                .map(|j| {
                    let q = j as f32 / m as f32;
                    (x + (0.5 - q) * ng + r.khoang(-bien, bien), lerp(-20.0, fh + 20.0, q))
                })
                .collect();
            let mep = v.clone();
            v.push((fw + 400.0 * u, fh + 20.0));
            v.push((fw + 400.0 * u, -20.0));
            let d = pdg(&v);
            let cat = {
                let mut b = Tam::moi(a.w, a.h);
                b.aa = g.aa;
                b.chep(a);
                let n = pdg(&[&mep[..], &[(-400.0 * u, fh + 20.0), (-400.0 * u, -20.0)]].concat());
                if let Some(pp) = &n {
                    let mut q = tiny_skia::Paint::default();
                    q.anti_alias = b.aa;
                    q.blend_mode = tiny_skia::BlendMode::DestinationOut;
                    q.set_color_rgba8(0, 0, 0, 255);
                    b.pm.fill_path(pp, &q, tiny_skia::FillRule::Winding, ID, None);
                }
                b
            };
            if c == Ch::Giay {
                do_bong(g, &d, ID, -8.0 * u, 4.0 * u, 18.0 * u, ha(0x1a1008, 0.5));
                let t: Vec<(f32, f32)> = mep.iter().map(|q| (q.0 - (9.0 + 12.0 * bam_f(q.1)) * u, q.1)).collect();
                let mut r2 = t;
                r2.push((fw + 400.0 * u, fh + 20.0));
                r2.push((fw + 400.0 * u, -20.0));
                g.to(&pdg(&r2), ID, h(0xfbf6ea));
                g.dan(&cat, 0, 0, 1.0);
            } else {
                g.dan(&cat, 0, 0, 1.0);
                let l = pgap(&mep);
                let l = l.as_ref().and_then(|p| run(p, 8.0 * u, 60.0 * u, 3));
                let mm = if k.nhan2.sang() < 0.9 { k.nhan2 } else { k.nhan };
                g.net(&l, ID, 30.0 * u, mm);
                g.net(&l, Transform::from_translate(-30.0 * u, 0.0), 12.0 * u, k.nhan);
            }
        }
    }
}
fn bam_f(v: f32) -> f32 {
    bam((v * 7.0) as i32, 3)
}
/// Nhoè theo một chiều cho cú lướt nhanh
fn nhoe_ngang(g: &mut Tam, n: usize, doc: bool) {
    if n < 2 {
        return;
    }
    let (w, h) = (g.w as usize, g.h as usize);
    let d = g.px();
    let b = 4usize;
    let bu = (n / b).max(1);
    if doc {
        let s = d.to_vec();
        for y in 0..h {
            let r: Vec<usize> = (0..b).map(|j| (y + j * bu).min(h - 1)).collect();
            let o = &mut d[y * w..(y + 1) * w];
            for x in 0..w {
                let t = r.iter().fold([0u32; 3], |t, r| {
                    let p = s[r * w + x].to_le_bytes();
                    [t[0] + p[0] as u32, t[1] + p[1] as u32, t[2] + p[2] as u32]
                });
                o[x] = u32::from_le_bytes([
                    (t[0] / b as u32) as u8,
                    (t[1] / b as u32) as u8,
                    (t[2] / b as u32) as u8,
                    255,
                ]);
            }
        }
        return;
    }
    for r in d.chunks_mut(w) {
        let s = r.to_vec();
        for x in 0..w {
            let mut t = [0u32; 3];
            for j in 0..b {
                let p = s[(x + j * bu).min(w - 1)].to_le_bytes();
                for q in 0..3 {
                    t[q] += p[q] as u32;
                }
            }
            r[x] = u32::from_le_bytes([(t[0] / b as u32) as u8, (t[1] / b as u32) as u8, (t[2] / b as u32) as u8, 255]);
        }
    }
}
