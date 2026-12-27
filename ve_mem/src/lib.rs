//! Vẽ giao diện egui thẳng trên bộ xử lý, cho máy không có card đồ hoạ (máy ảo, máy điều khiển từ xa).
//!
//! Windows có sẵn một bộ vẽ giả làm card đồ hoạ, nhưng nó mất tới nửa giây cho một khung hình của app.
//! Giao diện chỉ gồm chữ, hình khối và ảnh phẳng, nên vẽ thẳng nhanh hơn hẳn. Lần nào cũng so với lần
//! trước và chỉ vẽ lại những chỗ vừa đổi.
//!
//! Cách pha màu giống bộ vẽ bằng card của egui: màu đã nhân sẵn độ trong, pha ngay trên số màu 0–255.

mod hien;

use epaint::{
    textures::{TextureFilter, TextureWrapMode},
    ClippedPrimitive, Color32, ColorImage, ImageData, ImageDelta, Mesh, Primitive, Rect, TextureId,
    Vertex,
};
use std::{collections::HashMap, sync::Mutex};

pub use hien::{duoc, Hien};

/// Cạnh dài nhất của một tấm ảnh nền (chữ, hình) mà bộ vẽ này nhận.
pub const CANH_LON_NHAT: usize = 8192;

const TRANG: u32 = 0xffff_ffff;

/// Một ô vuông trên màn, tính bằng điểm ảnh; `x1`, `y1` nằm ngoài ô.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct O {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
}

impl O {
    const RONG: Self = Self { x0: i32::MAX, y0: i32::MAX, x1: i32::MIN, y1: i32::MIN };

    pub fn cua(rong: usize, cao: usize) -> Self {
        Self { x0: 0, y0: 0, x1: rong as i32, y1: cao as i32 }
    }

    pub fn rong(self) -> i32 {
        self.x1.saturating_sub(self.x0)
    }

    pub fn cao(self) -> i32 {
        self.y1.saturating_sub(self.y0)
    }

    /// Không chứa điểm nào.
    pub fn trong(self) -> bool {
        self.x0 >= self.x1 || self.y0 >= self.y1
    }

    pub fn cat(self, b: Self) -> Self {
        Self {
            x0: self.x0.max(b.x0),
            y0: self.y0.max(b.y0),
            x1: self.x1.min(b.x1),
            y1: self.y1.min(b.y1),
        }
    }

    pub fn gop(self, b: Self) -> Self {
        Self {
            x0: self.x0.min(b.x0),
            y0: self.y0.min(b.y0),
            x1: self.x1.max(b.x1),
            y1: self.y1.max(b.y1),
        }
    }

    fn dien_tich(self) -> i64 {
        if self.trong() {
            0
        } else {
            i64::from(self.rong()) * i64::from(self.cao())
        }
    }

    /// Khung cắt của egui (đơn vị của giao diện) đổi ra điểm ảnh, làm tròn như bộ vẽ bằng card.
    fn khung(r: &Rect, ppp: f32, man: Self) -> Self {
        Self {
            x0: (r.min.x * ppp).round() as i32,
            y0: (r.min.y * ppp).round() as i32,
            x1: (r.max.x * ppp).round() as i32,
            y1: (r.max.y * ppp).round() as i32,
        }
        .cat(man)
    }
}

/// Một tấm ảnh nền: bảng chữ của egui, hình thu nhỏ, khung phim.
struct Tam {
    rong: usize,
    cao: usize,
    /// Theo đúng thứ tự của màn: `0xAARRGGBB`, đã nhân sẵn độ trong.
    diem: Vec<u32>,
    gan: bool,
    lap: TextureWrapMode,
    /// Bốn số của mọi điểm đều bằng nhau, như bảng chữ.
    xam: bool,
    /// Đổi mỗi khi nội dung đổi.
    lan: u64,
}

impl Tam {
    #[inline(always)]
    fn vi_tri(&self, i: i32, n: usize) -> usize {
        let n = n as i32;
        (match self.lap {
            TextureWrapMode::ClampToEdge => i.clamp(0, n - 1),
            TextureWrapMode::Repeat => i.rem_euclid(n),
            TextureWrapMode::MirroredRepeat => {
                let p = i.rem_euclid(2 * n);
                p.min(2 * n - 1 - p)
            }
        }) as usize
    }

