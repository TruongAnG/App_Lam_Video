//! Chữ trên hình: tiêu đề, nhãn, phụ đề, theo cách của từng dạng.
use crate::{
    chu::{self, *},
    co::*,
    duong::*,
    kieu::*,
    mau::*,
    nhip::*,
    tam::*,
};
use std::rc::Rc;
/// Khối chữ đã vẽ sẵn. `le` là lề quanh chữ, `cx, cy` là tâm khối
pub struct KhoiChu {
    pub t: Tam,
    pub rong: f32,
    pub cao: f32,
    pub le: f32,
}
pub fn doi_hoa(s: &str, h: u8) -> String {
    match h {
        1 => s.to_uppercase(),
        2 => s.to_lowercase(),
        _ => s.to_string(),
    }
}
fn rtl(s: &str) -> bool {
    s.chars().any(|c| ('\u{590}'..'\u{8ff}').contains(&c))
}
fn goc(s: &str) -> String {
    s.to_lowercase().trim_matches(|c: char| !c.is_alphanumeric()).to_string()
}
/// Những từ của `s` nằm trong cụm nhấn `n`
fn nhan_tu(s: &[String], n: &str) -> Vec<Vec<bool>> {
    let tu: Vec<(usize, String)> =
        s.iter().enumerate().flat_map(|(i, d)| d.split_whitespace().map(move |w| (i, goc(w)))).collect();
    let k: Vec<String> = n.split_whitespace().map(goc).filter(|x| !x.is_empty()).collect();
    let mut b = vec![false; tu.len()];
    if !k.is_empty() && k.len() <= tu.len() {
        if let Some(j) = tu.windows(k.len()).position(|w| w.iter().zip(&k).all(|(a, b)| &a.1 == b)) {
            b[j..j + k.len()].iter_mut().for_each(|x| *x = true);
        }
    }
    let mut o: Vec<Vec<bool>> = s.iter().map(|_| vec![]).collect();
    for (i, (d, _)) in tu.iter().enumerate() {
        o[*d].push(b[i]);
    }
    o
}
/// Dựng khối chữ nhiều dòng
#[allow(clippy::too_many_arguments)]
pub fn dung(
    k: &Kieu,
    p: P,
    kc: KC,
    mau: Mau,
    nhan_m: Mau,
    s: &str,
    nhan: &str,
    w: f32,
    hm: f32,
    co: f32,
    gian: f32,
    trai: bool,
    u: f32,
) -> KhoiChu {
    let v = vua(p, s, w, hm, co, gian, 26.0 * u);
    let co = v.co;
    let nh = nhan_tu(&v.dong, nhan);
    let (px, py) = match kc {
        KC::Giay => (46.0 * u, 30.0 * u),
        KC::Hop(..) => (34.0 * u, 18.0 * u),
        KC::To => (22.0 * u, 8.0 * u),
        _ => (0.0, 0.0),
    };
    let le = (match kc {
        KC::Vien(q, _) => co * q * 0.7 + 10.0 * u,
        KC::Bong(_) | KC::Phat(_) => 40.0 * u,
        KC::Giay => 34.0 * u,
        _ => 16.0 * u,
    } + co * 0.16)
        .ceil();
    let (cw, ch) = (v.rong + 2.0 * px, v.dong.len() as f32 * v.dong_cao + 2.0 * py);
    let mut t = Tam::moi((cw + 2.0 * le).ceil() as i32, (ch + 2.0 * le).ceil() as i32);
    let id = Transform::identity();
    let kg = rong(p, co, " ");
    let mut net_thuong = vec![];
    let mut net_nhan = vec![];
    let mut hop = vec![];
    for (i, d) in v.dong.iter().enumerate() {
        let y = chan(p, co, le + py + i as f32 * v.dong_cao, v.dong_cao);
        let r = rong(p, co, d);
        let x0 = le + px + if trai { 0.0 } else { (v.rong - r) / 2.0 };
        if rtl(d) || !nh[i].iter().any(|b| *b) {
            net_thuong.push(net(p, co, d, x0, y));
            continue;
        }
        let mut x = x0;
        let mut mo: Option<f32> = None;
        let tw: Vec<&str> = d.split_whitespace().collect();
        for (j, tu) in tw.iter().enumerate() {
            let l = rong(p, co, tu);
            if nh[i][j] {
                net_nhan.push(net(p, co, tu, x, y));
                if mo.is_none() {
                    mo = Some(x);
                }
            }
            if let Some(a) = mo {
                if !nh[i].get(j + 1).copied().unwrap_or(false) {
                    hop.push((a, x + l, le + py + i as f32 * v.dong_cao));
                    mo = None;
                }
            } else if !nh[i][j] {
                net_thuong.push(net(p, co, tu, x, y));
            }
            x += l + kg;
        }
    }
    let a = gop(&net_thuong);
    let b = gop(&net_nhan);
    let ca = gop(&[a.clone(), b.clone()]);
    let hat = bam_chu(s) % 997;
    match kc {
        KC::Vien(q, m) => {
            let e = co * q;
            let c = |t: &mut Tam, d: &D, dy: f32| t.net(d, Transform::from_translate(0.0, dy), e, m);
            if q >= 0.17 {
                c(&mut t, &ca, co * 0.05);
            }
            c(&mut t, &ca, 0.0);
        }
        KC::Giay => {
            let d = xe(le, le, cw, ch, 5.0 * u, hat);
            do_bong(&mut t, &d, id, 0.0, 9.0 * u, 13.0 * u, ha(0x28190f, 0.5));
            t.to(&d, id, h(0xfbf6e8));
            for (x0, x1, y) in &hop {
                let r = v.dong_cao;
                t.to(
                    &pdg(&[
                        (x0 - 9.0 * u, y + r * 0.16),
                        (x1 + 11.0 * u, y + r * 0.1),
                        (x1 + 5.0 * u, y + r * 0.88),
                        (x0 - 13.0 * u, y + r * 0.92),
                    ]),
                    id,
                    k.nhan,
                );
            }
        }
        KC::To => {
            let ds = if hop.is_empty() {
                vec![(le + px, le + px + v.rong, le + py + ch - 2.0 * py - v.dong_cao)]
            } else {
                hop.clone()
            };
            for (i, (x0, x1, y)) in ds.iter().enumerate() {
                let r = v.dong_cao;
                let d = pdg(&[
                    (x0 - 10.0 * u, y + r * 0.42),
                    (x1 + 12.0 * u, y + r * 0.36),
                    (x1 + 6.0 * u, y + r * 0.96),
                    (x0 - 14.0 * u, y + r),
                ]);
                let d = d.as_ref().and_then(|p| run(p, 3.0 * u, 40.0 * u, hat + i as u32));
                t.to(&d, id, k.nhan.mo(0.62));
            }
        }
        KC::Hop(n, vi) => {
            let e = 5.0 * u;
            let bo = if k.hau.diem > 0 || matches!(k.ba, Some(Ba::Khoi)) || k.hau.riso { 0.0 } else { 18.0 * u };
            if k.hau.riso {
                t.to(&pcn(le + 9.0 * u, le + 9.0 * u, cw, ch, 0.0), id, vi);
                t.to(&pcn(le, le, cw, ch, 0.0), id, n);
            } else if matches!(k.ba, Some(Ba::Khoi)) {
                t.to(&doi(&ca, Transform::from_translate(co * 0.07, co * 0.07)), id, n);
            } else {
                if k.ba == Some(Ba::ThanhPho) {
                    do_bong(&mut t, &pcn(le, le, cw, ch, bo), id, 0.0, 6.0 * u, 12.0 * u, ha(0x1a2a50, 0.25));
                }
                t.to(&pcn(le, le, cw, ch, bo), id, n);
                t.net_k(&pcn(le + e / 2.0, le + e / 2.0, cw - e, ch - e, bo), id, e, vi, bo > 0.0);
            }
        }
        KC::Gach if tren_canh(k) => {
            let v = k.giay.tron(TRANG, 0.35);
            t.net(&ca, id, co * 0.2, v.mo(0.55));
            t.net(&ca, id, co * 0.1, v);
        }
        KC::Bong(m) => do_bong(&mut t, &ca, id, 0.0, 6.0 * u, 12.0 * u, m),
        KC::Phat(m) => {
            do_bong(&mut t, &ca, id, 0.0, 0.0, 22.0 * u, m);
            do_bong(&mut t, &ca, id, 0.0, 0.0, 8.0 * u, m);
        }
        _ => {}
    }
    t.to(&a, id, mau);
    t.to(&b, id, if kc == KC::Giay { mau } else { nhan_m });
    if kc == KC::Gach {
        let (x0, x1, y) =
            hop.last().map(|h| (h.0, h.1, h.2 + v.dong_cao * 0.98)).unwrap_or((le, le + v.rong, le + ch * 1.0));
        let d = But::moi().m(x0 - 6.0 * u, y).q((x0 + x1) / 2.0, y + 13.0 * u, x1 + 10.0 * u, y - 3.0 * u).xong();
        let d = d.as_ref().and_then(|p| run(p, 2.5 * u, 40.0 * u, hat));
        t.net(&d, id, 7.0 * u, nhan_m);
    }
    KhoiChu { t, rong: cw, cao: ch, le }
}
/// Một từ của phụ đề
pub fn tu(k: &Kieu, s: &str, co: f32, sang: Option<Mau>, m: Mau, u: f32) -> Rc<KhoiChu> {
    let q = &k.phu;
    let r = rong(q.p, co, s);
    let le = (co * 0.3).ceil();
    let c = co * 1.24;
    let mut t = Tam::moi((r + 2.0 * le).ceil() as i32, (c + 2.0 * le).ceil() as i32);
    let id = Transform::identity();
    let d = net(q.p, co, s, le, chan(q.p, co, le, c));
    if let KP::Vien(w, v) = q.k {
        if w >= 0.18 {
            t.net(&d, Transform::from_translate(0.0, co * 0.045), co * w, v);
        }
        t.net(&d, id, co * w, v);
    } else if k.nen == Nen::Canh && q.k == KP::Tran {
        do_bong(&mut t, &d, id, 0.0, 2.0 * u, 7.0 * u, ha(0x000000, 0.6));
    }
    t.to(&d, id, sang.unwrap_or(m));
    Rc::new(KhoiChu { t, rong: r, cao: c, le })
}
/// Chia các từ thành cụm phụ đề
pub fn cum(tu: &[crate::canh::Tu], n: usize, dai: usize) -> Vec<(usize, usize)> {
    let mut o = vec![];
    let mut a = 0;
    let mut l = 0;
    for (i, w) in tu.iter().enumerate() {
        l += w.s.chars().count() + 1;
        let het = w.s.ends_with(['.', '!', '?', '…', '。', '！', '？']);
        let phay = w.s.ends_with([',', ';', ':', '、', '，']) && i + 1 - a >= 2;
        let ke = tu.get(i + 1).map(|x| x.s.chars().count()).unwrap_or(0);
        let con = tu[i + 1..]
            .iter()
            .position(|x| x.s.ends_with(['.', '!', '?', '…', ',', ';', ':']))
            .map(|x| x + 1)
            .unwrap_or(tu.len() - i - 1);
        if het || phay || (i + 1 - a >= n && con != 1) || l + ke > dai || i + 1 == tu.len() {
            o.push((a, i + 1));
            a = i + 1;
            l = 0;
        }
    }
    o
}
/// Nhãn nhỏ gắn với hình: thẻ giấy, viên màu, hay chữ trơn, tuỳ dạng
pub fn nhan_chu(k: &Kieu, s: &str, co: f32, w: f32, i: usize, mau: Option<Mau>, u: f32) -> KhoiChu {
    let q = &k.phu;
    let th = the(k);
    let tr = doi_hoa(s, q.hoa);
    let d = |kc, m, p| dung(k, p, kc, m, m, &tr, "", w, co * 2.6, co, 1.16, false, u);
    if k.ba.is_some() {
        return d(
            if matches!(k.ba, Some(Ba::Ps1 | Ba::Dochoi)) {
                match q.k {
                    KP::Vien(a, b) => KC::Vien(a, b),
                    _ => KC::Tran,
                }
            } else {
                KC::Hop(th.nen, th.vien)
            },
            if k.ba == Some(Ba::Dochoi) { q.mau } else { th.chu },
            q.p,
        );
    }
    match k.chat {
        Chat::Giay | Chat::Vox => d(KC::Giay, h(0x241f1c), q.p),
        Chat::Phang if k.ma == "kurz" => {
            let c = [0x3f7be0, 0xe0834a, 0x8a5fe0, 0x2fa88a, 0xd84a7a][i % 5];
            d(KC::Hop(h(c), h(c)), TRANG, q.p)
        }
        Chat::Phang if k.hau.riso || k.hau.diem > 0 => d(KC::Hop(th.nen, th.vien), th.chu, q.p),
        _ => {
            let m = mau.unwrap_or(if tren_canh(k) {
                q.mau
            } else if let KP::Hop(n) = q.k {
                if n.sang() > 0.5 {
                    q.mau
                } else {
                    k.chu.mau
                }
            } else {
                k.chu.mau
            });
            d(
                match q.k {
                    KP::Vien(a, b) if tren_canh(k) => KC::Vien(a, b),
                    KP::Hop(n) if tren_canh(k) => KC::Hop(n, k.muc),
                    _ => KC::Tran,
                },
                m,
                q.p,
            )
        }
    }
}
/// Số chạy từ 0 tới giá trị, giữ nguyên cách viết (dấu chấm, phẩy, phần chữ)
pub fn dem(gt: &str, p: f32) -> String {
    if p >= 1.0 {
        return gt.to_string();
    }
    let c: Vec<char> = gt.chars().collect();
    let Some(a) = c.iter().position(|x| x.is_ascii_digit()) else { return gt.to_string() };
    let mut b = a;
    while b < c.len()
        && (c[b].is_ascii_digit()
            || (matches!(c[b], '.' | ',') && c.get(b + 1).map(|x| x.is_ascii_digit()).unwrap_or(false)))
    {
        b += 1;
    }
    let s: String = c[a..b].iter().collect();
    let Some(v) = crate::loi_van::doc_so(&s) else { return gt.to_string() };
    let le = s.rfind(['.', ',']).map(|i| s.len() - i - 1).filter(|n| v.fract() != 0.0 && *n < 3).unwrap_or(0);
    let x = v * p.max(0.0);
    let nguyen = x.floor() as u64;
    let nhom = s.chars().find(|x| matches!(x, '.' | ',')).filter(|_| v >= 1000.0);
    let mut t = nguyen.to_string();
    if let Some(g) = nhom {
        let d: Vec<char> = t.chars().collect();
        t = d
            .iter()
            .enumerate()
            .flat_map(|(i, x)| if i > 0 && (d.len() - i) % 3 == 0 { vec![g, *x] } else { vec![*x] })
            .collect();
    }
    if le > 0 {
        let ph = if v >= 1000.0 && nhom == Some('.') {
            ','
        } else {
            s.chars().rev().find(|x| matches!(x, '.' | ',')).unwrap_or(',')
        };
        t = format!("{t}{ph}{:0w$}", ((x.fract() * 10f32.powi(le as i32)) as u64), w = le);
    }
    format!("{}{}{}", c[..a].iter().collect::<String>(), t, c[b..].iter().collect::<String>())
}
pub use chu::rong as rong_chu;
