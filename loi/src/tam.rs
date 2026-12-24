//! Tấm vẽ: một lớp hình RGBA. Tô, viền, đổ bóng, làm nhoè, in vân, ghép lớp.
use crate::{duong::*, mau::*, nhip::*};
use std::sync::OnceLock;
use tiny_skia::*;
pub struct Tam {
    pub w: i32,
    pub h: i32,
    pub pm: Pixmap,
    pub aa: bool,
}
/// Mặt nạ độ phủ 8 bit
pub struct Mat {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u8>,
}
#[inline(always)]
pub fn nhan(c: u32, a: u32) -> u32 {
    let rb = (c & 0xff00ff) * a + 0x800080;
    let ag = (c >> 8 & 0xff00ff) * a + 0x800080;
    ((rb + (rb >> 8 & 0xff00ff)) >> 8 & 0xff00ff) | ((ag + (ag >> 8 & 0xff00ff)) & 0xff00ff00)
}
#[inline(always)]
pub fn tron2(a: u32, b: u32, w: u32) -> u32 {
    let i = 256 - w;
    let rb = ((a & 0xff00ff) * i + (b & 0xff00ff) * w) >> 8 & 0xff00ff;
    let ag = ((a >> 8 & 0xff00ff) * i + (b >> 8 & 0xff00ff) * w) & 0xff00ff00;
    rb | ag
}
#[inline(always)]
pub fn chong(d: u32, s: u32) -> u32 {
    let a = s >> 24;
    if a == 255 {
        s
    } else if a == 0 {
        d
    } else {
        s + nhan(d, 255 - a)
    }
}
#[inline(always)]
pub fn goi(p: [u8; 4]) -> u32 {
    u32::from_le_bytes(p)
}
pub fn mu(m: Mau) -> u32 {
    goi(m.pm())
}
fn son(m: Mau, aa: bool) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(m.sk());
    p.anti_alias = aa;
    p
}
fn dung_dai(s: &[(f32, Mau)]) -> Vec<GradientStop> {
    s.iter().map(|(t, m)| GradientStop::new(*t, m.sk())).collect()
}
impl Tam {
    pub fn moi(w: i32, h: i32) -> Tam {
        let (w, h) = (w.max(1), h.max(1));
        Tam { w, h, pm: Pixmap::new(w as u32, h as u32).expect("tấm vẽ"), aa: true }
    }
    pub fn px(&mut self) -> &mut [u32] {
        let b = self.pm.data_mut();
        unsafe { std::slice::from_raw_parts_mut(b.as_mut_ptr() as *mut u32, b.len() / 4) }
    }
    pub fn pxr(&self) -> &[u32] {
        let b = self.pm.data();
        unsafe { std::slice::from_raw_parts(b.as_ptr() as *const u32, b.len() / 4) }
    }
    pub fn xoa(&mut self) {
        self.px().fill(0)
    }
    pub fn do_kin(&mut self, m: Mau) {
        let c = mu(m);
        self.px().fill(c)
    }
    pub fn chep(&mut self, s: &Tam) {
        self.px().copy_from_slice(s.pxr())
    }
    pub fn to(&mut self, d: &D, t: Transform, m: Mau) {
        self.to_l(d, t, m, false)
    }
    pub fn to_l(&mut self, d: &D, t: Transform, m: Mau, chan_le: bool) {
        if m.a <= 0.0 {
            return;
        }
        if let Some(p) = d {
            let aa = self.aa;
            self.pm.fill_path(p, &son(m, aa), if chan_le { FillRule::EvenOdd } else { FillRule::Winding }, t, None);
        }
    }
    pub fn net(&mut self, d: &D, t: Transform, w: f32, m: Mau) {
        self.net_k(d, t, w, m, true)
    }
    /// Viền nét; `tron` là đầu tròn, không thì đầu vuông
    pub fn net_k(&mut self, d: &D, t: Transform, w: f32, m: Mau, tron: bool) {
        if m.a <= 0.0 || w <= 0.0 {
            return;
        }
        let w = if self.aa {
            w
        } else {
            let z = (t.sx * t.sx + t.ky * t.ky).sqrt().max(1e-4);
            w.max(1.45 / z)
        };
        if let Some(p) = d {
            let s = Stroke {
                width: w,
                line_cap: if tron { LineCap::Round } else { LineCap::Butt },
                line_join: if tron { LineJoin::Round } else { LineJoin::Miter },
                ..Default::default()
            };
            let aa = self.aa;
            self.pm.stroke_path(p, &son(m, aa), &s, t, None);
        }
    }
    pub fn net_dut(&mut self, d: &D, t: Transform, w: f32, m: Mau, dut: &[f32], lech: f32) {
        if let Some(p) = d {
            let s = Stroke {
                width: w,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                dash: StrokeDash::new(dut.to_vec(), lech),
                ..Default::default()
            };
            let aa = self.aa;
            self.pm.stroke_path(p, &son(m, aa), &s, t, None);
        }
    }
    pub fn to_doc(&mut self, d: &D, t: Transform, a: (f32, f32), b: (f32, f32), s: &[(f32, Mau)], che: BlendMode) {
        if let (Some(p), Some(sh)) = (
            d,
            LinearGradient::new(
                Point::from_xy(a.0, a.1),
                Point::from_xy(b.0, b.1),
                dung_dai(s),
                SpreadMode::Pad,
                Transform::identity(),
            ),
        ) {
            let q = Paint { shader: sh, anti_alias: self.aa, blend_mode: che, ..Default::default() };
            self.pm.fill_path(p, &q, FillRule::Winding, t, None);
        }
    }
    pub fn to_toa(&mut self, d: &D, t: Transform, c: (f32, f32), r: f32, s: &[(f32, Mau)], che: BlendMode) {
        if let (Some(p), Some(sh)) = (
            d,
            RadialGradient::new(
                Point::from_xy(c.0, c.1),
                0.0,
                Point::from_xy(c.0, c.1),
                r.max(0.01),
                dung_dai(s),
                SpreadMode::Pad,
                Transform::identity(),
            ),
        ) {
            let q = Paint { shader: sh, anti_alias: self.aa, blend_mode: che, ..Default::default() };
            self.pm.fill_path(p, &q, FillRule::Winding, t, None);
        }
    }
    pub fn kin(&self) -> D {
        pcn(0.0, 0.0, self.w as f32, self.h as f32, 0.0)
    }
    pub fn to_che(&mut self, d: &D, t: Transform, m: Mau, che: BlendMode) {
        if let Some(p) = d {
            let mut q = son(m, self.aa);
            q.blend_mode = che;
            self.pm.fill_path(p, &q, FillRule::Winding, t, None);
        }
    }
    /// Đặt một tấm khác lên, có xoay/phóng
    pub fn dat(&mut self, s: &Tam, t: Transform, a: f32) {
        self.dat_che(s, t, a, BlendMode::SourceOver)
    }
    pub fn dat_che(&mut self, s: &Tam, t: Transform, a: f32, che: BlendMode) {
        if a <= 0.002 {
            return;
        }
        if che == BlendMode::SourceOver
            && t.is_translate()
            && (t.tx - t.tx.round()).abs() < 0.02
            && (t.ty - t.ty.round()).abs() < 0.02
        {
            return self.dan(s, t.tx.round() as i32, t.ty.round() as i32, a);
        }
        let q = PixmapPaint {
            opacity: a.min(1.0),
            blend_mode: che,
            quality: if self.aa { FilterQuality::Bilinear } else { FilterQuality::Nearest },
        };
        self.pm.draw_pixmap(0, 0, s.pm.as_ref(), &q, t, None);
    }
    /// Đặt tấm có xoay, phóng, nghiêng; nhanh hơn `dat` nhiều lần vì tự lấy mẫu
    pub fn dat_nhanh(&mut self, s: &Tam, t: Transform, a: f32) {
        self.dat_quet(s, t, a, 1.0)
    }
    /// Như trên nhưng chỉ hiện phần bên trái tới `quet` (0..1), dùng cho chữ và hình lộ dần
    pub fn dat_quet(&mut self, s: &Tam, t: Transform, a: f32, quet: f32) {
        let k = (a.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
        if k == 0 || quet <= 0.0 {
            return;
        }
        if quet >= 1.0
            && t.is_translate()
            && (!self.aa || ((t.tx - t.tx.round()).abs() < 0.02 && (t.ty - t.ty.round()).abs() < 0.02))
        {
            return self.dan(s, t.tx.round() as i32, t.ty.round() as i32, a);
        }
        let Some(n) = t.invert() else { return };
        let (sw, sh) = (s.w as f32, s.h as f32);
        let g = [(0.0, 0.0), (sw, 0.0), (0.0, sh), (sw, sh)]
            .map(|(x, y)| (t.sx * x + t.kx * y + t.tx, t.ky * x + t.sy * y + t.ty));
        let mm = |f: fn(f32, f32) -> f32, i: fn(&(f32, f32)) -> f32, d: f32| g.iter().map(i).fold(d, f);
        let y0 = (mm(f32::min, |p| p.1, f32::MAX).floor().max(0.0)) as i32;
        let y1 = (mm(f32::max, |p| p.1, f32::MIN).ceil().min(self.h as f32)) as i32;
        let bx0 = mm(f32::min, |p| p.0, f32::MAX).floor().max(0.0);
        let bx1 = mm(f32::max, |p| p.0, f32::MIN).ceil().min(self.w as f32);
        if bx1 <= bx0 {
            return;
        }
        let um = if quet >= 1.0 { sw - 1.001 } else { (sw * quet).min(sw - 1.001) };
        let vm = sh - 1.001;
        let (w, isw) = (self.w as usize, s.w as usize);
        let src = s.pxr();
        let muot = self.aa;
        let dst = self.px();
        let (du, dv) = (n.sx, n.ky);
        for y in y0..y1 {
            let fy = y as f32 + 0.5;
            let u0 = n.sx * 0.5 + n.kx * fy + n.tx - 0.5;
            let v0 = n.ky * 0.5 + n.sy * fy + n.ty - 0.5;
            let (mut xa, mut xb) = (bx0, bx1);
            let mut hop = true;
            for (o, d, m) in [(u0, du, um), (v0, dv, vm)] {
                if d.abs() < 1e-7 {
                    if o < 0.0 || o > m {
                        hop = false;
                    }
                } else {
                    let (p, q) = (-o / d, (m - o) / d);
                    xa = xa.max(p.min(q));
                    xb = xb.min(p.max(q));
                }
            }
            if !hop || xb < xa {
                continue;
            }
            let (xa, xb) = (xa.ceil() as i32, xb.floor() as i32 + 1);
            if xb <= xa {
                continue;
            }
            let mut u = ((u0 + du * xa as f32) * 65536.0) as i32;
            let mut v = ((v0 + dv * xa as f32) * 65536.0) as i32;
            let (iu, iv) = ((du * 65536.0) as i32, (dv * 65536.0) as i32);
            for d in &mut dst[y as usize * w + xa as usize..y as usize * w + (xb as usize).min(w)] {
                let (cu, cv) = (u.max(0), v.max(0));
                u = u.wrapping_add(iu);
                v = v.wrapping_add(iv);
                if muot {
                    let p = (cv >> 16) as usize * isw + (cu >> 16) as usize;
                    if p + isw + 1 >= src.len() {
                        continue;
                    }
                    let (a0, a1, b0, b1) = (src[p], src[p + 1], src[p + isw], src[p + isw + 1]);
                    if a0 | a1 | b0 | b1 == 0 {
                        continue;
                    }
                    let (fu, fv) = ((cu >> 8 & 255) as u32, (cv >> 8 & 255) as u32);
                    let c = if a0 == a1 && b0 == b1 && a0 == b0 {
                        a0
                    } else {
                        tron2(tron2(a0, a1, fu), tron2(b0, b1, fu), fv)
                    };
                    *d = chong(*d, if k == 255 { c } else { nhan(c, k) });
                } else {
                    let p = ((cv + 32768) >> 16) as usize * isw + ((cu + 32768) >> 16) as usize;
                    if p >= src.len() {
                        continue;
                    }
                    let c = src[p];
                    if c != 0 {
                        *d = chong(*d, if k == 255 { c } else { nhan(c, k) });
                    }
                }
            }
        }
    }
    /// Dán thẳng theo điểm ảnh, không phóng
    pub fn dan(&mut self, s: &Tam, x: i32, y: i32, a: f32) {
        let k = (a.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
        if k == 0 {
            return;
        }
        let (w, sw) = (self.w, s.w);
        let (x0, x1) = (x.max(0), (x + s.w).min(w));
        if x0 >= x1 {
            return;
        }
        let (y0, y1) = (y.max(0), (y + s.h).min(self.h));
        let src = s.pxr();
        let dst = self.px();
        for j in y0..y1 {
            let d = &mut dst[(j * w + x0) as usize..(j * w + x1) as usize];
            let r = &src[((j - y) * sw + x0 - x) as usize..];
            if k == 255 {
                for (d, s) in d.iter_mut().zip(r) {
                    *d = chong(*d, *s)
                }
            } else {
                for (d, s) in d.iter_mut().zip(r) {
                    if *s != 0 {
                        *d = chong(*d, nhan(*s, k))
                    }
                }
            }
        }
    }
    /// Phủ một đường bằng vân: hàm `f` cho màu (đã nhân độ trong) tại từng điểm
    pub fn phu(&mut self, d: &D, t: Transform, chan_le: bool, f: impl Fn(i32, i32) -> u32) {
        let Some((m, x0, y0)) = self.do_phu(d, t, chan_le) else { return };
        let w = self.w;
        let dst = self.px();
        for j in 0..m.h {
            let r = &m.px[(j * m.w) as usize..((j + 1) * m.w) as usize];
            let o = ((y0 + j) * w + x0) as usize;
            for (i, c) in r.iter().enumerate() {
                if *c == 0 {
                    continue;
                }
                let s = f(x0 + i as i32, y0 + j);
                let s = if *c == 255 { s } else { nhan(s, *c as u32) };
                let p = &mut dst[o + i];
                *p = chong(*p, s);
            }
        }
    }
    /// Độ phủ của một đường, cắt theo khung tấm
    pub fn do_phu(&self, d: &D, t: Transform, chan_le: bool) -> Option<(Mat, i32, i32)> {
        let p = d.as_ref()?;
        let b = p.bounds().transform(t)?;
        let x0 = (b.left().floor() as i32 - 1).max(0);
        let y0 = (b.top().floor() as i32 - 1).max(0);
        let x1 = (b.right().ceil() as i32 + 1).min(self.w);
        let y1 = (b.bottom().ceil() as i32 + 1).min(self.h);
        if x0 >= x1 || y0 >= y1 {
            return None;
        }
        let (w, h) = (x1 - x0, y1 - y0);
        let mut m = Mask::new(w as u32, h as u32)?;
        m.fill_path(
            p,
            if chan_le { FillRule::EvenOdd } else { FillRule::Winding },
            self.aa,
            t.post_translate(-x0 as f32, -y0 as f32),
        );
        Some((Mat { w, h, px: m.take() }, x0, y0))
    }
    /// Xoá phần nằm ngoài đường (cắt theo hình)
    pub fn cat_theo(&mut self, d: &D, t: Transform) {
        let k =
            But::moi().them(&pcn(-9.0, -9.0, self.w as f32 + 18.0, self.h as f32 + 18.0, 0.0)).them(&doi(d, t)).xong();
        if let Some(p) = &k {
            let mut q = son(DEN, self.aa);
            q.blend_mode = BlendMode::DestinationOut;
            self.pm.fill_path(p, &q, FillRule::EvenOdd, Transform::identity(), None);
        }
    }
    /// Lấy độ trong, thu nhỏ `k` lần (để làm bóng cho nhanh)
    pub fn a8(&self, k: i32, le: i32) -> Mat {
        let (w, h) = ((self.w + k - 1) / k + 2 * le, (self.h + k - 1) / k + 2 * le);
        let mut o = vec![0u8; (w * h) as usize];
        let s = self.pxr();
        for j in 0..(self.h + k - 1) / k {
            for i in 0..(self.w + k - 1) / k {
                let (mut t, mut n) = (0u32, 0u32);
                for b in (j * k..((j + 1) * k).min(self.h)).step_by(if k > 2 { 2 } else { 1 }) {
                    for a in (i * k..((i + 1) * k).min(self.w)).step_by(if k > 2 { 2 } else { 1 }) {
                        t += s[(b * self.w + a) as usize] >> 24;
                        n += 1;
                    }
                }
                o[((j + le) * w + i + le) as usize] = (t / n.max(1)) as u8;
            }
        }
        Mat { w, h, px: o }
    }
    /// Bóng đổ hoặc quầng sáng của tấm `s` đặt tại (x, y)
    pub fn bong(&mut self, s: &Tam, x: f32, y: f32, nhoe: f32, m: Mau) {
        self.bong_che(s, x, y, nhoe, m, false)
    }
    pub fn bong_che(&mut self, s: &Tam, x: f32, y: f32, nhoe: f32, m: Mau, cong: bool) {
        if m.a <= 0.003 {
            return;
        }
        let k = if nhoe > 24.0 {
            8
        } else if nhoe > 9.0 {
            4
        } else if nhoe > 3.0 {
            2
        } else {
            1
        };
        let r = nhoe / k as f32;
        let le = (r * 2.0).ceil() as i32 + 1;
        let mut a = s.a8(k, le);
        a.nhoe(r);
        self.dat_mat(&a, x - (le * k) as f32, y - (le * k) as f32, k as f32, m, cong);
    }
    /// Tô một mặt nạ bằng màu, phóng `k` lần
    pub fn dat_mat(&mut self, a: &Mat, x: f32, y: f32, k: f32, m: Mau, cong: bool) {
        let c = mu(m);
        let (w, h) = (self.w, self.h);
        let x0 = (x.floor() as i32).max(0);
        let y0 = (y.floor() as i32).max(0);
        let x1 = ((x + a.w as f32 * k).ceil() as i32).min(w);
        let y1 = ((y + a.h as f32 * k).ceil() as i32).min(h);
        let dst = self.px();
        let (aw, ah) = (a.w, a.h);
        for j in y0..y1 {
            let v = ((j as f32 + 0.5 - y) / k - 0.5).clamp(0.0, (ah - 1) as f32);
            let vi = (v as i32).min(ah - 2).max(0);
            let vf = ((v - vi as f32) * 256.0) as u32;
            let r0 = &a.px[(vi * aw) as usize..];
            let r1 = &a.px[((vi + 1).min(ah - 1) * aw) as usize..];
            for i in x0..x1 {
                let u = ((i as f32 + 0.5 - x) / k - 0.5).clamp(0.0, (aw - 1) as f32);
                let ui = (u as usize).min((aw - 2).max(0) as usize);
                let uf = ((u - ui as f32) * 256.0) as u32;
                let u2 = (ui + 1).min(aw as usize - 1);
                let t = r0[ui] as u32 * (256 - uf) + r0[u2] as u32 * uf;
                let b = r1[ui] as u32 * (256 - uf) + r1[u2] as u32 * uf;
                let q = (t * (256 - vf) + b * vf) >> 16;
                if q == 0 {
                    continue;
                }
                let p = &mut dst[(j * w + i) as usize];
                let s = nhan(c, q);
                *p = if cong { cong_sang(*p, s) } else { chong(*p, s) };
            }
        }
    }
    /// Phủ màu lên phần đã có hình (giữ nguyên biên)
    pub fn phu_len(&mut self, a: (f32, f32), b: (f32, f32), s: &[(f32, Mau)]) {
        let k = self.kin();
        self.to_doc(&k, Transform::identity(), a, b, s, BlendMode::SourceAtop)
    }
    /// Nhân cả tấm với vân xám (giấy, vải)
    pub fn van_nhan(&mut self, v: &Van, ti: f32, manh: f32, dx: i32, dy: i32) {
        let k = (manh.clamp(0.0, 1.0) * 256.0) as u32;
        let bx = (65536.0 / ti.max(0.05)) as u32;
        let (w, h) = (self.w, self.h);
        let n = v.n as u32 - 1;
        let dst = self.px();
        for j in 0..h {
            let r = (((j as u32).wrapping_mul(bx) >> 16).wrapping_add(dy as u32) & n) * v.n as u32;
            let mut u = (dx as u32) << 16;
            for p in &mut dst[(j * w) as usize..((j + 1) * w) as usize] {
                if *p >> 24 != 0 {
                    let g = v.px[(r + (u >> 16 & n)) as usize] as u32;
                    let g = 255 - ((255 - g) * k >> 8);
                    let a = *p & 0xff000000;
                    *p = (nhan(*p, g) & 0xffffff) | a;
                }
                u = u.wrapping_add(bx);
            }
        }
    }
    /// Khoét độ trong theo vân (phấn, mực khô)
    pub fn van_khoet(&mut self, v: &Van, ti: f32, manh: f32, dx: i32, dy: i32) {
        let k = (manh.clamp(0.0, 1.0) * 256.0) as u32;
        let bx = (65536.0 / ti.max(0.05)) as u32;
        let (w, h) = (self.w, self.h);
        let n = v.n as u32 - 1;
        let dst = self.px();
        for j in 0..h {
            let r = (((j as u32).wrapping_mul(bx) >> 16).wrapping_add(dy as u32) & n) * v.n as u32;
            let mut u = (dx as u32) << 16;
            for p in &mut dst[(j * w) as usize..((j + 1) * w) as usize] {
                if *p != 0 {
                    let g = 255 - ((v.px[(r + (u >> 16 & n)) as usize] as u32) * k >> 8);
                    *p = nhan(*p, g);
                }
                u = u.wrapping_add(bx);
            }
        }
    }
    /// Hạt nhiễu phim
    pub fn hat(&mut self, manh: f32, pha: u32) {
        let v = van(TenVan::Xam);
        let k = (manh * 256.0) as i32;
        let (w, h) = (self.w, self.h);
        let dst = self.px();
        let (dx, dy) = ((pha.wrapping_mul(97)) as usize, (pha.wrapping_mul(57)) as usize);
        for j in 0..h as usize {
            let r = ((j + dy) & 255) * 256;
            for (i, p) in dst[j * w as usize..(j + 1) * w as usize].iter_mut().enumerate() {
                let g = ((v.px[r + ((i + dx) & 255)] as i32 - 128) * k) >> 8;
                let b = p.to_le_bytes();
                let c = |x: u8| (x as i32 + g).clamp(0, b[3] as i32) as u8;
                *p = u32::from_le_bytes([c(b[0]), c(b[1]), c(b[2]), b[3]]);
            }
        }
    }
    /// Nhân đôi mỗi điểm ảnh
    pub fn doi2(&self) -> Tam {
        let mut o = Tam::moi(self.w * 2, self.h * 2);
        o.aa = self.aa;
        let w = self.w as usize;
        let s = self.pxr();
        let d = o.px();
        for y in 0..self.h as usize {
            let r = &s[y * w..(y + 1) * w];
            let (a, b) = d[y * 4 * w..(y + 1) * 4 * w].split_at_mut(2 * w);
            for (x, c) in r.iter().enumerate() {
                a[2 * x] = *c;
                a[2 * x + 1] = *c;
            }
            b.copy_from_slice(a);
        }
        o
    }
    /// Dán một tấm nửa cỡ, mỗi điểm thành ô 2 × 2
    pub fn dan2(&mut self, s: &Tam) {
        let (w, sw) = (self.w as usize, s.w as usize);
        let h = self.h as usize;
        let r = s.pxr();
        let d = self.px();
        for y in 0..h {
            let r = &r[(y / 2) * sw..(y / 2 + 1) * sw];
            for (x, o) in d[y * w..(y + 1) * w].iter_mut().enumerate() {
                let c = r[x / 2];
                if c != 0 {
                    *o = chong(*o, c);
                }
            }
        }
    }
    pub fn mep_toi(&mut self, m: Mau, tu: f32, den: f32) {
        let (w, h) = (self.w as f32, self.h as f32);
        let k = self.kin();
        let r = (w * w + h * h).sqrt() / 2.0;
        self.to_toa(
            &k,
            Transform::identity(),
            (w / 2.0, h * 0.48),
            r,
            &[(0.0, m.mo(0.0)), (tu, m.mo(0.0)), (1.0, Mau { a: den, ..m })],
            BlendMode::SourceOver,
        )
    }
    pub fn thu(&self, w: i32, h: i32) -> Tam {
        let mut o = Tam::moi(w, h);
        let s = self.pxr();
        let (fx, fy) = (self.w as f32 / w as f32, self.h as f32 / h as f32);
        let d = o.px();
        for j in 0..h {
            let (b0, b1) = ((j as f32 * fy) as i32, (((j + 1) as f32 * fy).ceil() as i32).min(self.h));
            for i in 0..w {
                let (a0, a1) = ((i as f32 * fx) as i32, (((i + 1) as f32 * fx).ceil() as i32).min(self.w));
                let mut t = [0u32; 4];
                let mut n = 0;
                for b in b0..b1 {
                    for a in a0..a1 {
                        let c = s[(b * self.w + a) as usize].to_le_bytes();
                        for q in 0..4 {
                            t[q] += c[q] as u32
                        }
                        n += 1;
                    }
                }
                let n = n.max(1);
                d[(j * w + i) as usize] =
                    u32::from_le_bytes([(t[0] / n) as u8, (t[1] / n) as u8, (t[2] / n) as u8, (t[3] / n) as u8]);
            }
        }
        o
    }
}
#[inline(always)]
pub fn cong_sang(d: u32, s: u32) -> u32 {
    let (a, b) = (d.to_le_bytes(), s.to_le_bytes());
    u32::from_le_bytes([
        a[0].saturating_add(b[0]),
        a[1].saturating_add(b[1]),
        a[2].saturating_add(b[2]),
        a[3].saturating_add(b[3]),
    ])
}
impl Mat {
    /// Làm nhoè gần giống Gauss bằng ba lượt trung bình
    pub fn nhoe(&mut self, r: f32) {
        if r < 0.5 {
            return;
        }
        let k = ((r * 0.88).round() as i32).max(1);
        let mut t = vec![0u8; self.px.len()];
        for _ in 0..3 {
            luot(&self.px, &mut t, self.w as usize, self.h as usize, k as usize);
            doc_luot(&t, &mut self.px, self.w as usize, self.h as usize, k as usize);
        }
    }
}
fn luot(s: &[u8], d: &mut [u8], w: usize, h: usize, k: usize) {
    let n = (2 * k + 1) as u32;
    for j in 0..h {
        let r = &s[j * w..(j + 1) * w];
        let o = &mut d[j * w..(j + 1) * w];
        let mut t: u32 = (0..=k).map(|i| *r.get(i).unwrap_or(&0) as u32).sum();
        for i in 0..w {
            o[i] = (t / n) as u8;
            if i + k + 1 < w {
                t += r[i + k + 1] as u32;
            }
            if i >= k {
                t -= r[i - k] as u32;
            }
        }
    }
}
fn doc_luot(s: &[u8], d: &mut [u8], w: usize, h: usize, k: usize) {
    let n = (2 * k + 1) as u32;
    let mut t = vec![0u32; w];
    for j in 0..=k.min(h - 1) {
        for i in 0..w {
            t[i] += s[j * w + i] as u32
        }
    }
    for j in 0..h {
        for i in 0..w {
            d[j * w + i] = (t[i] / n) as u8;
        }
        if j + k + 1 < h {
            for i in 0..w {
                t[i] += s[(j + k + 1) * w + i] as u32
            }
        }
        if j >= k {
            for i in 0..w {
                t[i] -= s[(j - k) * w + i] as u32
            }
        }
    }
}

// ---- vân ----
pub struct Van {
    pub n: usize,
    pub px: Vec<u8>,
}
#[derive(Clone, Copy)]
pub enum TenVan {
    Xam,
    Giay,
    Loang,
    Phan,
    Gach1,
    Gach2,
    Gach3,
    Chi,
    Vai,
}
fn mem(n: usize, tang: &[(usize, f32)], hat: i32) -> Vec<f32> {
    let mut a = vec![0f32; n * n];
    let mut t = 0.0;
    for &(f, w) in tang {
        t += w;
        let g: Vec<f32> = (0..f * f).map(|i| bam(i as i32, hat + f as i32)).collect();
        for y in 0..n {
            let v = y as f32 / n as f32 * f as f32;
            let j = v as usize;
            let q = v - j as f32;
            let q = q * q * (3.0 - 2.0 * q);
            let j2 = (j + 1) % f;
            for x in 0..n {
                let u = x as f32 / n as f32 * f as f32;
                let i = u as usize;
                let p = u - i as f32;
                let p = p * p * (3.0 - 2.0 * p);
                let i2 = (i + 1) % f;
                a[y * n + x] +=
                    w * lerp(lerp(g[j * f + i], g[j * f + i2], p), lerp(g[j2 * f + i], g[j2 * f + i2], p), q);
            }
        }
    }
    a.iter_mut().for_each(|v| *v /= t);
    a
}
fn u8k(v: f32) -> u8 {
    v.clamp(0.0, 255.0) as u8
}
/// Vân gạch chéo như vẽ bút sắt: các nét gần song song, dày mỏng không đều
fn gach(n: usize, cach: f32, day: f32, goc: &[f32], hat: u32) -> Vec<u8> {
    let mut t = Tam::moi(n as i32, n as i32);
    let mut r = Hat::moi(hat);
    let nf = n as f32;
    for &g in goc {
        let (s, c) = g.sin_cos();
        let m = (nf * 2.0 / cach) as i32;
        for i in -m..m {
            let mut x = -nf + r.khoang(-30.0, 30.0);
            while x < nf * 2.0 {
                let l = r.khoang(40.0, 120.0);
                let y = i as f32 * cach + r.khoang(-1.0, 1.0) * cach * 0.22;
                let k = r.khoang(-2.0, 2.0);
                let p = |a: f32, b: f32| (a * c - b * s, a * s + b * c);
                let (a, b, q) = (p(x, y), p(x + l * 0.5, y + k), p(x + l, y + r.khoang(-1.5, 1.5)));
                for ox in [-nf, 0.0, nf] {
                    for oy in [-nf, 0.0, nf] {
                        let d = But::moi().m(a.0 + ox, a.1 + oy).q(b.0 + ox, b.1 + oy, q.0 + ox, q.1 + oy).xong();
                        if let Some(b) = d.as_ref().map(|p| p.bounds()) {
                            if b.right() < 0.0 || b.left() > nf || b.bottom() < 0.0 || b.top() > nf {
                                continue;
                            }
                        }
                        t.net(&d, Transform::identity(), day * r.khoang(0.7, 1.25), DEN.mo(r.khoang(0.6, 1.0)));
                    }
                }
                x += l + r.khoang(6.0, 18.0);
            }
        }
    }
    t.pxr().iter().map(|p| (p >> 24) as u8).collect()
}
pub fn van(t: TenVan) -> &'static Van {
    static K: [OnceLock<Van>; 9] = [const { OnceLock::new() }; 9];
    K[t as usize].get_or_init(|| match t {
        TenVan::Xam => {
            let mut r = Hat::moi(11);
            Van { n: 256, px: (0..65536).map(|_| u8k(128.0 + (r.so() + r.so() - 1.0) * 128.0)).collect() }
        }
        TenVan::Giay => {
            let n = 512;
            let a = mem(n, &[(4, 1.0), (16, 0.7), (64, 0.5), (256, 0.9)], 3);
            let mut r = Hat::moi(5);
            Van { n, px: a.iter().map(|v| u8k(238.0 + (v - 0.5) * 46.0 + (r.so() - 0.5) * 10.0)).collect() }
        }
        TenVan::Loang => {
            let n = 512;
            let a = mem(n, &[(5, 1.4), (13, 1.0), (40, 0.5), (170, 0.35)], 17);
            Van { n, px: a.iter().map(|v| u8k(kep((v - 0.3) / 0.42) * 255.0)).collect() }
        }
        TenVan::Phan => {
            let n = 512;
            let a = mem(n, &[(60, 0.5), (128, 1.0), (256, 1.1)], 29);
            let mut r = Hat::moi(8);
            Van {
                n,
                px: a
                    .iter()
                    .map(|v| {
                        let v = v * 0.75 + r.so() * 0.25;
                        u8k(kep((v - 0.4) / 0.2) * 255.0)
                    })
                    .collect(),
            }
        }
        TenVan::Gach1 => Van { n: 512, px: gach(512, 17.0, 2.0, &[-0.78], 3) },
        TenVan::Gach2 => Van { n: 512, px: gach(512, 12.0, 2.2, &[-0.78], 9) },
        TenVan::Gach3 => Van { n: 512, px: gach(512, 12.5, 2.2, &[-0.78, 0.62], 21) },
        TenVan::Chi => {
            let g = gach(512, 6.5, 4.4, &[-0.95], 33);
            let mut r = Hat::moi(4);
            let a = mem(512, &[(128, 1.0), (256, 1.0)], 44);
            Van {
                n: 512,
                px: g.iter().zip(a).map(|(g, a)| u8k(*g as f32 * (0.35 + a * 1.1) * (0.75 + r.so() * 0.35))).collect(),
            }
        }
        TenVan::Vai => {
            let n = 256;
            Van {
                n,
                px: (0..n * n)
                    .map(|i| {
                        let (x, y) = (i % n, i / n);
                        u8k(236.0 + ((x % 4 < 2) ^ (y % 4 < 2)) as i32 as f32 * 12.0 + (bam(i as i32, 2) - 0.5) * 10.0)
                    })
                    .collect(),
            }
        }
    })
}
/// Đọc vân tại điểm ảnh, theo tỉ lệ `u` để bản xem nhỏ và bản xuất lớn giống nhau
#[inline(always)]
pub fn dv(v: &Van, x: i32, y: i32, bx: u32, dx: u32, dy: u32) -> u32 {
    let n = v.n as u32 - 1;
    let a = ((x as u32).wrapping_mul(bx) >> 16).wrapping_add(dx) & n;
    let b = ((y as u32).wrapping_mul(bx) >> 16).wrapping_add(dy) & n;
    v.px[(b * v.n as u32 + a) as usize] as u32
}

// ---- lớp nền có máy quay ----
/// Một lớp nền lớn, ghi sẵn hàng nào trống và hàng nào kín để ghép nhanh
pub struct Lop {
    pub t: Tam,
    hang: Vec<(i32, i32, bool)>,
}
impl Lop {
    pub fn moi(t: Tam) -> Lop {
        let w = t.w as usize;
        let hang = t
            .pxr()
            .chunks(w)
            .map(|r| {
                let a = r.iter().position(|p| *p >> 24 != 0);
                match a {
                    None => (0, 0, false),
                    Some(a) => {
                        let b = w - r.iter().rev().position(|p| *p >> 24 != 0).unwrap();
                        (a as i32, b as i32, a == 0 && b == w && r.iter().all(|p| *p >> 24 == 255))
                    }
                }
            })
            .collect();
        Lop { t, hang }
    }
    pub fn kin_hang(&self, y: f32) -> bool {
        let y0 = y.floor() as i32;
        let f = |y: i32| y >= 0 && y < self.t.h && self.hang[y as usize].2;
        f(y0) && f(y0 + 1)
    }
}
/// Ghép các lớp nền theo máy quay: mỗi lớp có độ phóng `z` quanh tâm (cx, cy) và dời (dx, dy). Lớp gần đẩy mạnh hơn lớp xa.
pub fn ghep(d: &mut Tam, lop: &[(&Lop, f32, f32, f32)], cx: f32, cy: f32) {
    let (w, h) = (d.w as usize, d.h);
    let dst = d.px();
    let mut hang: Vec<u32> = vec![0; w * 2 * lop.len().max(1)];
    let mut nho = vec![(-9i32, -9i32); lop.len()];
    let xm: Vec<Vec<(u32, u32)>> = lop
        .iter()
        .map(|(l, z, dx, _)| {
            let sw = l.t.w;
            let ox = (sw - w as i32) as f32 / 2.0;
            (0..w)
                .map(|x| {
                    let s = (x as f32 + 0.5 - cx) / z + cx - dx + ox - 0.5;
                    let s = s.clamp(0.0, (sw - 1) as f32 - 0.001);
                    let i = s as u32;
                    (i, ((s - i as f32) * 256.0) as u32)
                })
                .collect()
        })
        .collect();
    for y in 0..h {
        let sy: Vec<f32> = lop
            .iter()
            .map(|(l, z, _, dy)| {
                let oy = (l.t.h - h) as f32 / 2.0;
                ((y as f32 + 0.5 - cy) / z + cy - dy + oy - 0.5).clamp(0.0, (l.t.h - 1) as f32 - 0.001)
            })
            .collect();
        let dau = (0..lop.len()).rev().find(|&i| lop[i].0.kin_hang(sy[i])).unwrap_or(0);
        let o = &mut dst[y as usize * w..(y as usize + 1) * w];
        for i in dau..lop.len() {
            let l = lop[i].0;
            let y0 = sy[i] as i32;
            let f = ((sy[i] - y0 as f32) * 256.0) as u32;
            let trong = |y: i32| {
                let h = l.hang[y.min(l.t.h - 1) as usize];
                h.0 >= h.1
            };
            if i > dau && trong(y0) && trong(y0 + 1) {
                continue;
            }
            let sw = l.t.w as usize;
            let src = l.t.pxr();
            for b in 0..2i32 {
                let yy = (y0 + b).min(l.t.h - 1);
                let cho = (yy & 1) as usize;
                let co = if cho == 0 { nho[i].0 } else { nho[i].1 };
                if co == yy {
                    continue;
                }
                if cho == 0 {
                    nho[i].0 = yy
                } else {
                    nho[i].1 = yy
                }
                let r = &src[yy as usize * sw..(yy as usize + 1) * sw];
                let q = &mut hang[(i * 2 + cho) * w..(i * 2 + cho + 1) * w];
                for (q, (a, f)) in q.iter_mut().zip(&xm[i]) {
                    let a = *a as usize;
                    *q = tron2(r[a], r[a + 1], *f);
                }
            }
            let ya = (y0 & 1) as usize;
            let yb = ((y0 + 1).min(l.t.h - 1) & 1) as usize;
            let (ra, rb) =
                (&hang[(i * 2 + ya) * w..(i * 2 + ya + 1) * w], &hang[(i * 2 + yb) * w..(i * 2 + yb + 1) * w]);
            if i == dau {
                for ((o, a), b) in o.iter_mut().zip(ra).zip(rb) {
                    *o = tron2(*a, *b, f)
                }
            } else {
                for ((o, a), b) in o.iter_mut().zip(ra).zip(rb) {
                    let s = tron2(*a, *b, f);
                    *o = chong(*o, s)
                }
            }
        }
    }
}