    #[inline(always)]
    fn o(&self, x: i32, y: i32) -> u32 {
        self.diem[self.vi_tri(y, self.cao) * self.rong + self.vi_tri(x, self.rong)]
    }

    /// Màu ở chỗ (`u`, `v`), tính theo điểm của tấm ảnh.
    #[inline(always)]
    fn lay(&self, u: f32, v: f32) -> u32 {
        if self.gan {
            return self.o(san(u), san(v));
        }
        let (u, v) = (u - 0.5, v - 0.5);
        let (x, y) = (san(u), san(v));
        let (fx, fy) = (phan(u, x), phan(v, y));
        if fx | fy == 0 {
            return self.o(x, y);
        }
        tron_hai(
            tron_hai(self.o(x, y), self.o(x + 1, y), fx),
            tron_hai(self.o(x, y + 1), self.o(x + 1, y + 1), fx),
            fy,
        )
    }
}

/// Số nguyên lớn nhất không quá `x`, chặn trong khoảng ±1 tỉ. Nhanh hơn `floor` trên bộ xử lý đời cũ.
#[inline(always)]
fn san(x: f32) -> i32 {
    // không dùng `clamp`: số hỏng (NaN) phải thành một số bình thường
    #[allow(clippy::manual_clamp)]
    let x = x.max(-1e9).min(1e9);
    let i = x as i32;
    i - i32::from(x < i as f32)
}

/// Phần lẻ của `x` so với `i`, theo 1/256.
#[inline(always)]
fn phan(x: f32, i: i32) -> u32 {
    ((x - i as f32) * 256.0 + 0.5).min(256.0) as u32
}

/// Điểm ảnh đầu tiên có tâm nằm từ `x` trở đi.
#[inline(always)]
fn dau(x: f32) -> i32 {
    -san(0.5 - x)
}

#[inline(always)]
fn mau(c: Color32) -> u32 {
    let [r, g, b, a] = c.to_array();
    u32::from_be_bytes([a, r, g, b])
}

/// Bốn số của `c` cùng nhân `m`/255.
#[inline(always)]
fn nhan_deu(c: u32, m: u32) -> u32 {
    let rb = (c & 0x00ff_00ff) * m + 0x0080_0080;
    let ag = ((c >> 8) & 0x00ff_00ff) * m + 0x0080_0080;
    let rb = ((rb + ((rb >> 8) & 0x00ff_00ff)) >> 8) & 0x00ff_00ff;
    let ag = (ag + ((ag >> 8) & 0x00ff_00ff)) & 0xff00_ff00;
    rb | ag
}

/// Từng số của `a` nhân số cùng chỗ của `b`, chia 255.
#[inline(always)]
fn nhan(a: u32, b: u32) -> u32 {
    if a == TRANG {
        return b;
    }
    let mot = |s: u32| {
        let t = ((a >> s) & 255) * ((b >> s) & 255) + 128;
        ((t + (t >> 8)) >> 8) << s
    };
    mot(0) | mot(8) | mot(16) | mot(24)
}

/// Đi từ `a` tới `b` một đoạn `f`/256.
#[inline(always)]
fn tron_hai(a: u32, b: u32, f: u32) -> u32 {
    let g = 256 - f;
    let rb = ((a & 0x00ff_00ff) * g + (b & 0x00ff_00ff) * f + 0x0080_0080) >> 8;
    let ag = ((a >> 8) & 0x00ff_00ff) * g + ((b >> 8) & 0x00ff_00ff) * f + 0x0080_0080;
    (rb & 0x00ff_00ff) | (ag & 0xff00_ff00)
}

/// Phủ màu `s` lên `d`. Số nào quá 255 thì dừng ở 255 (màu chỉ cộng thêm sáng).
#[inline(always)]
fn phu(d: u32, s: u32) -> u32 {
    let d = nhan_deu(d, 255 - (s >> 24));
    let thap = (d & 0x7f7f_7f7f) + (s & 0x7f7f_7f7f);
    let tran = ((d & s) | ((d | s) & thap)) & 0x8080_8080;
    (thap ^ ((d ^ s) & 0x8080_8080)) | ((tran >> 7) * 0xff)
}

