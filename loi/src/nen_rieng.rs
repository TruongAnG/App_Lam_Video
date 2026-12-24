//! Nền riêng của các dạng không dùng bối cảnh: bản đồ giấy, cây nhánh, bậc thang, bảng toán, sổ tay…
use crate::{chu::*, co::*, duong::*, kieu::*, mau::*, nhip::*, tam::*};
use tiny_skia::BlendMode;
const ID: Transform = Transform { sx: 1.0, kx: 0.0, ky: 0.0, sy: 1.0, tx: 0.0, ty: 0.0 };
/// Màu nền, chữ, nhấn của dạng "chữ nhảy theo nhịp": đổi theo cảnh
pub fn mau_nhip(i: usize) -> (Mau, Mau, Mau) {
    let (den, kem, chanh, lam) = (h(0x0e0f0e), h(0xf1eee6), h(0xddf53d), h(0x2f3cff));
    match i % 5 {
        0 => (den, kem, chanh),
        1 => (chanh, den, den),
        2 => (den, kem, chanh),
        3 => (kem, den, lam),
        _ => (lam, kem, chanh),
    }
}
/// Phần đứng yên của nền, vẽ một lần cho mỗi cảnh
pub fn tinh(t: &mut Tam, k: &Kieu, r: R, kh: Khung, i: usize, tieu: bool) {
    let u = kh.u;
    let (w, hh) = (t.w as f32, t.h as f32);
    let mut n = Hat::moi(31 + i as u32 * 7);
    let kin = t.kin();
    match r {
        R::BanDo => {
            t.do_kin(h(0xc9b78f));
            let m = 34.0 * u;
            let giay = xe(m * 0.4, -30.0 * u, w - m * 0.8, hh + 60.0 * u, 7.0 * u, 5);
            do_bong(t, &giay, ID, 0.0, 8.0 * u, 20.0 * u, ha(0x2a1c08, 0.5));
            t.to(&giay, ID, h(0xdfe3dc));
            let c = 150.0 * u;
            for j in 0..((hh / c) as i32 + 1) {
                t.net(&pgap(&[(0.0, j as f32 * c), (w, j as f32 * c + 30.0 * u)]), ID, 1.6 * u, ha(0x6a7a80, 0.35));
            }
            for j in 0..((w / c) as i32 + 1) {
                t.net(
                    &But::moi()
                        .m(j as f32 * c, 0.0)
                        .q(j as f32 * c + 40.0 * u, hh / 2.0, j as f32 * c - 14.0 * u, hh)
                        .xong(),
                    ID,
                    1.6 * u,
                    ha(0x6a7a80, 0.35),
                );
            }
            for j in 0..9 {
                let (x, y, r0) = (
                    w * n.khoang(-0.05, 1.05),
                    hh * (j as f32 / 8.0 + n.khoang(-0.06, 0.06)),
                    n.khoang(150.0, 330.0) * u,
                );
                let m = 22;
                let p: Vec<(f32, f32)> = (0..m)
                    .map(|q| {
                        let a = q as f32 / m as f32 * TAU;
                        let r = r0
                            * (0.62
                                + 0.24 * (a * 2.0 + j as f32).sin()
                                + 0.16 * (a * 5.0 + j as f32 * 3.0).sin()
                                + n.khoang(-0.07, 0.07));
                        (x + a.cos() * r * 1.25, y + a.sin() * r)
                    })
                    .collect();
                let d = pmem(&p, true);
                t.net(&d, ID, 16.0 * u, ha(0xb7c4c0, 0.9));
                let c = [0xd8c69a, 0xcdb98a, 0xe2d2aa][j % 3];
                t.to(&d, ID, h(c));
                t.net(&d, ID, 2.4 * u, ha(0x7a6238, 0.75));
                for _ in 0..5 {
                    let (a, b) = (n.khoang(-0.7, 0.7), n.khoang(-0.5, 0.5));
                    t.to(&pvong(x + a * r0, y + b * r0, 3.4 * u), ID, ha(0x4a3a20, 0.6));
                    let l = n.khoang(30.0, 70.0) * u;
                    t.to(&pcn(x + a * r0 + 8.0 * u, y + b * r0 - 3.0 * u, l, 5.0 * u, 0.0), ID, ha(0x4a3a20, 0.35));
                }
            }
            for f in [0.33, 0.67] {
                t.to_doc(
                    &pcn(w * f - 26.0 * u, 0.0, 52.0 * u, hh, 0.0),
                    ID,
                    (w * f - 26.0 * u, 0.0),
                    (w * f + 26.0 * u, 0.0),
                    &[
                        (0.0, ha(0, 0.0)),
                        (0.48, ha(0x3a2a10, 0.16)),
                        (0.52, ha(0xffffff, 0.25)),
                        (1.0, ha(0xffffff, 0.0)),
                    ],
                    BlendMode::SourceOver,
                );
                t.to_doc(
                    &pcn(0.0, hh * f - 26.0 * u, w, 52.0 * u, 0.0),
                    ID,
                    (0.0, hh * f - 26.0 * u),
                    (0.0, hh * f + 26.0 * u),
                    &[
                        (0.0, ha(0, 0.0)),
                        (0.48, ha(0x3a2a10, 0.16)),
                        (0.52, ha(0xffffff, 0.25)),
                        (1.0, ha(0xffffff, 0.0)),
                    ],
                    BlendMode::SourceOver,
                );
            }
        }
        R::ChanTroi => {
            let cy = kh.g + 40.0 * u;
            let bo = [
                [0x4f86b8, 0x9cc4dc, 0xe9eef0],
                [0x38558a, 0xc88a92, 0xf6d0a4],
                [0x2a3a6a, 0x5a7ab0, 0xc8d8e4],
                [0x6a94a8, 0xb8d0cc, 0xf4ead0],
            ][i % 4];
            let b = bo.map(h);
            t.to_doc(
                &kin,
                ID,
                (0.0, 0.0),
                (0.0, cy + 40.0 * u),
                &[(0.0, b[0]), (0.6, b[1]), (1.0, b[2])],
                BlendMode::SourceOver,
            );
            let (sx, sy) = if tieu { (w * 0.7, cy - 150.0 * u) } else { (w * 0.66, hh * 0.3) };
            t.to_toa(
                &kin,
                ID,
                (sx, sy),
                460.0 * u,
                &[
                    (0.0, ha(0xfffbe8, 0.95)),
                    (0.12, ha(0xfffbe8, 0.8)),
                    (0.3, ha(0xfff4d8, 0.3)),
                    (1.0, ha(0xfff4d8, 0.0)),
                ],
                BlendMode::SourceOver,
            );
            for _ in 0..240 {
                let (x, y) = (w * n.so(), cy * n.so());
                let l = n.khoang(40.0, 170.0) * u;
                let c = if n.so() > 0.5 { TRANG } else { b[0] };
                t.net(
                    &But::moi().m(x, y).q(x + l / 2.0, y - 8.0 * u, x + l, y + n.khoang(-4.0, 4.0) * u).xong(),
                    ID,
                    n.khoang(5.0, 15.0) * u,
                    c.mo(n.khoang(0.03, 0.1)),
                );
            }
            let rr = kh.w.max(kh.h) * 1.7;
            let d = pvong(w / 2.0, cy + rr, rr);
            let g = [0x5d86a8, 0x8a6a7a, 0x3f5a86, 0x7a9a8a][i % 4];
            t.to(&d, ID, h(g));
            for _ in 0..420 {
                let q = n.so();
                let y = cy + 12.0 * u + q * q * (hh - cy);
                let x = w * n.so();
                let l = (30.0 + 190.0 * q) * u;
                let sau = (y - cy).max(0.0);
                let cong = ((x - w / 2.0) / rr).powi(2) * rr * 0.5;
                if sau < cong + 6.0 * u {
                    continue;
                }
                let c = if n.so() > 0.42 { h(g).nhat(n.khoang(0.2, 0.6)) } else { h(g).toi(n.khoang(0.1, 0.4)) };
                t.net(
                    &But::moi().m(x - l / 2.0, y).q(x, y - l * 0.09, x + l / 2.0, y + n.khoang(-4.0, 6.0) * u).xong(),
                    ID,
                    (2.0 + 9.0 * q) * u,
                    c.mo(0.5),
                );
            }
            t.net(&d, ID, 5.0 * u, ha(0xffffff, 0.35));
        }
        R::Toan => {
            t.do_kin(k.giay);
            let c = 108.0 * u;
            let (cx, cy) = (w / 2.0, hh * 0.47);
            for j in -12..=12 {
                let a = if j == 0 { 0.5 } else { 0.2 };
                t.net(&pgap(&[(cx + j as f32 * c, 0.0), (cx + j as f32 * c, hh)]), ID, 1.6 * u, ha(0x2f8fa0, a));
                t.net(&pgap(&[(0.0, cy + j as f32 * c), (w, cy + j as f32 * c)]), ID, 1.6 * u, ha(0x2f8fa0, a));
            }
        }
        R::DangTruc => {
            t.do_kin(TRANG);
            let c = 74.0 * u;
            let mut p = vec![];
            for j in 0..(hh / c) as i32 + 2 {
                for q in 0..(w / c) as i32 + 2 {
                    p.push(pvong(q as f32 * c + (j % 2) as f32 * c / 2.0, j as f32 * c, 1.7 * u));
                }
            }
            t.to(&gop(&p), ID, h(0xdedee4));
        }
        R::MoXe => {
            t.do_kin(k.giay);
            t.to_toa(
                &kin,
                ID,
                (w * 0.42, hh * 0.45),
                w.max(hh) * 0.55,
                &[(0.0, h(0x20282e)), (0.6, h(0x12171a)), (1.0, h(0x0b0d0f))],
                BlendMode::SourceOver,
            );
            let c = 90.0 * u;
            let mut p = vec![];
            for j in 0..(hh / c) as i32 + 1 {
                for q in 0..(w / c) as i32 + 1 {
                    p.push(pvong(q as f32 * c, j as f32 * c, 1.8 * u));
                }
            }
            t.to(&gop(&p), ID, ha(0xffffff, 0.08));
        }
        R::InMuc => {
            t.do_kin(k.giay);
            t.to_toa(
                &kin,
                ID,
                (w * 0.3, hh * 0.2),
                w.max(hh) * 0.9,
                &[(0.0, ha(0xffffff, 0.7)), (1.0, ha(0xd8c8a8, 0.35))],
                BlendMode::SourceOver,
            );
            let m = 0.06 * kh.w + (w - kh.w) / 2.0;
            let mm = (hh - kh.h) / 2.0;
            t.to(&pcn(m, mm + 66.0 * u, w - 2.0 * m, 2.2 * u, 0.0), ID, k.muc.mo(0.7));
            t.to(&pcn(m, mm + 72.0 * u, w - 2.0 * m, 1.0 * u, 0.0), ID, k.muc.mo(0.5));
            t.to(&pcn(m, hh - mm - 74.0 * u, w - 2.0 * m, 1.4 * u, 0.0), ID, k.muc.mo(0.5));
        }
        R::SpSang => {
            t.do_kin(k.giay);
            t.to_doc(
                &kin,
                ID,
                (0.0, 0.0),
                (w, hh),
                &[(0.0, h(0xfbfdff)), (0.5, h(0xeef4fb)), (1.0, h(0xdce8f6))],
                BlendMode::SourceOver,
            );
            t.to_toa(
                &kin,
                ID,
                (w * 0.85, hh * 0.16),
                w * 0.7,
                &[(0.0, ha(0xb8d4ff, 0.6)), (1.0, ha(0xb8d4ff, 0.0))],
                BlendMode::SourceOver,
            );
            t.to_toa(
                &kin,
                ID,
                (w * 0.1, hh * 0.8),
                w * 0.7,
                &[(0.0, ha(0xb8f0e4, 0.5)), (1.0, ha(0xb8f0e4, 0.0))],
                BlendMode::SourceOver,
            );
        }
        R::SpToi => {
            t.do_kin(k.giay);
            t.to_toa(
                &kin,
                ID,
                (w * 0.5, hh * 0.42),
                w.max(hh) * 0.55,
                &[(0.0, h(0x1c3a8a)), (0.4, h(0x10204e)), (1.0, h(0x070b18))],
                BlendMode::SourceOver,
            );
            let mut p = vec![];
            for _ in 0..60 {
                p.push(pvong(w * n.so(), hh * n.so(), n.khoang(1.0, 3.4) * u));
            }
            t.to(&gop(&p), ID, ha(0xa8c4ff, 0.4));
        }
        R::ChuDong => t.do_kin(mau_nhip(i).0),
        R::SoTay => {
            t.do_kin(k.giay);
            t.to_toa(
                &kin,
                ID,
                (w * 0.4, hh * 0.35),
                w.max(hh) * 0.8,
                &[(0.0, ha(0xfff8e8, 0.55)), (1.0, ha(0xb8a68a, 0.4))],
                BlendMode::SourceOver,
            );
            let my = (hh - kh.h) / 2.0;
            for j in 0..((w / (68.0 * u)) as i32 + 1) {
                let x = j as f32 * 68.0 * u + 20.0 * u;
                t.to(&pbau(x, my + 40.0 * u, 11.0 * u, 13.0 * u), ID, h(0x3a3028));
                t.net(
                    &But::moi()
                        .m(x, my + 38.0 * u)
                        .c(x - 16.0 * u, my - 10.0 * u, x + 10.0 * u, my - 44.0 * u, x + 8.0 * u, my - 70.0 * u)
                        .xong(),
                    ID,
                    7.0 * u,
                    h(0x8a7c6c),
                );
                t.net(
                    &But::moi()
                        .m(x - 1.0 * u, my + 36.0 * u)
                        .c(x - 17.0 * u, my - 10.0 * u, x + 9.0 * u, my - 44.0 * u, x + 7.0 * u, my - 70.0 * u)
                        .xong(),
                    ID,
                    2.4 * u,
                    h(0xe8ddca),
                );
            }
            for _ in 0..5 {
                let (x, y) = (w * n.khoang(0.08, 0.94), hh * n.khoang(0.2, 0.92));
                let d = psao(x, y, 22.0 * u, 9.0 * u, 5, n.khoang(-0.4, 0.4));
                let d = d.as_ref().and_then(|p| run(p, 1.6 * u, 12.0 * u, n.so().to_bits()));
                t.net(&d, ID, 2.2 * u, k.muc.mo(0.32));
            }
            t.net(&pbauq(w * 0.84, hh * 0.9, 90.0 * u, 88.0 * u, 0.3), ID, 7.0 * u, ha(0x9a6a40, 0.16));
        }
        R::BangTrang => {
            t.do_kin(k.giay);
            t.to_doc(&kin, ID, (0.0, 0.0), (w, hh), &[(0.0, h(0xffffff)), (1.0, h(0xeef1f4))], BlendMode::SourceOver);
            let c = 60.0 * u;
            for j in 0..(hh / c) as i32 + 1 {
                t.net(&pgap(&[(0.0, j as f32 * c), (w, j as f32 * c)]), ID, 1.0 * u, ha(0x9ab0c4, 0.22));
            }
            for j in 0..(w / c) as i32 + 1 {
                t.net(&pgap(&[(j as f32 * c, 0.0), (j as f32 * c, hh)]), ID, 1.0 * u, ha(0x9ab0c4, 0.22));
            }
        }
        R::Dai => {
            t.do_kin(k.giay);
            t.to_toa(
                &kin,
                ID,
                (w * 0.4, hh * 0.3),
                w.max(hh) * 0.8,
                &[(0.0, ha(0xffffff, 0.35)), (1.0, ha(0xc8bfae, 0.25))],
                BlendMode::SourceOver,
            );
        }
        R::DoThi | R::Cay | R::BacThang => t.do_kin(k.giay),
    }
}
/// Phần chuyển động của nền. `tt` là giây tính từ đầu video, `tg` từ đầu cảnh, `co_hinh` là cảnh có hình hay không
#[allow(clippy::too_many_arguments)]
pub fn dong(
    t: &mut Tam,
    k: &Kieu,
    r: R,
    kh: Khung,
    tt: f32,
    tg: f32,
    dai_phim: f32,
    i: usize,
    n: usize,
    co_hinh: bool,
    phu: bool,
    ten: &str,
) {
    let u = kh.u;
    let (w, hh) = (kh.w, kh.h);
    match r {
        R::Cay => {
            let p = kep((tt * 0.16 + 0.25).min(1.0));
            let a = if co_hinh {
                0.2
            } else if kh.doc {
                0.85
            } else {
                0.32
            };
            let l0 = if co_hinh || !kh.doc { 250.0 } else { 196.0 } * u;
            let goc = (w / 2.0, if kh.ngang { hh * 0.98 } else { kh.g + if co_hinh { 330.0 * u } else { 150.0 * u } });
            let mut ds = vec![];
            let mut dau = vec![];
            let sau = 1.0 + p * 7.0;
            fn nhanh(o: &mut Vec<D>, e: &mut Vec<D>, x: f32, y: f32, g: f32, l: f32, c: f32, tt: f32, u: f32) {
                if c <= 0.0 {
                    return;
                }
                let q = c.min(1.0);
                let g2 = g + (tt * 0.6 + x * 0.004).sin() * 0.018;
                let (x1, y1) = (x + g2.sin() * l * q, y - g2.cos() * l * q);
                o.push(pgap(&[(x, y), (x1, y1)]));
                if c < 1.0 {
                    e.push(pvong(x1, y1, 3.0 * u));
                    return;
                }
                for d in [-1.0, 1.0] {
                    nhanh(o, e, x1, y1, g + d * 0.38, l * 0.73, c - 1.0, tt, u);
                }
            }
            nhanh(&mut ds, &mut dau, goc.0, goc.1, 0.0, l0, sau, tt, u);
            t.net(&gop(&ds), ID, 1.7 * u, k.muc.mo(a));
            t.to(&gop(&dau), ID, TRANG.mo(a));
        }
        R::BacThang => {
            let nb = 6;
            let b = w * 0.86 / nb as f32;
            let x0 = w * 0.07;
            let day = hh * 1.02;
            let len = |j: usize| j as f32 / (nb - 1) as f32;
            // có phụ đề thì cả cầu thang nằm dưới dòng phụ đề, không gạch ngang chữ
            let cao = |j: usize| {
                if phu {
                    let tren = kh.phu + 104.0 * u;
                    lerp((hh - 44.0 * u).max(tren), tren, len(j))
                } else {
                    (kh.g + 170.0 * u) - len(j) * if co_hinh { 130.0 } else { 520.0 } * u
                }
            };
            let a = if co_hinh { 0.5 } else { 1.0 };
            for j in 0..nb {
                let p = ra(kep((tg - j as f32 * 0.12) / 0.7));
                if p <= 0.0 {
                    continue;
                }
                let y = lerp(day, cao(j), p);
                t.net_k(
                    &pcn(x0 + j as f32 * b + b * 0.09, y, b * 0.82, day - y + 40.0 * u, 0.0),
                    ID,
                    2.2 * u,
                    k.muc.mo(a),
                    false,
                );
            }
            let buoc = 0.62;
            let s = (tg - 0.7).max(0.0) / buoc;
            let j = (s as usize).min(nb - 1);
            let q = if s as usize >= nb - 1 { 0.0 } else { s.fract() };
            let j2 = (j + 1).min(nb - 1);
            let x = x0 + (lerp(j as f32, j2 as f32, em(q)) + 0.5) * b;
            let y = lerp(cao(j), cao(j2), q) - (q * PI).sin() * if phu { 40.0 } else { 130.0 } * u - 24.0 * u;
            let ep = 1.0 - 0.2 * (1.0 - (q * PI).sin()).powi(8);
            if tg > 0.5 {
                t.to(&pbau(x, y, 22.0 * u / ep.sqrt(), 22.0 * u * ep), ID, TRANG);
            }
        }
        R::DoThi => {
            let (x0, x1, y0, y1) =
                (w * 0.08, w * 0.92, hh * if kh.doc { 0.62 } else { 0.76 }, hh * if kh.doc { 0.36 } else { 0.34 });
            let a = if co_hinh { 0.22 } else { 1.0 };
            for j in 0..3 {
                let y = lerp(y0, y1, j as f32 / 2.0);
                t.net(
                    &pgap(&[(x0, y), (x1, y)]),
                    ID,
                    if j == 0 { 2.6 } else { 1.4 } * u,
                    if j == 0 { k.muc.mo(a) } else { h(0xd8dade) },
                );
            }
            let p = kep(tt / dai_phim.max(1.0));
            let f = |x: f32| {
                (0.06
                    + 0.05 * (x * 9.0).sin() * (1.0 - x)
                    + 0.88 * ((x * 5.4 - 3.4).exp() / (1.0 + (x * 5.4 - 3.4).exp())).powf(1.25))
                .min(1.0)
            };
            let m = (p * 90.0) as i32 + 1;
            let q: Vec<(f32, f32)> = (0..=m)
                .map(|j| {
                    let x = (j as f32 / 90.0).min(p.max(0.02));
                    (lerp(x0, x1, x), lerp(y0, y1, f(x)))
                })
                .collect();
            t.net(&pgap(&q), ID, 5.0 * u, k.muc.mo(a));
            let e = q[q.len() - 1];
            t.to(&pvong(e.0, e.1, 26.0 * u), ID, k.nhan2.mo(0.18 * a));
            t.to(&pvong(e.0, e.1, 11.0 * u), ID, k.muc.mo(a));
        }
        R::ChanTroi => {
            let cy = kh.g + 40.0 * u;
            let rr = w.max(hh) * 1.7;
            let x = w * (0.2 + 0.6 * kep(tt / dai_phim.max(1.0)));
            let y = cy + ((x - w / 2.0) / rr).powi(2) * rr * 0.5;
            let s = 92.0 * u;
            let b = (tt * 4.4).sin() * 0.42;
            let m = k.muc;
            t.to(&pvong(x, y - s * 0.88, s * 0.12), ID, m);
            let d = gop(&[
                pgap(&[(x, y - s * 0.76), (x, y - s * 0.4)]),
                pgap(&[(x, y - s * 0.4), (x + b.sin() * s * 0.36, y - s * 0.02)]),
                pgap(&[(x, y - s * 0.4), (x - b.sin() * s * 0.36, y - s * 0.02)]),
                pgap(&[(x, y - s * 0.68), (x - b.sin() * s * 0.26, y - s * 0.44)]),
                pgap(&[(x, y - s * 0.68), (x + b.sin() * s * 0.26 + s * 0.05, y - s * 0.46)]),
            ]);
            t.net(&d, ID, s * 0.085, m);
            t.to(&pcn(x - s * 0.24, y - s * 0.74, s * 0.17, s * 0.26, s * 0.05), ID, k.nhan2);
            t.to_doc(
                &pdg(&[(x - s * 0.1, y), (x + s * 0.1, y), (x - s * 1.5, y + s * 0.7), (x - s * 1.9, y + s * 0.6)]),
                ID,
                (x, y),
                (x - s * 1.6, y + s * 0.6),
                &[(0.0, m.mo(0.4)), (1.0, m.mo(0.0))],
                BlendMode::SourceOver,
            );
            for j in 0..3 {
                let bx = (tt * 26.0 * u + j as f32 * 90.0 * u + w * 0.1) % (w * 1.2) - w * 0.1;
                let by = hh * 0.2 + j as f32 * 30.0 * u;
                let c = (tt * 7.0 + j as f32).sin() * 9.0 * u;
                t.net(
                    &But::moi()
                        .m(bx - 16.0 * u, by - c)
                        .q(bx - 6.0 * u, by - 6.0 * u, bx, by)
                        .q(bx + 6.0 * u, by - 6.0 * u, bx + 16.0 * u, by - c)
                        .xong(),
                    ID,
                    3.0 * u,
                    m.mo(0.6),
                );
            }
        }
        R::ChuDong => {
            let (_, fg, ac) = mau_nhip(i);
            let m = 40.0 * u;
            let l = 34.0 * u;
            for (sx, sy) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0f32)] {
                let (x, y) = (lerp(m, w - m, sx), lerp(m, hh - m, sy));
                let (dx, dy) = (if sx > 0.5 { -l } else { l }, if sy > 0.5 { -l } else { l });
                t.net_k(&pgap(&[(x + dx, y), (x, y), (x, y + dy)]), ID, 2.6 * u, fg.mo(0.6), false);
            }
            let nho = |t: &mut Tam, s: &str, x: f32, y: f32, phai: bool, a: f32| {
                let c = 21.0 * u;
                let x = if phai { x - rong(P::Mono, c, s) } else { x };
                t.to(&net_gian(P::Mono, c, s, x, y, 0.0), ID, fg.mo(a));
            };
            nho(
                t,
                &format!("{:02} / {}", i + 1, ten.to_uppercase().chars().take(26).collect::<String>()),
                m + 20.0 * u,
                m + 38.0 * u,
                false,
                0.7,
            );
            nho(
                t,
                &format!("TC {:02}:{:02}:{:02}", (tt / 60.0) as i32, tt as i32 % 60, (tt.fract() * 30.0) as i32),
                w - m - 20.0 * u,
                m + 38.0 * u,
                true,
                0.7,
            );
            let (x0, x1, y) = (m + 20.0 * u, w - m - 20.0 * u, hh - m - 26.0 * u);
            let g = 6.0 * u;
            let b = (x1 - x0 - g * (n - 1) as f32) / n as f32;
            for j in 0..n {
                let x = x0 + j as f32 * (b + g);
                t.to(&pcn(x, y, b, 5.0 * u, 0.0), ID, fg.mo(0.22));
                let q = if j < i {
                    1.0
                } else if j == i {
                    kep(tg / 4.0)
                } else {
                    0.0
                };
                t.to(&pcn(x, y, b * q, 5.0 * u, 0.0), ID, if ac == fg { fg } else { ac });
            }
        }
        R::InMuc => {
            let m = w * 0.06;
            let c = 21.0 * u;
            t.to(
                &net_gian(P::Mono, c, &ten.to_uppercase().chars().take(30).collect::<String>(), m, 48.0 * u, 1.0 * u),
                ID,
                k.muc.mo(0.6),
            );
            let s = format!("{:02} / {:02}", i + 1, n);
            t.to(&net(P::Mono, c, &s, w - m - rong(P::Mono, c, &s), 48.0 * u), ID, k.nhan);
        }
        R::DangTruc => {
            let c = 24.0 * u;
            let m = w * 0.07;
            let s = format!("{:02}", i + 1);
            t.to(&net(P::Mono, c, &s, m, 96.0 * u), ID, h(0xa4a4ac));
            t.net(&pgap(&[(m + 46.0 * u, 88.0 * u), (m + 120.0 * u, 88.0 * u)]), ID, 1.6 * u, h(0xd0d0d6));
            t.to(
                &net(P::Mono, c, &ten.to_lowercase().chars().take(24).collect::<String>(), m + 136.0 * u, 96.0 * u),
                ID,
                h(0x6a6a72),
            );
        }
        R::MoXe => {
            let c = 22.0 * u;
            let m = w * 0.07;
            t.to(
                &net_gian(P::Mono, c, &ten.to_uppercase().chars().take(28).collect::<String>(), m, 96.0 * u, 2.0 * u),
                ID,
                h(0xa8b0b8),
            );
        }
        R::Dai => {
            let m = w * 0.07;
            let c = 34.0 * u;
            let s = format!("{}", i + 1);
            t.to(&net(P::PlayfairI, 92.0 * u, &s, m, hh * if kh.doc { 0.93 } else { 0.95 }), ID, k.muc);
            let r = rong(P::PlayfairI, 92.0 * u, &s);
            t.to(
                &net(P::PlayfairI, c, &format!("/{n}"), m + r + 14.0 * u, hh * if kh.doc { 0.93 } else { 0.95 }),
                ID,
                k.nhan,
            );
            t.net(
                &But::moi()
                    .m(m, hh * 0.945)
                    .q(m + r * 0.7, hh * 0.945 + 7.0 * u, m + r + 70.0 * u, hh * 0.945 - 2.0 * u)
                    .xong(),
                ID,
                3.0 * u,
                k.nhan,
            );
            t.net(&pgap(&[(m + r + 120.0 * u, hh * 0.945), (w * 0.62, hh * 0.945)]), ID, 2.4 * u, k.muc.mo(0.7));
        }
        _ => {}
    }
}
