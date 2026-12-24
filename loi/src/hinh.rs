//! Kho hình: hơn 1.800 hình vẽ vector (Fluent Emoji Flat, cờ Flagpack; MIT), hình do trợ lý vẽ, và ảnh người dùng tải lên.
use crate::{chu::bo_dau, duong::*, mau::*, tam::Tam};
use serde_json::Value;
use std::{cell::RefCell, collections::HashMap, rc::Rc};
use tiny_skia::Transform;
/// Một mảng màu trong hình; toạ độ trong ô 32×32
#[derive(Clone)]
pub struct Manh {
    pub mau: Mau,
    pub d: Path,
    pub le: bool,
    pub net: f32,
}
pub struct Hinh {
    pub ma: String,
    pub ten: String,
    pub w: f32,
    pub h: f32,
    pub manh: Vec<Manh>,
    pub anh: Option<Tam>,
}
#[derive(Default)]
struct Kho {
    muc: HashMap<String, (String, String, String, String)>,
    tho: HashMap<String, Value>,
    san: HashMap<String, Rc<Hinh>>,
    goi: Vec<String>,
}
thread_local! { static K: RefCell<Kho> = RefCell::new(Kho::default()); }
/// Nạp mục lục: {hình: [gói, tên Việt, từ khoá Việt, tên Anh]}
pub fn nap_muc(j: &str) -> bool {
    let Ok(Value::Object(o)) = serde_json::from_str(j) else { return false };
    K.with(|k| {
        let mut k = k.borrow_mut();
        for (e, v) in o {
            let g = |i: usize| v[i].as_str().unwrap_or("").to_string();
            k.muc.insert(e, (g(0), g(1), g(2), g(3)));
        }
    });
    true
}
pub fn nap_goi(ten: &str, j: &str) -> bool {
    let Ok(Value::Object(o)) = serde_json::from_str(j) else { return false };
    K.with(|k| {
        let mut k = k.borrow_mut();
        k.goi.push(ten.into());
        for (e, v) in o {
            k.tho.insert(e, v);
        }
    });
    true
}
pub fn co_goi(t: &str) -> bool {
    K.with(|k| k.borrow().goi.iter().any(|g| g == t))
}
/// Gói chứa hình này, để trang web tải đúng gói
pub fn goi_cua(e: &str) -> Option<String> {
    let c = chuan(e)?;
    K.with(|k| k.borrow().muc.get(&c).map(|m| m.0.clone()))
}
/// Đưa về mã có trong kho: bỏ màu da, thử có và không có ký tự biến thể
pub fn chuan(e: &str) -> Option<String> {
    let e = e.trim();
    if e.is_empty() {
        return None;
    }
    K.with(|k| {
        let k = k.borrow();
        let co = |s: &str| k.muc.contains_key(s) || k.san.contains_key(s);
        if co(e) {
            return Some(e.to_string());
        }
        let a: String = e.chars().filter(|c| !('\u{1F3FB}'..='\u{1F3FF}').contains(c)).collect();
        if co(&a) {
            return Some(a);
        }
        let b: String = a.chars().filter(|c| *c != '\u{fe0f}').collect();
        if co(&b) {
            return Some(b);
        }
        let c = format!("{b}\u{fe0f}");
        if co(&c) {
            return Some(c);
        }
        for p in ["\u{200d}♂", "\u{200d}♀"] {
            if let Some(i) = b.find(p) {
                let t = &b[..i];
                if co(t) {
                    return Some(t.into());
                }
            }
        }
        if let Some(i) = b.find('\u{200d}') {
            let t = &b[..i];
            if co(t) {
                return Some(t.into());
            }
        }
        b.chars().next().map(|c| c.to_string()).filter(|s| co(s))
    })
}
pub fn lay(e: &str) -> Option<Rc<Hinh>> {
    let c = chuan(e)?;
    if let Some(h) = K.with(|k| k.borrow().san.get(&c).cloned()) {
        return Some(h);
    }
    let h = K.with(|k| {
        let k = k.borrow();
        let v = k.tho.get(&c)?;
        let ten = k.muc.get(&c).map(|m| m.1.clone()).unwrap_or_default();
        let mut manh = vec![];
        for p in v.as_array()? {
            let o = &p[2];
            let m = Mau::doc(p[0].as_str().unwrap_or("#888"))
                .unwrap_or(h(0x888888))
                .mo(o["o"].as_f64().unwrap_or(1.0) as f32);
            let Some(mut d) = doc_duong(p[1].as_str().unwrap_or("")) else { continue };
            if let Some(t) = o["t"].as_str().and_then(doc_bien) {
                if let Some(x) = d.clone().transform(t) {
                    d = x
                }
            }
            manh.push(Manh { mau: m, d, le: o["r"].as_i64() == Some(1), net: o["s"].as_f64().unwrap_or(0.0) as f32 });
        }
        let co = k.muc.get(&c).map(|m| m.0 == "co").unwrap_or(false);
        Some(Rc::new(Hinh { ma: c.clone(), ten, w: 32.0, h: if co { 24.0 } else { 32.0 }, manh, anh: None }))
    })?;
    K.with(|k| k.borrow_mut().san.insert(c, h.clone()));
    Some(h)
}
pub fn dat(h: Hinh) -> String {
    let m = h.ma.clone();
    K.with(|k| k.borrow_mut().san.insert(m.clone(), Rc::new(h)));
    m
}
pub fn bo(ma: &str) {
    K.with(|k| {
        k.borrow_mut().san.remove(ma);
    })
}
/// Tìm hình theo chữ tiếng Việt (có hoặc không dấu) hay tiếng Anh
pub fn tim(q: &str, n: usize) -> Vec<(String, String)> {
    let q = q.trim().to_lowercase();
    let tu: Vec<(&str, String)> = q.split_whitespace().map(|w| (w, bo_dau(w))).collect();
    if tu.is_empty() {
        return vec![];
    }
    let q0 = bo_dau(&q);
    let co_dau = q0 != q;
    // bảng từ soạn tay: «mẹ», «nước» ra đúng hình dù tên hình viết khác
    let mut soan: HashMap<String, i32> = HashMap::new();
    crate::tu_dien::moi_tu(|h, t, _| {
        let khac_dau = || !co_dau && bo_dau(t) == q0;
        let d = if t == q {
            120
        } else if khac_dau() {
            90
        } else if tu.iter().any(|(w, _)| *w == t) {
            14
        } else {
            0
        };
        if let (true, Some(c)) = (d > 0, chuan(h)) {
            let o = soan.entry(c).or_default();
            *o = d.max(*o);
        }
    });
    let co_tu = |s: &str, w: &str| s.split(|c: char| !c.is_alphanumeric()).any(|x| x == w);
    let mut r: Vec<(i32, bool, String, String)> = K.with(|k| {
        let k = k.borrow();
        let cham = |(e, m): (&String, &(String, String, String, String))| {
            let (ten, khoa, anh) = (m.1.to_lowercase(), m.2.to_lowercase(), m.3.to_lowercase());
            let (ten0, khoa0) = (bo_dau(&ten), bo_dau(&khoa));
            let (mut d, mut du) = (soan.get(e).copied().unwrap_or(0), true);
            if ten == q || anh == q {
                d += 100
            } else if !co_dau && ten0 == q0 {
                d += 90
            }
            if ten.starts_with(&q) {
                d += 30
            }
            if format!(" {ten} ").contains(&format!(" {q} ")) {
                d += 14
            }
            if khoa.split(['|', ',']).any(|x| x.trim() == q) {
                d += 16
            }
            for (w, w0) in &tu {
                // gõ có dấu thì chữ khác dấu không tính là khớp: «máy» khác «mây»
                let (a, b, c) = if co_dau {
                    (co_tu(&ten, w), co_tu(&khoa, w), w == w0 && co_tu(&anh, w))
                } else {
                    (co_tu(&ten0, w0), co_tu(&khoa0, w0), co_tu(&anh, w))
                };
                if a {
                    d += 12
                } else if b {
                    d += 7
                } else if c {
                    d += 8
                } else {
                    d -= 9;
                    du = false;
                }
            }
            (d > 0).then(|| (d - ten.chars().count() as i32 / 10, du, e.clone(), m.1.clone()))
        };
        k.muc.iter().filter_map(cham).collect()
    });
    // đủ hình khớp trọn các từ thì bỏ những hình chỉ khớp một phần
    if r.iter().filter(|x| x.1 || x.0 > 60).count() >= 8 {
        r.retain(|x| x.1 || x.0 > 60);
    }
    r.sort_by(|a, b| b.0.cmp(&a.0).then(a.2.cmp(&b.2)));
    r.into_iter().take(n).map(|x| (x.2, x.3)).collect()
}
/// Hình nhỏ vuông để hiện trong giao diện: điểm ảnh RGBA thường (không nhân sẵn độ trong)
pub fn nho(e: &str, co: i32) -> Option<Vec<u8>> {
    let v = lay(e)?;
    let mut t = Tam::moi(co, co);
    let k = co as f32 / v.w.max(v.h);
    let (x, y) = ((co as f32 - v.w * k) / 2.0, (co as f32 - v.h * k) / 2.0);
    if let Some(a) = &v.anh {
        t.dat(a, Transform::from_row(v.w * k / a.w as f32, 0.0, 0.0, v.h * k / a.h as f32, x, y), 1.0);
    } else {
        let g = Transform::from_row(k, 0.0, 0.0, k, x, y);
        for m in &v.manh {
            if m.net > 0.0 {
                t.net(&Some(m.d.clone()), g, m.net, m.mau)
            } else {
                t.to_l(&Some(m.d.clone()), g, m.mau, m.le)
            }
        }
    }
    Some(t.pm.take_demultiplied())
}
pub fn ten(e: &str) -> String {
    chuan(e)
        .and_then(|c| {
            K.with(|k| {
                let k = k.borrow();
                k.san
                    .get(&c)
                    .map(|h| h.ten.clone())
                    .filter(|t| !t.is_empty())
                    .or_else(|| k.muc.get(&c).map(|m| m.1.clone()))
            })
        })
        .unwrap_or_default()
}
/// Danh sách cho phần tự khớp chữ với hình: (hình, tên Việt, từ khoá Việt, tên Anh)
pub fn moi_muc(mut f: impl FnMut(&str, &str, &str, &str)) {
    K.with(|k| {
        for (e, m) in &k.borrow().muc {
            f(e, &m.1, &m.2, &m.3)
        }
    })
}
/// Đọc chuỗi đường SVG
pub fn doc_duong(s: &str) -> D {
    use svgtypes::{PathParser, PathSegment as S};
    let mut b = But::moi();
    let (mut x, mut y, mut sx, mut sy) = (0f64, 0f64, 0f64, 0f64);
    let (mut cx, mut cy) = (0f64, 0f64);
    let mut truoc = ' ';
    for g in PathParser::from(s) {
        let Ok(g) = g else { break };
        let f = |v: f64| v as f32;
        let r = |a: bool, v: f64, o: f64| if a { v } else { v + o };
        match g {
            S::MoveTo { abs, x: a, y: c } => {
                x = r(abs, a, x);
                y = r(abs, c, y);
                sx = x;
                sy = y;
                b = b.m(f(x), f(y));
                truoc = 'M'
            }
            S::LineTo { abs, x: a, y: c } => {
                x = r(abs, a, x);
                y = r(abs, c, y);
                b = b.l(f(x), f(y));
                truoc = 'L'
            }
            S::HorizontalLineTo { abs, x: a } => {
                x = r(abs, a, x);
                b = b.l(f(x), f(y));
                truoc = 'L'
            }
            S::VerticalLineTo { abs, y: a } => {
                y = r(abs, a, y);
                b = b.l(f(x), f(y));
                truoc = 'L'
            }
            S::CurveTo { abs, x1, y1, x2, y2, x: a, y: c } => {
                let (p, q, u, v) = (r(abs, x1, x), r(abs, y1, y), r(abs, x2, x), r(abs, y2, y));
                x = r(abs, a, x);
                y = r(abs, c, y);
                b = b.c(f(p), f(q), f(u), f(v), f(x), f(y));
                cx = u;
                cy = v;
                truoc = 'C'
            }
            S::SmoothCurveTo { abs, x2, y2, x: a, y: c } => {
                let (p, q) = if truoc == 'C' { (2.0 * x - cx, 2.0 * y - cy) } else { (x, y) };
                let (u, v) = (r(abs, x2, x), r(abs, y2, y));
                x = r(abs, a, x);
                y = r(abs, c, y);
                b = b.c(f(p), f(q), f(u), f(v), f(x), f(y));
                cx = u;
                cy = v;
                truoc = 'C'
            }
            S::Quadratic { abs, x1, y1, x: a, y: c } => {
                let (p, q) = (r(abs, x1, x), r(abs, y1, y));
                x = r(abs, a, x);
                y = r(abs, c, y);
                b = b.q(f(p), f(q), f(x), f(y));
                cx = p;
                cy = q;
                truoc = 'Q'
            }
            S::SmoothQuadratic { abs, x: a, y: c } => {
                let (p, q) = if truoc == 'Q' { (2.0 * x - cx, 2.0 * y - cy) } else { (x, y) };
                x = r(abs, a, x);
                y = r(abs, c, y);
                b = b.q(f(p), f(q), f(x), f(y));
                cx = p;
                cy = q;
                truoc = 'Q'
            }
            S::EllipticalArc { abs, rx, ry, x_axis_rotation, large_arc, sweep, x: a, y: c } => {
                let (x2, y2) = (r(abs, a, x), r(abs, c, y));
                b = cung_svg(b, x, y, rx, ry, x_axis_rotation, large_arc, sweep, x2, y2);
                x = x2;
                y = y2;
                truoc = 'A'
            }
            S::ClosePath { .. } => {
                b = b.z();
                x = sx;
                y = sy;
                truoc = 'Z'
            }
        }
    }
    b.xong()
}
fn cung_svg(b: But, x1: f64, y1: f64, rx: f64, ry: f64, q: f64, lon: bool, xuoi: bool, x2: f64, y2: f64) -> But {
    let (mut rx, mut ry) = (rx.abs(), ry.abs());
    if rx < 1e-6 || ry < 1e-6 || ((x1 - x2).abs() < 1e-9 && (y1 - y2).abs() < 1e-9) {
        return b.l(x2 as f32, y2 as f32);
    }
    let p = q.to_radians();
    let (s, c) = p.sin_cos();
    let (dx, dy) = ((x1 - x2) / 2.0, (y1 - y2) / 2.0);
    let (u, v) = (c * dx + s * dy, -s * dx + c * dy);
    let l = u * u / (rx * rx) + v * v / (ry * ry);
    if l > 1.0 {
        rx *= l.sqrt();
        ry *= l.sqrt();
    }
    let t =
        ((rx * rx * ry * ry - rx * rx * v * v - ry * ry * u * u) / (rx * rx * v * v + ry * ry * u * u)).max(0.0).sqrt()
            * if lon == xuoi { -1.0 } else { 1.0 };
    let (a, e) = (t * rx * v / ry, -t * ry * u / rx);
    let (cx, cy) = (c * a - s * e + (x1 + x2) / 2.0, s * a + c * e + (y1 + y2) / 2.0);
    let g = |x: f64, y: f64| y.atan2(x);
    let a0 = g((u - a) / rx, (v - e) / ry);
    let mut d = g((-u - a) / rx, (-v - e) / ry) - a0;
    let tau = std::f64::consts::TAU;
    if xuoi && d < 0.0 {
        d += tau
    }
    if !xuoi && d > 0.0 {
        d -= tau
    }
    b.cung(cx as f32, cy as f32, rx as f32, ry as f32, a0 as f32, (a0 + d) as f32, p as f32)
}
pub fn doc_bien(s: &str) -> Option<Transform> {
    use std::str::FromStr;
    let t = svgtypes::Transform::from_str(s).ok()?;
    Some(Transform::from_row(t.a as f32, t.b as f32, t.c as f32, t.d as f32, t.e as f32, t.f as f32))
}
/// Đọc SVG đơn giản do trợ lý vẽ, đưa về ô 32×32
pub fn doc_svg(ma: &str, ten: &str, s: &str) -> Option<Hinh> {
    let (mut manh, vb) = doc_manh(s);
    if manh.is_empty() {
        return None;
    }
    let ti = (32.0 / vb.2).min(32.0 / vb.3);
    let t = Transform::from_row(ti, 0.0, 0.0, ti, -vb.0 * ti + (32.0 - vb.2 * ti) / 2.0, -vb.1 * ti);
    for m in &mut manh {
        if let Some(d) = m.d.clone().transform(t) {
            m.d = d;
        }
        m.net *= ti;
    }
    Some(Hinh { ma: ma.into(), ten: ten.into(), w: 32.0, h: vb.3 * ti, manh, anh: None })
}
/// Các mảng màu của một SVG, giữ nguyên toạ độ. Chỉ nhận hình khối và đường nét, bỏ mọi thứ khác (không chạy mã, không tải gì ngoài)
pub fn doc_manh(s: &str) -> (Vec<Manh>, (f32, f32, f32, f32)) {
    let mut manh = vec![];
    let mut vb = (0.0f32, 0.0f32, 100.0f32, 100.0f32);
    let mut chong: Vec<(Transform, HashMap<String, String>)> =
        vec![(Transform::identity(), HashMap::from([("fill".into(), "#333333".into())]))];
    let mut i = 0;
    let by = s.as_bytes();
    let mut bo_qua = 0;
    const BO: &[&str] = &[
        "defs",
        "clipPath",
        "mask",
        "style",
        "script",
        "text",
        "foreignObject",
        "pattern",
        "symbol",
        "linearGradient",
        "radialGradient",
        "filter",
        "title",
        "desc",
    ];
    while i < by.len() && manh.len() < 400 {
        let Some(a) = s[i..].find('<') else { break };
        let a = i + a;
        let Some(b) = s[a..].find('>') else { break };
        let b = a + b;
        let the = &s[a + 1..b];
        i = b + 1;
        if the.starts_with('!') || the.starts_with('?') {
            continue;
        }
        if let Some(t) = the.strip_prefix('/') {
            let t = t.trim();
            if BO.contains(&t) {
                bo_qua = (bo_qua - 1).max(0);
            } else if bo_qua == 0 && matches!(t, "g" | "svg") && chong.len() > 1 {
                chong.pop();
            }
            continue;
        }
        let kin = the.ends_with('/');
        let the = the.trim_end_matches('/');
        let ten_the = the.split(|c: char| c.is_whitespace()).next().unwrap_or("");
        let tt = thuoc(&the[ten_the.len()..]);
        if BO.contains(&ten_the) {
            if !kin {
                bo_qua += 1
            }
            continue;
        }
        if bo_qua > 0 {
            continue;
        }
        let so = |k: &str, m: f32| {
            tt.get(k)
                .and_then(|v| v.trim().trim_end_matches("px").trim_end_matches('%').parse::<f32>().ok())
                .filter(|v| v.is_finite())
                .unwrap_or(m)
        };
        let (cha, thua) = chong.last().cloned().unwrap();
        let bien = tt.get("transform").and_then(|t| doc_bien(t)).map(|t| cha.pre_concat(t)).unwrap_or(cha);
        let mut kieu = thua.clone();
        for k in ["fill", "stroke", "stroke-width", "fill-rule"] {
            if let Some(v) = tt.get(k) {
                kieu.insert(k.into(), v.clone());
            }
        }
        let mo: f32 = thua.get("op").and_then(|v| v.parse().ok()).unwrap_or(1.0) * so("opacity", 1.0);
        kieu.insert("op".into(), mo.to_string());
        if ten_the == "svg" {
            if let Some(v) = tt.get("viewBox") {
                let n: Vec<f32> =
                    v.split(|c: char| c.is_whitespace() || c == ',').filter_map(|x| x.parse().ok()).collect();
                if n.len() == 4 && n[2] > 0.0 && n[3] > 0.0 {
                    vb = (n[0], n[1], n[2], n[3])
                }
            } else if so("width", 0.0) > 0.0 {
                vb = (0.0, 0.0, so("width", 100.0), so("height", 100.0).max(1.0))
            }
        }
        if matches!(ten_the, "g" | "svg") {
            if !kin {
                chong.push((bien, kieu));
            }
            continue;
        }
        let diem = || -> Vec<(f32, f32)> {
            let n: Vec<f32> = tt
                .get("points")
                .map(|p| p.split(|c: char| c.is_whitespace() || c == ',').filter_map(|x| x.parse().ok()).collect())
                .unwrap_or_default();
            n.chunks_exact(2).map(|c| (c[0], c[1])).collect()
        };
        let d = match ten_the {
            "path" => tt.get("d").and_then(|d| doc_duong(d)),
            "circle" => pvong(so("cx", 0.0), so("cy", 0.0), so("r", 0.0)),
            "ellipse" => pbau(so("cx", 0.0), so("cy", 0.0), so("rx", 0.0), so("ry", 0.0)),
            "rect" => pcn(so("x", 0.0), so("y", 0.0), so("width", 0.0), so("height", 0.0), so("rx", so("ry", 0.0))),
            "line" => pgap(&[(so("x1", 0.0), so("y1", 0.0)), (so("x2", 0.0), so("y2", 0.0))]),
            "polygon" => {
                let p = diem();
                if p.len() > 2 {
                    pdg(&p)
                } else {
                    None
                }
            }
            "polyline" => {
                let p = diem();
                if p.len() > 1 {
                    pgap(&p)
                } else {
                    None
                }
            }
            _ => None,
        };
        let Some(d) = d else { continue };
        let ty = (bien.sx * bien.sy - bien.kx * bien.ky).abs().sqrt();
        let Some(d) = d.transform(bien) else { continue };
        let mau = |k: &str| {
            kieu.get(k)
                .filter(|v| v.as_str() != "none" && v.as_str() != "transparent")
                .map(|v| Mau::doc(v).unwrap_or(h(0x888888)))
        };
        if ten_the != "line" && ten_the != "polyline" {
            if let Some(m) = mau("fill") {
                manh.push(Manh {
                    mau: m.mo(mo * so("fill-opacity", 1.0)),
                    d: d.clone(),
                    le: kieu.get("fill-rule").map(|v| v == "evenodd").unwrap_or(false),
                    net: 0.0,
                });
            }
        }
        if let Some(m) = mau("stroke") {
            let w = kieu.get("stroke-width").and_then(|v| v.trim_end_matches("px").parse::<f32>().ok()).unwrap_or(1.0);
            manh.push(Manh { mau: m.mo(mo * so("stroke-opacity", 1.0)), d, le: false, net: w * ty });
        }
    }
    (manh, vb)
}
fn thuoc(s: &str) -> HashMap<String, String> {
    // thuộc tính của thẻ, gộp cả style="…"
    let mut o = HashMap::new();
    let mut r = s;
    while let Some(i) = r.find('=') {
        let k = r[..i].trim().rsplit(|c: char| c.is_whitespace()).next().unwrap_or("").to_string();
        let v = r[i + 1..].trim_start();
        let Some(n) = v.chars().next().filter(|c| *c == '"' || *c == '\'') else { break };
        let Some(e) = v[1..].find(n) else { break };
        let gt = &v[1..1 + e];
        if k == "style" {
            for p in gt.split(';') {
                if let Some((a, b)) = p.split_once(':') {
                    o.insert(a.trim().to_string(), b.trim().to_string());
                }
            }
        } else {
            o.insert(k, gt.to_string());
        }
        r = &v[e + 2..];
    }
    o
}