/// Phủ một màu lên cả đoạn.
fn to_doan(h: &mut [u32], m: u32) {
    if m >> 24 == 255 {
        h.fill(m);
    } else if m != 0 {
        for d in h {
            *d = phu(*d, m);
        }
    }
}

/// Phủ các điểm `s` nhân với màu `m` lên đoạn cùng độ dài.
fn to_anh(h: &mut [u32], s: &[u32], m: u32, xam: bool) {
    if m == TRANG {
        for (d, &s) in h.iter_mut().zip(s) {
            if s >> 24 == 255 {
                *d = s;
            } else if s != 0 {
                *d = phu(*d, s);
            }
        }
    } else if xam {
        for (d, &s) in h.iter_mut().zip(s) {
            if s != 0 {
                *d = phu(*d, nhan_deu(m, s & 255));
            }
        }
    } else {
        for (d, &s) in h.iter_mut().zip(s) {
            if s != 0 {
                *d = phu(*d, nhan(m, s));
            }
        }
    }
}

/// Một đỉnh, chỗ đứng tính bằng điểm ảnh của màn, `u` `v` tính bằng điểm của tấm ảnh.
#[derive(Clone, Copy)]
struct Dinh {
    x: f32,
    y: f32,
    u: f32,
    v: f32,
    c: Color32,
}

/// Một dải hàng của màn, và ô được phép vẽ trong đó.
struct Dai<'a> {
    dem: &'a mut [u32],
    rong: usize,
    y0: i32,
    o: O,
}

