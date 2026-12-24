//! Cọ vẽ: cùng một hình, mỗi dạng tô bằng chất liệu của nó (mực, giấy cắt, màu nước, gạch bút, nét mảnh…).
use crate::{
    boi_canh::{self, Hu, Nen as NenT, O},
    duong::*,
    hinh::Hinh,
    kieu::*,
    mau::*,
    nguoi::khuyet,
    nhip::*,
    tam::*,
};
use tiny_skia::{BlendMode, FillRule, FilterQuality, Paint, PixmapPaint};
/// Khung hình: bề rộng, cao, đơn vị u (1/1080 cạnh ngắn), mặt đất g, dòng phụ đề
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Khung {
    pub w: f32,
    pub h: f32,
    pub u: f32,
    pub g: f32,
    pub phu: f32,
    pub doc: bool,
    pub ngang: bool,
}
impl Khung {
    pub fn moi(w: i32, h: i32) -> Khung {
        let (w, h) = (w as f32, h as f32);
        let (doc, ngang) = (h > w * 1.1, w > h * 1.1);
        Khung {
            w,
            h,
            u: w.min(h) / 1080.0,
            g: h * if ngang {
                0.8
            } else if doc {
                0.69
            } else {
                0.76
            },
            phu: h * if doc { 0.79 } else { 0.905 },
            doc,
            ngang,
        }
    }
}
/// Bóng khối: vệt tối nằm phía phải dưới của hình
pub fn bong_khoi(t: &mut Tam, d: &D, tr: Transform, dx: f32, dy: f32, m: Mau) {
    let Some(p) = d else { return };
    let Some(b) = p.bounds().transform(tr) else { return };
    let (x0, y0) = ((b.left().floor() - 2.0).max(0.0), (b.top().floor() - 2.0).max(0.0));
    let (x1, y1) = ((b.right().ceil() + 2.0).min(t.w as f32), (b.bottom().ceil() + 2.0).min(t.h as f32));
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let mut l = Tam::moi((x1 - x0) as i32, (y1 - y0) as i32);
    l.aa = t.aa;
    let q = tr.post_translate(-x0, -y0);
    l.to(d, q, m);
    l.to_che(d, q.post_translate(-dx, -dy), DEN, BlendMode::DestinationOut);
    t.dan(&l, x0 as i32, y0 as i32, 1.0)
}
/// Bóng đổ mềm sau một đường
pub fn do_bong(t: &mut Tam, d: &D, tr: Transform, dx: f32, dy: f32, nhoe: f32, m: Mau) {
    let Some(p) = d else { return };
    let Some(b) = p.bounds().transform(tr) else { return };
    if b.right() < 0.0 || b.bottom() < 0.0 || b.left() > t.w as f32 || b.top() > t.h as f32 {
        return;
    }
    let (x0, y0) = (b.left().floor().max(-nhoe * 3.0), b.top().floor().max(-nhoe * 3.0));
    let (x1, y1) = (b.right().ceil().min(t.w as f32 + nhoe * 3.0), b.bottom().ceil().min(t.h as f32 + nhoe * 3.0));
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let mut l = Tam::moi((x1 - x0) as i32, (y1 - y0) as i32);
    l.to(d, tr.post_translate(-x0, -y0), DEN);
    t.bong(&l, x0 + dx, y0 + dy, nhoe, m)
}
fn bang(m: impl Fn(f32) -> Mau) -> Vec<u32> {
    (0..256).map(|i| mu(m(i as f32 / 255.0))).collect()
}
/// Bước đọc vân sao cho cỡ vân không đổi khi xuất to hay nhỏ
pub fn buoc(u: f32, k: f32) -> u32 {
    (65536.0 / (u * k).max(0.12)) as u32
}
/// Mảng càng rộng thì vân càng to và nhạt, để nền không bị loang lổ
fn do_lon(d: &D, tr: Transform, u: f32) -> (f32, f32) {
    let l = d
        .as_ref()
        .and_then(|p| p.bounds().transform(tr))
        .map(|b| b.width().min(b.height() * 2.0) / (u * 1080.0))
        .unwrap_or(0.0);
    if l > 0.6 {
        (0.34, 3.4)
    } else if l > 0.3 {
        (0.6, 1.8)
    } else {
        (1.0, 1.0)
    }
}
/// Tô một đường bằng chất liệu của dạng `k`; `c` là màu đã đổi
pub fn chat(t: &mut Tam, k: &Kieu, d: &D, tr: Transform, c: Mau, le: bool, u: f32) {
    match k.chat {
        Chat::Nuoc => {
            let (e, z) = do_lon(d, tr, u);
            t.to_l(d, tr, c.mo(0.86), le);
            let v = van(TenVan::Loang);
            let (a, b) = (c.toi(0.3), c.nhat(0.4));
            let q = bang(|i| if i > 0.5 { b.mo((i - 0.5) * 1.2 * c.a * e) } else { a.mo((0.5 - i) * 1.1 * c.a * e) });
            let bx = buoc(u, 1.7 * z);
            t.phu(d, tr, le, |x, y| q[dv(v, x, y, bx, 0, 0) as usize]);
        }
        Chat::Gach => {
            t.to_l(d, tr, c, le);
            let y = c.sang();
            let (tv, m) = if y > 0.8 {
                return;
            } else if y > 0.62 {
                (TenVan::Gach1, 0.34)
            } else if y > 0.4 {
                (TenVan::Gach2, 0.42)
            } else {
                (TenVan::Gach3, 0.5)
            };
            let v = van(tv);
            let q = bang(|i| k.muc.mo(i * m * c.a));
            let bx = buoc(u, 1.0);
            t.phu(d, tr, le, |x, y| q[dv(v, x, y, bx, 0, 0) as usize]);
        }
        Chat::Chi => {
            t.to_l(d, tr, c.nhat(0.42), le);
            let v = van(TenVan::Chi);
            let q = bang(|i| c.toi(0.06).mo(i * 0.85 * c.a));
            let bx = buoc(u, 1.15);
            t.phu(d, tr, le, |x, y| q[dv(v, x, y, bx, 0, 0) as usize]);
        }
        Chat::Mem => {
            let (e, z) = do_lon(d, tr, u);
            t.to_l(d, tr, c, le);
            let v = van(TenVan::Loang);
            let (a, b) = (c.toi(0.16), c.nhat(0.2));
            let q = bang(|i| if i > 0.5 { b.mo((i - 0.5) * 1.1 * c.a * e) } else { a.mo((0.5 - i) * 1.1 * c.a * e) });
            let bx = buoc(u, 1.3 * z);
            t.phu(d, tr, le, |x, y| q[dv(v, x, y, bx, 130, 70) as usize]);
        }
        Chat::Vox => {
            t.to_l(d, tr, c, le);
            let q: Vec<u32> = vec![mu(DEN.mo(0.34)), mu(DEN.mo(0.0))];
            let y = c.sang();
            let r = ((1.0 - y) * 0.62).sqrt() * 0.7;
            let g = (8.5 * u).max(2.0);
            let (cs, sn) = (0.7071 / g, 0.7071 / g);
            t.phu(d, tr, le, |x, y| {
                let (x, y) = (x as f32, y as f32);
                let a = (x * cs - y * sn).rem_euclid(1.0) - 0.5;
                let b = (x * sn + y * cs).rem_euclid(1.0) - 0.5;
                q[(a * a + b * b > r * r) as usize]
            });
        }
        _ => t.to_l(d, tr, c, le),
    }
}
/// Máy vẽ bối cảnh theo dạng: ba lớp xa, giữa, gần
pub struct VeNen<'a> {
    pub k: &'a Kieu,
    pub kh: Khung,
    pub lop: Vec<Tam>,
    pub hu: Vec<Hu>,
    pub sang: Vec<(f32, f32, f32, Mau)>,
    pub toi: bool,
    pub mau3: [Mau; 3],
    pub tieu: bool,
    m: Transform,
    hat: u32,
}
impl<'a> VeNen<'a> {
    pub fn moi(k: &'a Kieu, kh: Khung) -> VeNen<'a> {
        let (mx, my) = ((kh.w * 0.08).ceil(), (kh.h * 0.06).ceil());
        let (w, h) = ((kh.w + 2.0 * mx) as i32, (kh.h + 2.0 * my) as i32);
        let lop = (0..3)
            .map(|_| {
                let mut t = Tam::moi(w, h);
                t.aa = k.hau.diem == 0;
                t
            })
            .collect();
        VeNen {
            k,
            kh,
            lop,
            hu: vec![],
            sang: vec![],
            toi: false,
            mau3: [k.giay; 3],
            tieu: false,
            m: Transform::from_translate(mx, my),
            hat: 1,
        }
    }
    pub fn canh(mut self, ma: &str, hat: u32) -> Self {
        boi_canh::ve(ma, &mut self, hat);
        self
    }
    pub fn le(&self) -> (f32, f32) {
        (self.m.tx, self.m.ty)
    }
}
impl NenT for VeNen<'_> {
    fn kho(&self) -> (f32, f32, f32, f32) {
        (self.kh.w, self.kh.h, self.kh.u, self.kh.g)
    }
    fn hu(&mut self, h: Hu) {
        self.hu.push(h)
    }
    fn troi(&mut self, a: Mau, b: Mau, toi: bool) {
        self.toi = toi;
        let m = (self.k.troi)(a, b, toi);
        self.mau3 = m;
        let t = &mut self.lop[0];
        let kin = t.kin();
        let y1 = self.m.ty + self.kh.g + 60.0 * self.kh.u;
        t.to_doc(
            &kin,
            Transform::identity(),
            (0.0, 0.0),
            (0.0, y1),
            &[(0.0, m[0]), (0.55, m[1]), (1.0, m[2])],
            BlendMode::SourceOver,
        );
        let u = self.kh.u;
        match self.k.chat {
            Chat::Nuoc | Chat::Mem => {
                let v = van(TenVan::Loang);
                let e = if self.k.chat == Chat::Nuoc { 0.34 } else { 0.12 };
                let q = bang(|i| if i > 0.5 { TRANG.mo((i - 0.5) * e) } else { m[0].toi(0.35).mo((0.5 - i) * e) });
                let bx = buoc(u, 5.0);
                t.phu(&kin, Transform::identity(), false, |x, y| q[dv(v, x, y, bx, 40, 10) as usize]);
            }
            Chat::Gach => {
                let v = van(TenVan::Gach1);
                let i = self.k.muc;
                let q = bang(|a| i.mo(a * 0.16));
                let bx = buoc(u, 1.4);
                t.phu(&kin, Transform::identity(), false, |x, y| q[dv(v, x, y, bx, 0, 0) as usize]);
            }
            _ => {}
        }
    }
    fn sang(&mut self, x: f32, y: f32, r: f32, c: Mau) {
        // cảnh có tiêu đề ở trên: dời mặt trời, mặt trăng lên góc cho khỏi đè lên chữ
        let (x, y, r) =
            if self.tieu && y < 0.25 { (if x > 0.5 { 0.9 } else { 0.1 }, 0.028, r * 0.85) } else { (x, y, r) };
        let (x, y, r) = (x * self.kh.w + self.m.tx, y * self.kh.h + self.m.ty, r * self.kh.u);
        let k = self.k;
        let m = if k.chat == Chat::Bong { h(0xffd98a) } else { c };
        self.sang.push((x - self.m.tx, y - self.m.ty, r, m));
        let t = &mut self.lop[0];
        let id = Transform::identity();
        if !matches!(k.chat, Chat::Giay | Chat::Gach) && k.ma != "a1" {
            let a = if k.chat == Chat::Muc { 0.55 } else { 0.85 };
            t.to_toa(
                &pvong(x, y, r * 4.4),
                id,
                (x, y),
                r * 4.4,
                &[(0.0, m.mo(a)), (0.22, m.mo(a * 0.8)), (0.45, m.mo(0.25)), (1.0, m.mo(0.0))],
                BlendMode::SourceOver,
            );
        }
        let tr = self.m;
        self.m = id;
        let c = if k.chat == Chat::Bong { h(0xfff0c4) } else { c };
        let d = pvong(x, y, r);
        if k.chat == Chat::Bong || k.ma == "a1" {
            self.lop[0].to(
                &d,
                id,
                if k.ma == "a1" {
                    if self.toi {
                        TRANG
                    } else {
                        h(0xd8201c)
                    }
                } else {
                    c
                },
            );
        } else {
            self.v(0, d, c, O { mong: true, den: true, ..O::default() });
        }
        self.m = tr;
    }
    fn v(&mut self, l: usize, d: D, c0: Mau, o: O) {
        let k = self.k;
        let u = self.kh.u;
        let tr = self.m;
        self.hat = self.hat.wrapping_add(1);
        let mut c = (k.mau)(c0, l, o.den);
        if o.mo > 0.0 {
            c = c.mo(o.mo);
        }
        let t = &mut self.lop[l];
        if o.duong > 0.0 {
            t.net(&d, tr, o.duong.max(1.0), if k.lw[1] > 0.0 && c0.sang() < 0.3 { k.muc } else { c });
            return;
        }
        let vien = !o.khong_vien && o.mo == 0.0;
        let w = k.lw[l] * u * if o.mong { 0.6 } else { 1.0 };
        let d = if k.run > 0.0 && vien { d.as_ref().and_then(|p| run(p, k.run * u, 34.0 * u, self.hat)) } else { d };
        if k.chat == Chat::Giay {
            let e = k.ng.vien.map(|v| v.1).unwrap_or(0.012) * 420.0 * u;
            if vien && !o.mong {
                do_bong(t, &d, tr, 0.0, 7.0 * u, 9.0 * u, ha(0x28190f, 0.5));
                t.net(&d, tr, e * 2.0, k.giay);
                t.to(&d, tr, k.giay);
            }
            t.to(&d, tr, c);
            if vien && !o.mong && e < 5.0 * u {
                bong_khoi(t, &d, tr, 9.0 * u, 7.0 * u, h(0x1c1020).mo(0.12));
            }
            return;
        }
        if o.gop && w > 0.0 && vien {
            t.net(&d, tr, w * 2.0, k.muc);
        }
        chat(t, k, &d, tr, c, false, u);
        if o.khoi {
            match k.chat {
                Chat::Phang if k.ma == "kurz" => bong_khoi(t, &d, tr, 26.0 * u, 14.0 * u, h(0x140850).mo(0.26)),
                Chat::Phang | Chat::Muc => bong_khoi(t, &d, tr, 26.0 * u, 14.0 * u, h(0x280a32).mo(0.14)),
                Chat::Truyen => {
                    bong_khoi(t, &d, tr, 38.0 * u, 20.0 * u, h(0x0a0618).mo(0.3));
                    bong_khoi(t, &d, tr, -9.0 * u, -7.0 * u, TRANG.mo(0.16));
                }
                Chat::Mem => bong_khoi(t, &d, tr, 30.0 * u, 18.0 * u, h(0x3a3060).mo(0.12)),
                Chat::Bong => bong_khoi(t, &d, tr, -6.0 * u, -5.0 * u, h(0xffb347).mo(0.3)),
                _ => {}
            }
        }
        if k.chat == Chat::Nuoc && vien {
            t.net(&d, tr, 5.0 * u, c.tron(k.muc, 0.4).mo(0.35));
        }
        if !o.gop && w > 0.0 && vien {
            let m = if l == 0 { c.tron(k.muc, 0.55) } else { k.muc };
            let m = if k.chat == Chat::Nuoc { m.mo(0.75) } else { m };
            t.net(&d, tr, w, m);
            if matches!(k.chat, Chat::Chi | Chat::Gach) {
                let e = d.as_ref().and_then(|p| run(p, k.run * u * 1.3, 40.0 * u, self.hat + 500));
                t.net(&e, tr, w * 0.55, m.mo(0.6));
            }
        }
    }
}
/// Vẽ một hình trong kho thành tấm vuông cạnh 1,5 × `co`, tâm ở giữa. `t` < 1 là đang vẽ dần.
/// Dạng nền tối: màu quá tối của hình phải nâng lên mới thấy
pub fn nen_toi(k: &Kieu) -> bool {
    matches!(k.nen, Nen::Toi | Nen::Rieng(R::SpToi | R::MoXe | R::Toan)) || k.ma == "b3"
}
fn nang_sang(k: &Kieu, c: Mau) -> Mau {
    if !nen_toi(k) {
        return c;
    }
    let l = c.sang();
    if l < 0.4 {
        c.tron(if k.ma == "b3" || k.ma == "mo_xe" { h(0xd8dee2) } else { h(0xc9d4ff) }, (0.4 - l) * 1.5)
    } else {
        c
    }
}
pub fn hinh(k: &Kieu, hi: &Hinh, co: f32, hat: u32, t: f32) -> Tam {
    let n = (co * 1.5).ceil().max(4.0);
    let mut g = Tam::moi(n as i32, n as i32);
    g.aa = k.hau.diem == 0;
    let s = co / 32.0;
    let c = n / 2.0;
    let tr = Transform::from_row(s, 0.0, 0.0, s, c - 16.0 * s, c - hi.h / 2.0 * s);
    let u = co / 400.0;
    let kh = u.max(0.3);
    if let Some(a) = &hi.anh {
        return anh(k, a, g, co, u);
    }
    let nep = |w: f32| w / s;
    let manh = &hi.manh;
    let ve = |d: &Path, i: usize| -> D {
        let d = if k.run > 0.0 {
            run(d, k.run * 0.8 * u / s * if co < 200.0 { 0.6 } else { 1.0 }, 26.0 * u / s, hat * 131 + i as u32)
        } else {
            Some(d.clone())
        };
        if t < 1.0 {
            d.as_ref().and_then(|p| cat(p, t))
        } else {
            d
        }
    };
    match k.chat {
        Chat::Net | Chat::But | Chat::Chi => {
            let w = match k.chat {
                Chat::Net => k.lw[0] * 1.1,
                _ => k.lw[0] * 1.5,
            } * kh.max(0.6)
                * if k.chat == Chat::Net { 1.0 } else { (co / 400.0).clamp(0.5, 1.2) / kh.max(0.6) };
            let to = k.ma == "toan";
            let mo = kep((t - 0.7) / 0.3);
            for (i, p) in manh.iter().enumerate() {
                let v = nang_sang(k, (k.vat)(p.mau));
                let kin = Some(p.d.clone());
                let b = p.d.bounds();
                let be = b.width().max(b.height());
                if p.net > 0.0 {
                    let d = ve(&p.d, i);
                    g.net(&d, tr, p.net, if to { v } else { k.muc });
                    continue;
                }
                match k.chat {
                    Chat::Net => {
                        if t >= 1.0 {
                            g.to_l(&kin, tr, if to { v.tron(k.giay, 0.82) } else { v }, p.le);
                        }
                    }
                    Chat::But => {
                        if mo > 0.0 {
                            let q = tr.post_translate(5.0 * u, 4.0 * u);
                            g.to_l(&kin, q, v.mo(p.mau.a * mo), p.le)
                        }
                    }
                    _ => {
                        if mo > 0.0 {
                            let mut v = v;
                            v.a = p.mau.a * mo;
                            chat(&mut g, k, &kin, tr, v, p.le, u.max(0.5))
                        }
                    }
                }
                if be > 3.2 || manh.len() < 4 {
                    let d = ve(&p.d, i);
                    let m = if to { v } else { k.muc };
                    g.net(&d, tr, nep(w * if be < 8.0 { 0.75 } else { 1.0 }), m);
                    if k.chat == Chat::Chi {
                        let e = run(&p.d, k.run * 1.1 * u / s, 30.0 * u / s, hat * 31 + i as u32 + 77);
                        if t >= 1.0 {
                            g.net(&e, tr, nep(w * 0.5), m.mo(0.55));
                        }
                    }
                } else if k.chat == Chat::Net {
                    let m = if to { v } else { k.muc.tron(k.giay, 0.4) };
                    let d = ve(&p.d, i);
                    g.net(&d, tr, nep(w * 0.6), m);
                }
            }
            return g;
        }
        _ => {}
    }
    let vien = match k.chat {
        Chat::Muc | Chat::Truyen => (k.lw[2].max(4.0) * 2.7 * u, k.muc),
        Chat::Giay => (k.ng.vien.map(|v| v.1).unwrap_or(0.012) * 1800.0 * u, k.giay),
        Chat::Vox => (24.0 * u, TRANG),
        Chat::Phang if k.lw[2] > 3.0 => (k.lw[2] * 2.7 * u, k.muc),
        Chat::Mem if k.lw[2] > 0.0 => (k.lw[2] * 2.2 * u, k.muc),
        _ => (0.0, k.muc),
    };
    if vien.0 > 0.0 {
        for p in manh {
            let d = Some(p.d.clone());
            if p.net > 0.0 {
                g.net(&d, tr, p.net + nep(vien.0), vien.1)
            } else {
                g.net(&d, tr, nep(vien.0), vien.1);
                if vien.1 == k.giay || k.chat == Chat::Vox {
                    g.to(&d, tr, vien.1)
                }
            }
        }
    }
    for (i, p) in manh.iter().enumerate() {
        let mut c = nang_sang(k, (k.vat)(p.mau));
        c.a = p.mau.a;
        let d = if k.run > 0.0 {
            run(&p.d, k.run * 0.7 * u / s, 28.0 * u / s, hat * 131 + i as u32)
        } else {
            Some(p.d.clone())
        };
        if p.net > 0.0 {
            g.net(&d, tr, p.net, c);
            continue;
        }
        chat(&mut g, k, &d, tr, c, p.le, u.max(0.45));
        if matches!(k.chat, Chat::Nuoc | Chat::Gach) {
            let w = if k.chat == Chat::Nuoc { 4.2 } else { 5.0 };
            g.net(&d, tr, nep(w * u), k.muc.mo(if k.chat == Chat::Nuoc { 0.6 } else { 0.95 }));
        }
    }
    let (a, b) = ((n * 0.2, n * 0.2), (n * 0.82, n * 0.82));
    match k.chat {
        Chat::Phang if k.hau.diem == 0 && k.ma != "chu_dong" => {
            let m = if k.ma == "kurz" { h(0x1e0a50) } else { h(0x1a1430) };
            g.phu_len(a, b, &[(0.45, m.mo(0.0)), (1.0, m.mo(if k.ma == "kurz" { 0.38 } else { 0.18 }))]);
        }
        Chat::Muc => g.phu_len(a, b, &[(0.45, ha(0x1e0a28, 0.0)), (1.0, ha(0x1e0a28, 0.14))]),
        Chat::Truyen => {
            g.phu_len(a, b, &[(0.42, ha(0x0a0614, 0.0)), (0.62, ha(0x0a0614, 0.2)), (1.0, ha(0x0a0614, 0.34))])
        }
        Chat::Mem => g.phu_len(a, b, &[(0.3, ha(0xfff6e0, 0.12)), (0.6, ha(0x3a3060, 0.0)), (1.0, ha(0x3a3060, 0.2))]),
        Chat::Giay => {
            let v = van(TenVan::Giay);
            g.van_nhan(v, u.max(0.5), 1.0, 60, 200);
            g.phu_len(a, b, &[(0.5, ha(0x1c1020, 0.0)), (1.0, ha(0x1c1020, 0.12))])
        }
        Chat::Bong => g.phu_len(a, b, &[(0.3, ha(0xffc878, 0.1)), (0.6, ha(0x100408, 0.0)), (1.0, ha(0x100408, 0.4))]),
        _ => {}
    }
    g
}
/// Bóng đi kèm hình của từng dạng: màu, nhoè, dời xuống
pub fn bong_vat(k: &Kieu) -> (Mau, f32, f32) {
    match k.chat {
        Chat::Muc => (ha(0x1e141e, 0.26), 10.0, 9.0),
        Chat::Truyen => (ha(0x000000, 0.5), 5.0, 12.0),
        Chat::Giay => (ha(0x28190f, 0.5), 11.0, 11.0),
        Chat::Vox => (ha(0x1e140a, 0.5), 13.0, 13.0),
        Chat::Phang => match k.ma {
            "kurz" => (ha(0xffbe78, 0.55), 34.0, 0.0),
            "sp_toi" => (ha(0x3a6aff, 0.5), 40.0, 0.0),
            "mo_xe" => (ha(0x000000, 0.7), 26.0, 20.0),
            "chu_dong" | "do_thi" => (ha(0, 0.0), 0.0, 0.0),
            _ if k.hau.diem > 0 || k.hau.riso => (ha(0, 0.0), 0.0, 0.0),
            _ => (ha(0x1a2a50, 0.24), 24.0, 16.0),
        },
        Chat::Mem => (ha(0x3a3050, 0.22), 14.0, 9.0),
        Chat::Nuoc => (ha(0x503c6e, 0.18), 8.0, 7.0),
        Chat::Bong => {
            if k.ma == "b3" {
                (ha(0xdfe8ff, 0.35), 22.0, 0.0)
            } else {
                (ha(0xffaa46, 0.6), 18.0, 0.0)
            }
        }
        _ => (ha(0, 0.0), 0.0, 0.0),
    }
}
fn anh(k: &Kieu, a: &Tam, mut g: Tam, co: f32, u: f32) -> Tam {
    // ảnh người dùng: cho vào khung và ngả màu theo dạng
    let z = (co / a.w as f32).min(co / a.h as f32);
    let (w, h2) = (a.w as f32 * z, a.h as f32 * z);
    let (x, y) = ((g.w as f32 - w) / 2.0, (g.h as f32 - h2) / 2.0);
    let mut b = Tam::moi(w as i32, h2 as i32);
    let q = PixmapPaint { opacity: 1.0, blend_mode: BlendMode::SourceOver, quality: FilterQuality::Bilinear };
    let nho = if z < 0.5 { Some(a.thu(w as i32, h2 as i32)) } else { None };
    match &nho {
        Some(n) => b.chep(n),
        None => b.pm.draw_pixmap(0, 0, a.pm.as_ref(), &q, Transform::from_scale(z, z), None),
    }
    let e = if matches!(k.chat, Chat::Giay | Chat::Vox | Chat::Chi | Chat::Gach | Chat::But | Chat::Nuoc) {
        16.0 * u
    } else {
        8.0 * u
    };
    let khung = if matches!(k.chat, Chat::Muc | Chat::Truyen) {
        k.muc
    } else if k.chat == Chat::Net || k.chat == Chat::Bong {
        k.muc.tron(k.nhan, 0.3)
    } else {
        h(0xfdfaf2)
    };
    let e = if k.chat == Chat::Net { 2.0 * u } else { e };
    let d = pcn(x - e, y - e, w + 2.0 * e, h2 + 2.0 * e, 4.0 * u);
    g.to(&d, Transform::identity(), khung);
    let vat = k.vat;
    let doi = !matches!(k.chat, Chat::Net | Chat::But | Chat::Muc | Chat::Phang) || k.ma == "a1";
    if doi {
        for p in b.px() {
            let c = p.to_le_bytes();
            if c[3] == 0 {
                continue;
            }
            let m = Mau { r: c[0] as f32 / 255.0, g: c[1] as f32 / 255.0, b: c[2] as f32 / 255.0, a: 1.0 };
            *p = mu(vat(m));
        }
    }
    g.dan(&b, x as i32, y as i32, 1.0);
    g
}
/// Kiểu thẻ và bảng của từng dạng
#[derive(Clone, Copy)]
pub struct The {
    pub nen: Mau,
    pub vien: Mau,
    pub lw: f32,
    pub bo: f32,
    pub bong: u8,
    pub chu: Mau,
    pub nhan: Mau,
    pub run: f32,
}
pub fn the(k: &Kieu) -> The {
    let t = |nen, vien, lw, bo, bong, chu| The { nen, vien, lw, bo, bong, chu, nhan: k.nhan, run: 0.0 };
    if let Some(b) = k.ba {
        return match b {
            Ba::Khoi => t(ha(0x101010, 0.72), h(0x8b8b8b), 5.0, 0.0, 0, TRANG),
            Ba::KhoiDem => t(ha(0x140f1e, 0.82), h(0x6a5a8a), 4.0, 0.0, 0, TRANG),
            Ba::Dochoi => The { nhan: k.nhan2, ..t(TRANG, h(0x101014), 9.0, 30.0, 1, h(0x101014)) },
            Ba::Ps1 => t(ha(0x2a1c12, 0.86), h(0xc89a5a), 4.0, 4.0, 0, h(0xffe8b0)),
            Ba::Ps2 => t(ha(0x120a2a, 0.78), h(0xff4fa0), 3.0, 6.0, 0, TRANG),
            Ba::Nha => t(ha(0x2f7fd0, 0.92), h(0xbfe0ff), 5.0, 26.0, 2, TRANG),
            Ba::Bong => t(ha(0x181414, 0.78), ha(0xffffff, 0.2), 2.0, 26.0, 2, TRANG),
            Ba::ThanhPho => The { nhan: k.nhan, ..t(TRANG, h(0xe2e6ec), 2.0, 28.0, 2, h(0x1f2937)) },
        };
    }
    match k.chat {
        Chat::Muc if k.ma == "a2" => The { nhan: k.nhan2, ..t(TRANG, h(0x16161a), 2.4, 20.0, 2, k.muc) },
        Chat::Muc if k.ma == "vi_sao" => The { nhan: k.nhan2, run: 1.6, ..t(h(0xfffaee), k.muc, 3.4, 16.0, 0, k.muc) },
        Chat::Muc if k.ma == "a7" => t(h(0xf4f4e8), k.muc, 5.0, 10.0, 0, k.muc),
        Chat::Muc => The { nhan: k.nhan2, ..t(k.giay, k.muc, 6.0, 26.0, 1, k.muc) },
        Chat::Truyen => {
            if matches!(k.ma, "sinh_ton" | "b4") {
                t(ha(0x0c1218, 0.85), k.nhan.tron(DEN, 0.3), 3.0, 8.0, 0, h(0xf2ead8))
            } else {
                The { nhan: k.nhan2, ..t(h(0xfdf6e6), k.muc, 6.0, 12.0, 1, k.muc) }
            }
        }
        Chat::Phang => match k.ma {
            "kurz" => t(ha(0x1c1052, 0.84), ha(0x8a6cff, 0.6), 3.0, 30.0, 0, TRANG),
            "do_thi" => The { nhan: k.nhan2, ..t(TRANG, h(0xe2e4e6), 2.0, 14.0, 0, k.muc) },
            "mo_xe" => t(ha(0x181c20, 0.94), h(0x3a4046), 2.0, 10.0, 0, h(0xe8ecef)),
            "chu_dong" => t(h(0x171917), h(0x3a3d39), 2.0, 8.0, 0, h(0xf1eee6)),
            "in_muc" => t(h(0xfaf7f2), h(0xd8cfc0), 2.0, 8.0, 2, k.muc),
            "sp_sang" => t(TRANG, h(0xe4eaf2), 2.0, 26.0, 2, k.muc),
            "sp_toi" => t(h(0x0f1730), h(0x2a3a6a), 2.0, 26.0, 0, TRANG),
            "riso" => The { nhan: k.nhan2, ..t(h(0xfdf8ee), h(0x2b2a8a), 6.0, 0.0, 0, h(0x2b2a8a)) },
            "b7" => t(h(0x1a1c2c), h(0x73eff7), 5.0, 0.0, 0, h(0xf4f4f4)),
            _ => t(h(0x140f28), TRANG, 5.0, 0.0, 0, TRANG),
        },
        Chat::Giay | Chat::Vox => The {
            nhan: if k.chat == Chat::Vox { k.nhan2 } else { h(0xd8482a) },
            ..t(h(0xfcf8ec), h(0xfcf8ec), 0.0, 3.0, 2, h(0x241f1c))
        },
        Chat::Nuoc => The { nhan: h(0xc8502a), run: 1.6, ..t(ha(0xfffaf0, 0.94), k.muc, 2.8, 20.0, 0, k.muc) },
        Chat::Mem => The { nhan: k.nhan2, ..t(ha(0xfffcf2, 0.95), k.muc, 2.4, 26.0, 2, k.muc) },
        Chat::Gach => The { nhan: k.nhan2, run: 1.2, ..t(h(0xfaf2de), k.muc, 3.2, 10.0, 0, k.muc) },
        Chat::Chi => The { nhan: k.nhan2, run: 2.0, ..t(ha(0xf6eedc, 0.7), k.muc, 2.8, 12.0, 0, k.muc) },
        Chat::But => The { nhan: k.nhan2, run: k.run, ..t(k.giay.tron(TRANG, 0.6), k.muc, k.lw[0], 14.0, 0, k.muc) },
        Chat::Bong => {
            if k.ma == "b3" {
                t(h(0x0c0f10), h(0xdfe6e6), 4.0, 0.0, 0, h(0xf4f8f8))
            } else {
                t(ha(0x1a0a0c, 0.86), h(0xffb347), 3.0, 14.0, 0, h(0xfff0cf))
            }
        }
        _ => match k.ma {
            "dang_truc" => The { nhan: k.nhan, ..t(TRANG, h(0xc4c4cc), 1.6, 10.0, 0, k.nhan) },
            "toan" => t(ha(0x0e0e10, 0.9), h(0x58c4dd), 2.4, 6.0, 0, TRANG),
            _ => The { nhan: k.nhan2, ..t(DEN, k.muc, k.lw[0], 4.0, 0, TRANG) },
        },
    }
}
/// Vẽ khung thẻ
pub fn ve_the(t: &mut Tam, k: &Kieu, q: &The, x: f32, y: f32, w: f32, h2: f32, u: f32, hat: u32) {
    if w < 2.0 || h2 < 2.0 {
        return;
    }
    let id = Transform::identity();
    let bo = (q.bo * u).min(h2 / 2.0).min(w / 2.0);
    let d = if matches!(k.chat, Chat::Giay | Chat::Vox) {
        xe(x, y, w, h2, 5.0 * u, hat)
    } else {
        let d = pcn(x, y, w, h2, bo);
        if q.run > 0.0 {
            d.as_ref().and_then(|p| run(p, q.run * u, 34.0 * u, hat))
        } else {
            d
        }
    };
    match q.bong {
        1 => t.to(&pcn(x + 7.0 * u, y + 11.0 * u, w, h2, bo), id, k.muc.mo(0.85)),
        2 => do_bong(
            t,
            &d,
            id,
            0.0,
            10.0 * u,
            16.0 * u,
            if matches!(k.chat, Chat::Giay | Chat::Vox) { ha(0x28190f, 0.45) } else { ha(0x1a2a50, 0.2) },
        ),
        _ => {}
    }
    t.to(&d, id, q.nen);
    if matches!(k.ba, Some(Ba::Nha)) {
        let g = pcn(x, y, w, h2 * 0.5, bo);
        t.to(&g, id, TRANG.mo(0.12));
    }
    if q.lw > 0.0 {
        t.net(&d, id, (q.lw * u).max(1.0), q.vien);
    }
}
/// Mảnh giấy xé mép
pub fn xe(x: f32, y: f32, w: f32, h2: f32, e: f32, hat: u32) -> D {
    let mut r = Hat::moi(hat + 3);
    let n = ((w / (26.0 * e / 5.0)) as i32).clamp(4, 60);
    let mut p = vec![];
    for i in 0..=n {
        p.push((x + w * i as f32 / n as f32, y + r.khoang(-0.6, 0.6) * e));
    }
    p.push((x + w + r.khoang(-0.4, 0.4) * e, y + h2 * 0.5));
    for i in (0..=n).rev() {
        p.push((x + w * i as f32 / n as f32, y + h2 + r.khoang(-0.6, 0.6) * e));
    }
    p.push((x + r.khoang(-0.4, 0.4) * e, y + h2 * 0.5));
    pdg(&p)
}
/// Vầng khuyết dùng cho hành tinh
pub fn hanh_tinh(t: &mut Tam, x: f32, y: f32, r: f32, c: Mau, toi: Mau) {
    let id = Transform::identity();
    t.to(&pvong(x, y, r), id, c);
    t.to(&khuyet(x, y, r, -r * 0.36, -r * 0.16), id, toi);
}
pub fn mau_paint(m: Mau, che: BlendMode) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(m.sk());
    p.blend_mode = che;
    p.anti_alias = true;
    p
}
pub const DAY: FillRule = FillRule::Winding;
