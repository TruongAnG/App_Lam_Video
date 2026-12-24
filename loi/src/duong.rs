//! Đường nét: dựng hình cơ bản, làm nét run tay, cắt nét để vẽ dần.
use crate::nhip::*;
pub use tiny_skia::{Path, Transform};
use tiny_skia::{PathBuilder, PathSegment, Point, Rect};
/// Một đường có thể rỗng; hàm vẽ tự bỏ qua đường rỗng.
pub type D = Option<Path>;
pub struct But {
    b: PathBuilder,
    co: bool,
}
impl Default for But {
    fn default() -> Self {
        Self::moi()
    }
}
impl But {
    pub fn moi() -> But {
        But { b: PathBuilder::new(), co: false }
    }
    pub fn m(mut self, x: f32, y: f32) -> Self {
        self.b.move_to(x, y);
        self.co = true;
        self
    }
    pub fn l(mut self, x: f32, y: f32) -> Self {
        if self.co {
            self.b.line_to(x, y)
        } else {
            self.b.move_to(x, y);
            self.co = true
        }
        self
    }
    pub fn q(mut self, a: f32, b: f32, x: f32, y: f32) -> Self {
        self.b.quad_to(a, b, x, y);
        self
    }
    pub fn c(mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) -> Self {
        self.b.cubic_to(a, b, c, d, x, y);
        self
    }
    pub fn z(mut self) -> Self {
        self.b.close();
        self
    }
    /// Cung elip từ góc a0 tới a1 (cùng chiều canvas), nối tiếp nét đang có nếu có
    pub fn cung(mut self, cx: f32, cy: f32, rx: f32, ry: f32, a0: f32, a1: f32, xoay: f32) -> Self {
        let n = (((a1 - a0).abs() / (PI / 2.0)).ceil() as usize).max(1);
        let d = (a1 - a0) / n as f32;
        let k = 4.0 / 3.0 * (d / 4.0).tan();
        let (s, c) = xoay.sin_cos();
        let p = |x: f32, y: f32| (cx + x * rx * c - y * ry * s, cy + x * rx * s + y * ry * c);
        for i in 0..n {
            let a = a0 + d * i as f32;
            let b = a + d;
            let (sa, ca) = a.sin_cos();
            let (sb, cb) = b.sin_cos();
            let p0 = p(ca, sa);
            if i == 0 {
                self = self.l(p0.0, p0.1);
            }
            let (x1, y1) = p(ca - k * sa, sa + k * ca);
            let (x2, y2) = p(cb + k * sb, sb - k * cb);
            let (x3, y3) = p(cb, sb);
            self.b.cubic_to(x1, y1, x2, y2, x3, y3);
        }
        self
    }
    pub fn them(mut self, d: &D) -> Self {
        if let Some(p) = d {
            self.b.push_path(p);
            self.co = true
        }
        self
    }
    pub fn xong(self) -> D {
        self.b.finish()
    }
}
pub fn pcn(x: f32, y: f32, w: f32, h: f32, r: f32) -> D {
    pcn4(x, y, w, h, [r; 4])
}
/// Hình chữ nhật bo từng góc: trên trái, trên phải, dưới phải, dưới trái
pub fn pcn4(x: f32, y: f32, w: f32, h: f32, r: [f32; 4]) -> D {
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    if r.iter().all(|v| *v <= 0.0) {
        return Some(PathBuilder::from_rect(Rect::from_xywh(x, y, w, h)?));
    }
    let g = (w.min(h)) / 2.0;
    let [a, b, c, d] = r.map(|v| v.clamp(0.0, g));
    let k = 0.5523;
    let (x2, y2) = (x + w, y + h);
    But::moi()
        .m(x + a, y)
        .l(x2 - b, y)
        .c(x2 - b + b * k, y, x2, y + b - b * k, x2, y + b)
        .l(x2, y2 - c)
        .c(x2, y2 - c + c * k, x2 - c + c * k, y2, x2 - c, y2)
        .l(x + d, y2)
        .c(x + d - d * k, y2, x, y2 - d + d * k, x, y2 - d)
        .l(x, y + a)
        .c(x, y + a - a * k, x + a - a * k, y, x + a, y)
        .z()
        .xong()
}
pub fn pbau(x: f32, y: f32, a: f32, b: f32) -> D {
    But::moi().cung(x, y, a.max(0.001), b.max(0.001), 0.0, TAU, 0.0).z().xong()
}
pub fn pbauq(x: f32, y: f32, a: f32, b: f32, q: f32) -> D {
    But::moi().cung(x, y, a.max(0.001), b.max(0.001), 0.0, TAU, q).z().xong()
}
pub fn pvong(x: f32, y: f32, r: f32) -> D {
    pbau(x, y, r, r)
}
pub fn pdg(p: &[(f32, f32)]) -> D {
    let mut b = But::moi();
    for &(x, y) in p {
        b = b.l(x, y);
    }
    b.z().xong()
}
pub fn pgap(p: &[(f32, f32)]) -> D {
    let mut b = But::moi();
    for &(x, y) in p {
        b = b.l(x, y);
    }
    b.xong()
}
/// Đường cong mềm đi qua các điểm
pub fn pmem(p: &[(f32, f32)], kin: bool) -> D {
    pmem_b(p, kin).xong()
}
pub fn pmem_b(p: &[(f32, f32)], kin: bool) -> But {
    let n = p.len() as i32;
    let g = |i: i32| if kin { p[((i + n) % n) as usize] } else { p[i.clamp(0, n - 1) as usize] };
    let mut b = But::moi().m(p[0].0, p[0].1);
    for i in 0..(if kin { n } else { n - 1 }) {
        let (a, q, c, d) = (g(i - 1), g(i), g(i + 1), g(i + 2));
        b = b.c(
            q.0 + (c.0 - a.0) / 6.0,
            q.1 + (c.1 - a.1) / 6.0,
            c.0 - (d.0 - q.0) / 6.0,
            c.1 - (d.1 - q.1) / 6.0,
            c.0,
            c.1,
        );
    }
    if kin {
        b = b.z();
    }
    b
}
pub fn gop(a: &[D]) -> D {
    let mut b = But::moi();
    for d in a {
        b = b.them(d);
    }
    b.xong()
}
pub fn psao(x: f32, y: f32, r1: f32, r2: f32, n: usize, q: f32) -> D {
    let p: Vec<_> = (0..n * 2)
        .map(|i| {
            let a = q - PI / 2.0 + i as f32 * PI / n as f32;
            let r = if i % 2 == 0 { r1 } else { r2 };
            (x + a.cos() * r, y + a.sin() * r)
        })
        .collect();
    pdg(&p)
}
pub fn ptim(x: f32, y: f32, r: f32) -> D {
    But::moi()
        .m(x, y + r)
        .c(x - r * 1.7, y - r * 0.2, x - r * 0.8, y - r * 1.35, x, y - r * 0.45)
        .c(x + r * 0.8, y - r * 1.35, x + r * 1.7, y - r * 0.2, x, y + r)
        .z()
        .xong()
}
/// Mũi tên thẳng
pub fn pten(a: (f32, f32), b: (f32, f32), w: f32) -> D {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l = dx.hypot(dy).max(0.01);
    let (ux, uy) = (dx / l, dy / l);
    let k = w * 3.2;
    let (mx, my) = (b.0 - ux * k, b.1 - uy * k);
    let p = |x: f32, y: f32, s: f32| (x - uy * s, y + ux * s);
    pdg(&[
        p(a.0, a.1, w * 0.5),
        p(mx, my, w * 0.5),
        p(mx, my, w * 1.6),
        b,
        p(mx, my, -w * 1.6),
        p(mx, my, -w * 0.5),
        p(a.0, a.1, -w * 0.5),
    ])
}
pub fn doi(d: &D, t: Transform) -> D {
    d.as_ref().and_then(|p| p.clone().transform(t))
}
/// Chia đường thành các chuỗi điểm cách nhau chừng `buoc`
pub fn phang(p: &Path, buoc: f32) -> Vec<(Vec<Point>, bool)> {
    let mut o: Vec<(Vec<Point>, bool)> = vec![];
    let mut c = Point::zero();
    let mut dau = Point::zero();
    let chia = |v: &mut Vec<Point>, a: Point, b: Point| {
        let n = ((a.distance(b) / buoc).ceil() as usize).clamp(1, 400);
        for i in 1..=n {
            let t = i as f32 / n as f32;
            v.push(Point::from_xy(lerp(a.x, b.x, t), lerp(a.y, b.y, t)));
        }
    };
    for s in p.segments() {
        match s {
            PathSegment::MoveTo(q) => {
                o.push((vec![q], false));
                c = q;
                dau = q;
            }
            PathSegment::LineTo(q) => {
                if let Some(l) = o.last_mut() {
                    chia(&mut l.0, c, q);
                }
                c = q;
            }
            PathSegment::QuadTo(a, q) => {
                let d = c.distance(a) + a.distance(q);
                let n = ((d / buoc).ceil() as usize).clamp(2, 200);
                if let Some(l) = o.last_mut() {
                    for i in 1..=n {
                        let t = i as f32 / n as f32;
                        let u = 1.0 - t;
                        l.0.push(Point::from_xy(
                            u * u * c.x + 2.0 * u * t * a.x + t * t * q.x,
                            u * u * c.y + 2.0 * u * t * a.y + t * t * q.y,
                        ));
                    }
                }
                c = q;
            }
            PathSegment::CubicTo(a, b, q) => {
                let d = c.distance(a) + a.distance(b) + b.distance(q);
                let n = ((d / buoc).ceil() as usize).clamp(3, 300);
                if let Some(l) = o.last_mut() {
                    for i in 1..=n {
                        let t = i as f32 / n as f32;
                        let u = 1.0 - t;
                        let (w0, w1, w2, w3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                        l.0.push(Point::from_xy(
                            w0 * c.x + w1 * a.x + w2 * b.x + w3 * q.x,
                            w0 * c.y + w1 * a.y + w2 * b.y + w3 * q.y,
                        ));
                    }
                }
                c = q;
            }
            PathSegment::Close => {
                if let Some(l) = o.last_mut() {
                    chia(&mut l.0, c, dau);
                    l.1 = true;
                }
                c = dau;
            }
        }
    }
    o
}
fn dung(v: Vec<(Vec<Point>, bool)>) -> D {
    let mut b = PathBuilder::new();
    for (p, k) in v {
        if p.len() < 2 {
            continue;
        }
        b.move_to(p[0].x, p[0].y);
        for q in &p[1..] {
            b.line_to(q.x, q.y);
        }
        if k {
            b.close();
        }
    }
    b.finish()
}
/// Làm nét run như vẽ tay: `bien` là độ lệch, `hat` đổi thì nét đổi
pub fn run(p: &Path, bien: f32, buoc: f32, hat: u32) -> D {
    if bien <= 0.0 {
        return Some(p.clone());
    }
    let mut v = phang(p, buoc);
    for (i, (q, kin)) in v.iter_mut().enumerate() {
        let s = hat.wrapping_add(i as u32 * 7919) as i32;
        let f: Vec<f32> = (0..8).map(|k| bam(k, s) * TAU).collect();
        let mut l = 0.0;
        let n = q.len();
        let goc = q.clone();
        for j in 0..n {
            if j > 0 {
                l += goc[j].distance(goc[j - 1]);
            }
            let a = l / buoc;
            let w = |p: f32, r: f32, z: f32| {
                (a * 0.23 + p).sin() * 0.5 + (a * 0.61 + r).sin() * 0.33 + (a * 1.37 + z).sin() * 0.2
            };
            q[j].x += bien * w(f[0], f[1], f[2]);
            q[j].y += bien * w(f[3], f[4], f[5]);
        }
        if *kin && n > 1 {
            let d = q[0];
            q[n - 1] = d;
        }
    }
    dung(v)
}
/// Chỉ giữ phần đầu của nét, để vẽ dần
pub fn cat(p: &Path, t: f32) -> D {
    if t >= 1.0 {
        return Some(p.clone());
    }
    if t <= 0.0 {
        return None;
    }
    let v = phang(p, 9.0);
    let dai: Vec<f32> = v.iter().map(|(q, _)| q.windows(2).map(|w| w[0].distance(w[1])).sum()).collect();
    let mut con = dai.iter().sum::<f32>() * t;
    let mut o = vec![];
    for (i, (q, k)) in v.into_iter().enumerate() {
        if con <= 0.0 {
            break;
        }
        if dai[i] <= con {
            con -= dai[i];
            o.push((q, k));
            continue;
        }
        let mut r = vec![q[0]];
        for w in q.windows(2) {
            let d = w[0].distance(w[1]);
            if d >= con {
                let t = if d > 0.0 { con / d } else { 0.0 };
                r.push(Point::from_xy(lerp(w[0].x, w[1].x, t), lerp(w[0].y, w[1].y, t)));
                con = 0.0;
                break;
            }
            con -= d;
            r.push(w[1]);
        }
        o.push((r, false));
    }
    dung(o)
}
pub fn khung(d: &D) -> (f32, f32, f32, f32) {
    d.as_ref()
        .map(|p| {
            let b = p.bounds();
            (b.left(), b.top(), b.right(), b.bottom())
        })
        .unwrap_or((0.0, 0.0, 0.0, 0.0))
}