impl Dai<'_> {
    #[inline(always)]
    fn doan(&mut self, y: i32, x0: i32, x1: i32) -> &mut [u32] {
        let d = (y - self.y0) as usize * self.rong;
        &mut self.dem[d + x0 as usize..d + x1 as usize]
    }

    fn luoi(&mut self, luoi: &Mesh, t: &Tam, ppp: f32) {
        let (w, h) = (t.rong as f32, t.cao as f32);
        let dinh = |i: u32| {
            let d = &luoi.vertices[i as usize];
            Dinh { x: d.pos.x * ppp, y: d.pos.y * ppp, u: d.uv.x * w, v: d.uv.y * h, c: d.color }
        };
        let (tren, duoi) = (self.o.y0 as f32, self.o.y1 as f32);
        let mut c = &luoi.indices[..];
        while let [i, j, k, ..] = *c {
            let [a, b, d] = [dinh(i), dinh(j), dinh(k)];
            // hai tam giác liền nhau thường là một ô vuông: chữ, nền, ảnh
            if let [_, _, _, i2, j2, k2, ..] = *c {
                if i2 == k && j2 == j {
                    let e = dinh(k2);
                    if o_vuong(&a, &b, &d, &e) {
                        self.o_vuong(&a, &e, t);
                        c = &c[6..];
                        continue;
                    }
                }
            }
            if a.y.min(b.y).min(d.y) < duoi && a.y.max(b.y).max(d.y) > tren {
                self.tam_giac(a, b, d, t);
            }
            c = &c[3..];
        }
    }

    /// Ô vuông một màu hoặc phủ ảnh, `a` là góc trên trái, `e` góc dưới phải.
    fn o_vuong(&mut self, a: &Dinh, e: &Dinh, t: &Tam) {
        let o = O { x0: dau(a.x), y0: dau(a.y), x1: dau(e.x), y1: dau(e.y) }.cat(self.o);
        if o.trong() {
            return;
        }
        let m = mau(a.c);
        if a.u == e.u && a.v == e.v {
            let m = nhan(t.lay(a.u, a.v), m);
            for y in o.y0..o.y1 {
                to_doan(self.doan(y, o.x0, o.x1), m);
            }
            return;
        }
        let (du, dv) = ((e.u - a.u) / (e.x - a.x), (e.v - a.v) / (e.y - a.y));
        let u = |x: i32| a.u + (x as f32 + 0.5 - a.x) * du;
        let v = |y: i32| a.v + (y as f32 + 0.5 - a.y) * dv;
        // ảnh nằm đúng từng điểm một: chép thẳng
        let khop = |s: f32| (s - s.round()).abs() < 1.0 / 32.0;
        let (us, vs) = (u(o.x0) - 0.5, v(o.y0) - 0.5);
        if khop(us) && khop(vs) && khop(u(o.x1) - 0.5) && khop(v(o.y1) - 0.5) && (du - 1.0).abs() < 0.03 && (dv - 1.0).abs() < 0.03
        {
            let (x, y, n) = (us.round() as i32, vs.round() as i32, o.rong());
            if x >= 0 && y >= 0 && x + n <= t.rong as i32 && y + o.cao() <= t.cao as i32 {
                for i in 0..o.cao() {
                    let s = (y + i) as usize * t.rong + x as usize;
                    to_anh(self.doan(o.y0 + i, o.x0, o.x1), &t.diem[s..s + n as usize], m, t.xam);
                }
                return;
            }
        }
        if t.gan {
            let cot: Vec<usize> = (o.x0..o.x1).map(|x| t.vi_tri(san(u(x)), t.rong)).collect();
            for y in o.y0..o.y1 {
                let hang = &t.diem[t.vi_tri(san(v(y)), t.cao) * t.rong..][..t.rong];
                for (d, &x) in self.doan(y, o.x0, o.x1).iter_mut().zip(&cot) {
                    *d = phu(*d, nhan(m, hang[x]));
                }
            }
            return;
        }
        let cot: Vec<(u32, u32, u32)> = (o.x0..o.x1)
            .map(|x| {
                let u = u(x) - 0.5;
                let i = san(u);
                (t.vi_tri(i, t.rong) as u32, t.vi_tri(i + 1, t.rong) as u32, phan(u, i))
            })
            .collect();
        for y in o.y0..o.y1 {
            let v = v(y) - 0.5;
            let i = san(v);
            let f = phan(v, i);
            let hang = |i: i32| &t.diem[t.vi_tri(i, t.cao) * t.rong..][..t.rong];
            let (tren, duoi) = (hang(i), hang(i + 1));
            for (d, &(x0, x1, g)) in self.doan(y, o.x0, o.x1).iter_mut().zip(&cot) {
                let (x0, x1) = (x0 as usize, x1 as usize);
                let s = tron_hai(tron_hai(tren[x0], tren[x1], g), tron_hai(duoi[x0], duoi[x1], g), f);
                *d = phu(*d, nhan(m, s));
            }
        }
    }

    fn tam_giac(&mut self, mut a: Dinh, mut b: Dinh, mut c: Dinh, t: &Tam) {
        // a trên cùng, c dưới cùng
        if b.y < a.y {
            std::mem::swap(&mut a, &mut b);
        }
        if c.y < a.y {
            std::mem::swap(&mut a, &mut c);
        }
        if c.y < b.y {
            std::mem::swap(&mut b, &mut c);
        }
        let (y0, y1) = (dau(a.y).max(self.o.y0), dau(c.y).min(self.o.y1));
        let (abx, aby, acx, acy) = (b.x - a.x, b.y - a.y, c.x - a.x, c.y - a.y);
        let lon = abx * acy - acx * aby;
        if y0 >= y1 || lon == 0.0 || !lon.is_finite() {
            return;
        }
        // cạnh chung của hai tam giác luôn tính ra đúng một số, nên không hở và không vẽ đè
        let (dai, tren, duoi) = (acx / acy, abx / aby, (c.x - b.x) / (c.y - b.y));
        let deu_mau = a.c == b.c && a.c == c.c;
        let deu_anh = a.u == b.u && a.u == c.u && a.v == b.v && a.v == c.v;
        let nen = if deu_anh { t.lay(a.u, a.v) } else { TRANG };
        let mot_mau = nhan(nen, mau(a.c));
        if deu_mau && deu_anh && mot_mau == 0 {
            return;
        }
        // độ đổi của một số trên mỗi điểm ngang và dọc
        let doc = |p: f32, q: f32, r: f32| {
            let (q, r) = (q - p, r - p);
            ((q * acy - r * aby) / lon, (r * abx - q * acx) / lon)
        };
        let (dux, duy) = doc(a.u, b.u, c.u);
        let (dvx, dvy) = doc(a.v, b.v, c.v);
        let so = |c: Color32| c.to_array().map(f32::from);
        let (ma, mb, mc) = (so(a.c), so(b.c), so(c.c));
        let mut d = [(0.0, 0.0); 4];
        let (mut nho, mut to) = ([0.0; 4], [0.0; 4]);
        for i in 0..4 {
            d[i] = doc(ma[i], mb[i], mc[i]);
            nho[i] = ma[i].min(mb[i]).min(mc[i]);
            to[i] = ma[i].max(mb[i]).max(mc[i]);
        }
        for y in y0..y1 {
            let yc = y as f32 + 0.5;
            let p = a.x + (yc - a.y) * dai;
            let q = if yc < b.y { a.x + (yc - a.y) * tren } else { b.x + (yc - b.y) * duoi };
            let (x0, x1) = (dau(p.min(q)).max(self.o.x0), dau(p.max(q)).min(self.o.x1));
            if x0 >= x1 {
                continue;
            }
            let doan = self.doan(y, x0, x1);
            if deu_mau && deu_anh {
                to_doan(doan, mot_mau);
                continue;
            }
            let (dx, dy) = (x0 as f32 + 0.5 - a.x, yc - a.y);
            let mut m: [f32; 4] = std::array::from_fn(|i| ma[i] + dx * d[i].0 + dy * d[i].1);
            let (mut u, mut v) = (a.u + dx * dux + dy * duy, a.v + dx * dvx + dy * dvy);
            for p in doan {
                let c = if deu_mau {
                    mot_mau
                } else {
                    // đã nằm trong tam giác thì không vượt màu của ba đỉnh, trừ khi máy tính làm tròn
                    let [r, g, b, a]: [u32; 4] =
                        std::array::from_fn(|i| (m[i].max(nho[i]).min(to[i]) + 0.5) as u32);
                    nhan(nen, a << 24 | r << 16 | g << 8 | b)
                };
                let c = if deu_anh { c } else { nhan(t.lay(u, v), c) };
                *p = phu(*p, c);
                for i in 0..4 {
                    m[i] += d[i].0;
                }
                u += dux;
                v += dvx;
            }
        }
    }
}

