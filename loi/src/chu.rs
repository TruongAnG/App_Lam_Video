//! Chữ: xếp chữ đúng dấu tiếng Việt và các hệ chữ khác, chia dòng cân, trả về đường nét để kiểu nào cũng vẽ lại được.
use crate::duong::*;
use rustybuzz::{ttf_parser, Direction, Face, UnicodeBuffer};
use std::{cell::RefCell, collections::HashMap, rc::Rc};
use tiny_skia::{PathBuilder, Transform};
macro_rules! phong { ($($t:ident $f:literal),*) => { #[allow(non_camel_case_types)] #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)] pub enum P { $($t),* } const GOC: &[(&str, &[u8])] = &[$(($f, include_bytes!(concat!("../../phong/", $f, ".ttf")))),*]; } }
phong!(Bvp4 "bvp400", Bvp6 "bvp600", Bvp8 "bvp800", Bvp9 "bvp900", Baloo "baloo", Anton "anton", Patrick "patrick", Vt "vt323", Lora "lora", LoraI "lora_i", Bangers "bangers", Nunito "nunito", Pangolin "pangolin", Playfair "playfair", PlayfairI "playfair_i", Oswald "oswald", Mono "jbmono", Mali "mali", Itim "itim", Philo "philosopher", Paytone "paytone", Cormo "cormorant", Bungee "bungee", Handjet "handjet", Archivo "archivo", Noto "noto");
struct Mat1 {
    f: Face<'static>,
    upm: f32,
    cao: f32,
    tha: f32,
}
thread_local! { static MO: RefCell<HashMap<usize, Rc<Mat1>>> = RefCell::new(HashMap::new()); static THEM: RefCell<Vec<Rc<Mat1>>> = const { RefCell::new(vec![]) }; static NET: RefCell<HashMap<(usize, u16), Option<Rc<tiny_skia::Path>>>> = RefCell::new(HashMap::new()); static DO: RefCell<HashMap<(P, String), f32>> = RefCell::new(HashMap::new()); }
fn mat(p: P) -> Rc<Mat1> {
    MO.with(|m| m.borrow_mut().entry(p as usize).or_insert_with(|| Rc::new(mo(GOC[p as usize].1))).clone())
}
fn mo(b: &'static [u8]) -> Mat1 {
    let f = Face::from_slice(b, 0).expect("phông chữ");
    let upm = f.units_per_em() as f32;
    let (c, t) = (f.ascender() as f32 / upm, f.descender() as f32 / upm);
    Mat1 { f, upm, cao: c, tha: t }
}
/// Nạp thêm phông cho chữ Nhật, Hàn, Ả Rập, Hindi khi dự án cần
pub fn them_phong(b: Vec<u8>) -> bool {
    them_phong_san(Box::leak(b.into_boxed_slice()))
}
/// Như trên, với phông đã nằm sẵn trong bộ nhớ: nhiều luồng vẽ dùng chung một bản
pub fn them_phong_san(b: &'static [u8]) -> bool {
    if Face::from_slice(b, 0).is_none() {
        return false;
    }
    THEM.with(|t| t.borrow_mut().push(Rc::new(mo(b))));
    DO.with(|d| d.borrow_mut().clear());
    true
}
struct Net(PathBuilder);
impl ttf_parser::OutlineBuilder for Net {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(x, -y)
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(x, -y)
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        self.0.quad_to(a, -b, x, -y)
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        self.0.cubic_to(a, -b, c, -d, x, -y)
    }
    fn close(&mut self) {
        self.0.close()
    }
}
fn tim_mat(p: P, c: char) -> (usize, Rc<Mat1>) {
    // phông có chữ này, không thì phông dự phòng
    let m = mat(p);
    if m.f.glyph_index(c).is_some() || c.is_whitespace() {
        return (p as usize, m);
    }
    let n = mat(P::Noto);
    if n.f.glyph_index(c).is_some() {
        return (P::Noto as usize, n);
    }
    THEM.with(|t| {
        t.borrow().iter().enumerate().find(|(_, m)| m.f.glyph_index(c).is_some()).map(|(i, m)| (1000 + i, m.clone()))
    })
    .unwrap_or((p as usize, m))
}
/// Một ký hiệu đã xếp chỗ: phông, số hiệu, vị trí (đơn vị em)
struct Ky {
    id: usize,
    m: Rc<Mat1>,
    g: u16,
    x: f32,
    y: f32,
}
fn xep(p: P, s: &str) -> (Vec<Ky>, f32) {
    let mut o = vec![];
    let mut x = 0.0;
    let b = unicode_bidi::BidiInfo::new(s, None);
    let Some(d) = b.paragraphs.first() else { return (o, 0.0) };
    let (muc, doan) = b.visual_runs(d, d.range.clone());
    for r in doan {
        let rtl = muc[r.start].is_rtl();
        let t = &s[r.clone()];
        let mut nhom: Vec<(usize, Rc<Mat1>, String)> = vec![];
        for c in t.chars() {
            let (id, m) = tim_mat(p, c);
            match nhom.last_mut() {
                Some(n) if n.0 == id || c.is_whitespace() => n.2.push(c),
                _ => nhom.push((id, m, c.to_string())),
            }
        }
        if rtl {
            nhom.reverse();
        }
        for (id, m, t) in nhom {
            let mut u = UnicodeBuffer::new();
            u.push_str(&t);
            u.guess_segment_properties();
            u.set_direction(if rtl { Direction::RightToLeft } else { Direction::LeftToRight });
            let g = rustybuzz::shape(&m.f, &[], u);
            for (i, q) in g.glyph_infos().iter().zip(g.glyph_positions()) {
                o.push(Ky {
                    id,
                    m: m.clone(),
                    g: i.glyph_id as u16,
                    x: x + q.x_offset as f32 / m.upm,
                    y: q.y_offset as f32 / m.upm,
                });
                x += q.x_advance as f32 / m.upm;
            }
        }
    }
    (o, x)
}
/// Bề ngang của chữ cỡ `co`
pub fn rong(p: P, co: f32, s: &str) -> f32 {
    let k = (p, s.to_string());
    if let Some(w) = DO.with(|d| d.borrow().get(&k).copied()) {
        return w * co;
    }
    let w = xep(p, s).1;
    DO.with(|d| {
        let mut d = d.borrow_mut();
        if d.len() > 4000 {
            d.clear();
        }
        d.insert(k, w);
    });
    w * co
}
/// Chữ thành đường nét; (x, y) là đầu dòng trên đường chân chữ
pub fn net(p: P, co: f32, s: &str, x: f32, y: f32) -> D {
    net_gian(p, co, s, x, y, 0.0)
}
pub fn net_gian(p: P, co: f32, s: &str, x: f32, y: f32, gian: f32) -> D {
    let mut b = PathBuilder::new();
    for (i, k) in xep(p, s).0.into_iter().enumerate() {
        let d = NET.with(|n| {
            n.borrow_mut()
                .entry((k.id, k.g))
                .or_insert_with(|| {
                    let mut o = Net(PathBuilder::new());
                    k.m.f.outline_glyph(ttf_parser::GlyphId(k.g), &mut o);
                    o.0.finish().map(Rc::new)
                })
                .clone()
        });
        if let Some(d) = d {
            let t = co / k.m.upm;
            if let Some(q) = (*d).clone().transform(Transform::from_row(
                t,
                0.0,
                0.0,
                t,
                x + k.x * co + gian * i as f32,
                y - k.y * co,
            )) {
                b.push_path(&q);
            }
        }
    }
    b.finish()
}
/// Khoảng từ đỉnh tới chân dòng, tính theo cỡ chữ
pub fn cao(p: P) -> (f32, f32) {
    let m = mat(p);
    (m.cao, -m.tha)
}
fn tach(s: &str) -> (Vec<String>, &'static str) {
    if s.contains(char::is_whitespace)
        || s.is_ascii()
        || s.chars().count() < 9
        || s.chars().any(|c| ('\u{600}'..'\u{980}').contains(&c))
    {
        (s.split_whitespace().map(String::from).collect(), " ")
    } else {
        (s.chars().map(String::from).collect(), "")
    }
}
/// Chia dòng: ít dòng nhất rồi thu hẹp cho các dòng đều nhau
pub fn chia(p: P, co: f32, s: &str, w: f32) -> Vec<String> {
    let (tu, noi) = tach(s);
    let x = |w: f32| {
        let mut d: Vec<String> = vec![];
        let mut c = String::new();
        for t in &tu {
            let n = if c.is_empty() { t.clone() } else { format!("{c}{noi}{t}") };
            if !c.is_empty() && rong(p, co, &n) > w {
                d.push(std::mem::replace(&mut c, t.clone()));
            } else {
                c = n;
            }
        }
        if !c.is_empty() {
            d.push(c);
        }
        d
    };
    let g = x(w);
    if g.len() < 2 {
        return g;
    }
    let (mut a, mut b) = (w * 0.4, w);
    for _ in 0..9 {
        let m = (a + b) / 2.0;
        if x(m).len() <= g.len() {
            b = m
        } else {
            a = m
        }
    }
    let r = x(b);
    if r.len() <= g.len() {
        r
    } else {
        g
    }
}
#[derive(Clone, Debug, Default)]
pub struct Khoi {
    pub co: f32,
    pub dong: Vec<String>,
    pub rong: f32,
    pub cao: f32,
    pub dong_cao: f32,
}
/// Tìm cỡ chữ lớn nhất vừa khung
pub fn vua(p: P, s: &str, w: f32, h: f32, co: f32, gian: f32, nho: f32) -> Khoi {
    let mut k = co;
    loop {
        let d = chia(p, k, s, w);
        let r = d.iter().map(|x| rong(p, k, x)).fold(0.0, f32::max);
        let c = d.len() as f32 * k * gian;
        if (r <= w + 1.0 && c <= h) || k <= nho {
            return Khoi { co: k, rong: r, cao: c, dong_cao: k * gian, dong: d };
        }
        k *= 0.94;
    }
}
/// Đường chân chữ để chữ nằm giữa dòng cao `h`
pub fn chan(p: P, co: f32, y: f32, h: f32) -> f32 {
    let (a, d) = cao(p);
    let (a, d) = (a.min(1.05), d.min(0.32));
    y + h / 2.0 + (a - d) * co / 2.0
}
/// Bỏ dấu tiếng Việt, viết thường, để tìm kiếm
pub fn bo_dau(s: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    s.to_lowercase()
        .nfd()
        .filter(|c| !('\u{300}'..'\u{370}').contains(c))
        .map(|c| if c == 'đ' { 'd' } else { c })
        .collect()
}