/// `a` `b` ở trên, `c` `d` ở dưới, một màu, và ảnh phủ thẳng hàng với cạnh.
fn o_vuong(a: &Dinh, b: &Dinh, c: &Dinh, d: &Dinh) -> bool {
    a.x == c.x
        && b.x == d.x
        && a.y == b.y
        && c.y == d.y
        && a.x < b.x
        && a.y < c.y
        && a.u == c.u
        && b.u == d.u
        && a.v == b.v
        && c.v == d.v
        && a.c == b.c
        && a.c == c.c
        && a.c == d.c
}

/// Những gì đang hiện trên một cửa sổ.
pub struct Man {
    rong: usize,
    cao: usize,
    dem: Vec<u32>,
    ppp: f32,
    nen: u32,
    /// Từng phần của lần vẽ trước: dấu nhận biết, và chỗ nó chiếm.
    cu: Vec<(u64, O)>,
}

impl Default for Man {
    fn default() -> Self {
        Self { rong: 0, cao: 0, dem: Vec::new(), ppp: 0.0, nen: 0, cu: Vec::new() }
    }
}

impl Man {
    pub fn co(&self) -> (usize, usize) {
        (self.rong, self.cao)
    }

    /// Các điểm của màn, từ trên xuống, `0xAARRGGBB`.
    pub fn diem(&self) -> &[u32] {
        &self.dem
    }

    pub fn anh(&self) -> ColorImage {
        let d = self.dem.iter().map(|&p| {
            let [a, r, g, b] = p.to_be_bytes();
            Color32::from_rgba_premultiplied(r, g, b, a)
        });
        ColorImage::new([self.rong, self.cao], d.collect())
    }
}

/// Bộ vẽ, giữ các tấm ảnh nền mà egui đã giao.
pub struct VeMem {
    tam: HashMap<TextureId, Tam>,
    lan: u64,
    luong: usize,
    dau: ahash::RandomState,
}

impl Default for VeMem {
    fn default() -> Self {
        Self::moi(std::thread::available_parallelism().map_or(1, |n| n.get().min(4)))
    }
}

impl VeMem {
    /// Dùng tối đa `luong` nhân của máy cho một lần vẽ.
    pub fn moi(luong: usize) -> Self {
        Self {
            tam: HashMap::new(),
            lan: 0,
            luong: luong.max(1),
            dau: ahash::RandomState::with_seeds(1, 2, 3, 4),
        }
    }

    /// Nhận một tấm ảnh nền mới, hoặc một mảnh đổi của tấm đã có.
    pub fn nap(&mut self, id: TextureId, d: &ImageDelta) {
        let ImageData::Color(anh) = &d.image;
        let [w, h] = anh.resolution();
        let xam = |p: &u32| *p == (*p & 255) * 0x0101_0101;
        self.lan += 1;
        if let Some([x, y]) = d.pos {
            let Some(t) = self.tam.get_mut(&id) else { return };
            if x + w > t.rong || y + h > t.cao {
                return;
            }
            for (i, hang) in anh.pixels().chunks_exact(w.max(1)).enumerate() {
                let dich = &mut t.diem[(y + i) * t.rong + x..][..w];
                for (d, &s) in dich.iter_mut().zip(hang) {
                    *d = mau(s);
                }
                t.xam = t.xam && dich.iter().all(xam);
            }
            t.lan = self.lan;
            return;
        }
        if w * h == 0 {
            self.tam.remove(&id);
            return;
        }
        let diem: Vec<u32> = anh.pixels().iter().map(|&c| mau(c)).collect();
        self.tam.insert(
            id,
            Tam {
                rong: w,
                cao: h,
                gan: d.options.magnification == TextureFilter::Nearest,
                lap: d.options.wrap_mode,
                xam: diem.iter().all(xam),
                diem,
                lan: self.lan,
            },
        );
    }

    pub fn bo(&mut self, id: TextureId) {
        self.tam.remove(&id);
    }

    /// Vẽ `cac` lên `man`, trả về những ô vừa đổi.
    ///
    /// `co` là số điểm ảnh ngang và dọc, `ppp` là số điểm ảnh trên một đơn vị của egui, `nen` là màu nền.
    pub fn ve(
        &self,
        man: &mut Man,
        co: (usize, usize),
        ppp: f32,
        nen: [f32; 4],
        cac: &[ClippedPrimitive],
    ) -> Vec<O> {
        let ca = O::cua(co.0, co.1);
        if ca.trong() {
            return Vec::new();
        }
        let [r, g, b, a] = nen.map(|x| (x.clamp(0.0, 1.0) * 255.0).round() as u32);
        let nen = a << 24 | r << 16 | g << 8 | b;
        let moi: Vec<(u64, O)> = cac.iter().map(|p| self.nhan_dang(p, ppp, ca)).collect();
        let doi = if man.co() != co || man.ppp != ppp || man.nen != nen {
            man.dem.clear();
            man.dem.resize(co.0 * co.1, nen);
            vec![ca]
        } else {
            khac(&man.cu, &moi)
        };
        man.cu = moi;
        (man.rong, man.cao, man.ppp, man.nen) = (co.0, co.1, ppp, nen);
        if doi.is_empty() {
            return doi;
        }

        // máy một lõi hoặc việc ít thì vẽ luôn, việc nhiều mới chia dải cho các lõi
        let diem: i64 = doi.iter().map(|o| o.dien_tich()).sum();
        let luong = self.luong.min((diem / 250_000 + 1) as usize);
        let hang = if luong == 1 { co.1 } else { co.1.div_ceil(luong * 3) };
        let dai = Mutex::new(man.dem.chunks_mut(hang * co.0).enumerate());
        let cu = &man.cu;
        let lam = || loop {
            let Some((i, dem)) = dai.lock().unwrap().next() else { break };
            let y0 = (i * hang) as i32;
            let nay = O { x0: 0, y0, x1: ca.x1, y1: y0 + (dem.len() / co.0) as i32 };
            for o in &doi {
                let o = o.cat(nay);
                if !o.trong() {
                    self.ve_o(Dai { dem: &mut *dem, rong: co.0, y0, o }, nen, ppp, cac, cu);
                }
            }
        };
        std::thread::scope(|s| {
            for _ in 1..luong {
                s.spawn(lam);
            }
            lam();
        });
        doi
    }

    /// Vẽ lại trọn một ô.
    fn ve_o(&self, mut d: Dai<'_>, nen: u32, ppp: f32, cac: &[ClippedPrimitive], cu: &[(u64, O)]) {
        let o = d.o;
        for y in o.y0..o.y1 {
            d.doan(y, o.x0, o.x1).fill(nen);
        }
        for (p, &(_, cho)) in cac.iter().zip(cu) {
            d.o = o.cat(cho);
            if d.o.trong() {
                continue;
            }
            match &p.primitive {
                Primitive::Mesh(l) => {
                    if let Some(t) = self.tam.get(&l.texture_id) {
                        d.luoi(l, t, ppp);
                    }
                }
                Primitive::Clear(_) => {
                    for y in d.o.y0..d.o.y1 {
                        d.doan(y, d.o.x0, d.o.x1).fill(0);
                    }
                }
                Primitive::Callback(_) => {}
            }
        }
    }

    /// Dấu nhận biết của một phần giao diện, và chỗ nó chiếm trên màn.
    fn nhan_dang(&self, p: &ClippedPrimitive, ppp: f32, ca: O) -> (u64, O) {
        let khung = O::khung(&p.clip_rect, ppp, ca);
        match &p.primitive {
            Primitive::Mesh(l) => {
                let lan = self.tam.get(&l.texture_id).map_or(0, |t| t.lan);
                let dau = self.dau.hash_one((
                    bytemuck::cast_slice::<Vertex, u8>(&l.vertices),
                    bytemuck::cast_slice::<u32, u8>(&l.indices),
                    l.texture_id,
                    lan,
                    (khung.x0, khung.y0, khung.x1, khung.y1),
                ));
                let mut r = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
                for d in &l.vertices {
                    r = [r[0].min(d.pos.x), r[1].min(d.pos.y), r[2].max(d.pos.x), r[3].max(d.pos.y)];
                }
                let [x0, y0, x1, y1] = r.map(|x| x * ppp);
                // phần không có đỉnh nào thì ô lộn ngược, coi như trống
                let o = O { x0: self::dau(x0), y0: self::dau(y0), x1: self::dau(x1), y1: self::dau(y1) };
                (dau, o.cat(khung))
            }
            Primitive::Clear(r) => {
                let o = O::khung(r, ppp, ca).cat(khung);
                (self.dau.hash_one((o.x0, o.y0, o.x1, o.y1)), o)
            }
            Primitive::Callback(_) => (0, O::RONG),
        }
    }
}

/// Những ô phải vẽ lại khi giao diện đi từ `cu` tới `moi`.
fn khac(cu: &[(u64, O)], moi: &[(u64, O)]) -> Vec<O> {
    let truoc = cu.iter().zip(moi).take_while(|(a, b)| a == b).count();
    let (cu, moi) = (&cu[truoc..], &moi[truoc..]);
    let sau = cu.iter().rev().zip(moi.iter().rev()).take_while(|(a, b)| a == b).count();
    let (cu, moi) = (&cu[..cu.len() - sau], &moi[..moi.len() - sau]);
    let cap = cu.len() == moi.len();
    let mut r: Vec<O> = Vec::new();
    for i in 0..cu.len().max(moi.len()) {
        if cap && cu[i] == moi[i] {
            continue;
        }
        r.extend(cu.get(i).into_iter().chain(moi.get(i)).map(|x| x.1).filter(|o| !o.trong()));
    }
    // gộp các ô chồng nhau hoặc gần như liền nhau
    let mut i = 0;
    while i < r.len() {
        let gop = (i + 1..r.len()).find(|&j| {
            let to = r[i].gop(r[j]).dien_tich();
            !r[i].cat(r[j]).trong() || to * 4 <= (r[i].dien_tich() + r[j].dien_tich()) * 5
        });
        if let Some(j) = gop {
            let b = r.swap_remove(j);
            r[i] = r[i].gop(b);
            // ô vừa to ra có thể chạm những ô đã xét
            i = 0;
        } else {
            i += 1;
        }
    }
    if r.len() > 12 {
        r = vec![r.iter().fold(O::RONG, |a, b| a.gop(*b))];
    }
    r
}

#[cfg(test)]
mod thu;
