//! Bố cục: từ kế hoạch một cảnh, đặt nhân vật, hình, chữ, số, biểu đồ lên sân khấu.
use crate::ba_d::*;
use crate::{
    canh::*,
    chu::P,
    chu_ve::*,
    co::{self, *},
    duong::*,
    hinh,
    kieu::*,
    loi_van::doc_so,
    mau::*,
    nguoi::{self, Nv},
    nhip::*,
    san::*,
    tam::*,
};
use std::rc::Rc;
const ID: Transform = Transform { sx: 1.0, kx: 0.0, ky: 0.0, sy: 1.0, tx: 0.0, ty: 0.0 };
pub fn dung_canh(s: &mut San) {
    let bc = if s.c.bo_cuc.is_empty() { "nhan_vat" } else { s.c.bo_cuc.as_str() };
    let n = s.c.hinh.len();
    // thiếu dữ liệu thì lùi về bố cục đơn giản hơn, không để khung trống
    let bc = match bc {
        "so_sanh" if n < 2 => "vat_the",
        "bieu_do" | "duong_di" if n < 2 || s.c.hinh.iter().all(|h| h.gt == 0.0) => {
            if n >= 2 {
                "nhieu_hinh"
            } else {
                "vat_the"
            }
        }
        "nhieu_hinh" | "chuoi" | "hanh_trinh" | "moc_thoi_gian" if n < 2 => "vat_the",
        "so_lon" if s.c.so.gt.trim().is_empty() => "chu_lon",
        "danh_sach" if n == 0 => "chu_lon",
        "anh" | "phong_to" if n == 0 => "nhan_vat",
        b => b,
    };
    let bc = if bc == "vat_the" && n == 0 { "nhan_vat" } else { bc };
    let lop = matches!(s.k.nen, Nen::Rieng(R::MoXe | R::DangTruc))
        && matches!(bc, "vat_the" | "nhieu_hinh" | "danh_sach" | "chuoi" | "phong_to");
    if lop {
        tung_lop(s);
        return phu_them(s);
    }
    match bc {
        "doi_thoai" => doi_thoai(s),
        "vat_the" => vat_the(s),
        "nhieu_hinh" => nhieu_hinh(s),
        "so_lon" => so_lon(s),
        "so_sanh" => so_sanh(s),
        "danh_sach" => danh_sach(s),
        "bieu_do" => bieu_do(s),
        "duong_di" => duong_di(s),
        "chu_lon" => chu_lon(s, false),
        "mo_man" => chu_lon(s, true),
        "ket" => chu_lon(s, true),
        "phong_to" => phong_to(s),
        "hanh_trinh" => hanh_trinh(s),
        "chuoi" => chuoi(s),
        "moc_thoi_gian" => moc_thoi_gian(s),
        "dam_dong" => dam_dong(s),
        "man_hinh" => man_hinh(s),
        "cong_thuc" => cong_thuc(s),
        "anh" => anh(s),
        _ => nhan_vat(s),
    }
    phu_them(s)
}
/// Món riêng của vài dạng: người dẫn ở góc, thẻ đếm ngày, nhãn chuyên mục
fn phu_them(s: &mut San) {
    let (kh, u) = (s.kh, s.kh.u);
    let k = s.k;
    if let Some(b) = k.ba {
        phu_ba(s, b);
    }
    if k.ma == "b5" && s.c.nguoi.is_empty() {
        let (x, y, c) = if kh.doc {
            (0.84 * kh.w, kh.h + 240.0 * u, 580.0 * u)
        } else {
            (0.92 * kh.w, kh.h + 170.0 * u, 390.0 * u)
        };
        s.nguoi(0, x, y, c, 0.0, true, "dung");
    }
    if matches!(k.ma, "sinh_ton" | "b4") && !s.c.so.gt.is_empty() && s.c.bo_cuc != "so_lon" {
        let t = if s.c.so.dv.contains('#') {
            s.c.so.dv.replace('#', &s.c.so.gt)
        } else {
            format!("{} {}", s.c.so.dv, s.c.so.gt)
        }
        .trim()
        .to_uppercase();
        let b = Rc::new(dung(
            k,
            P::Oswald,
            KC::Hop(ha(0x0a0d10, 0.82), k.nhan),
            h(0xf2ead8),
            k.nhan,
            &t,
            &s.c.so.gt,
            0.5 * kh.w,
            90.0 * u,
            50.0 * u,
            1.14,
            false,
            u,
        ));
        let (x, y) = (0.06 * kh.w + b.rong / 2.0, if kh.doc { 92.0 } else { 60.0 } * u);
        s.khoi(b, x, y, 0.0, Vao::Mo, false);
    }
    if k.ma == "tin_30" {
        let t = match s.da.ngu.as_str() {
            "en" => "LAST 30 DAYS",
            "zh" => "近30天",
            _ => "30 NGÀY QUA",
        };
        let b = Rc::new(dung(
            k,
            P::Paytone,
            KC::Hop(k.nhan, k.muc),
            TRANG,
            TRANG,
            t,
            "",
            0.6 * kh.w,
            80.0 * u,
            34.0 * u,
            1.2,
            false,
            u,
        ));
        let (x, y) = (0.06 * kh.w + b.rong / 2.0, if kh.doc { 96.0 } else { 58.0 } * u);
        s.khoi(b, x, y, 0.0, Vao::Mo, false);
    }
}
fn co_nhan(s: &San) -> f32 {
    let c = s.k.phu.co * 0.86;
    if s.kh.doc {
        c
    } else {
        c * 0.82
    }
}
fn nhan_vat(s: &mut San) {
    let v = s.tieu_de();
    let (kh, u) = (s.kh, s.kh.u);
    let n = s.c.nguoi.len().clamp(1, 3);
    let m = s.c.hinh.len().min(3);
    let g = kh.g + 60.0 * u;
    let cao = (g - v.y0).max(300.0 * u);
    let k = s.k.ng.dau.max(1.0);
    let ds: Vec<HinhDat> = s.c.hinh.iter().take(3).cloned().collect();
    let luc = s.cac_luc(m);
    let cn = co_nhan(s) * 0.92;
    let sz = |t: f32| (t * u / k.sqrt()).min(cao * 0.93 / k);
    let w = kh.w;
    let o: Vec<(f32, f32, f32)>; // tâm và cỡ của các hình
    match n {
        1 => {
            let (x, sp) = if m == 0 {
                (0.5, sz(if kh.doc { 860.0 } else { 660.0 }))
            } else if kh.ngang {
                (0.3, sz(620.0))
            } else {
                (0.28, sz(if kh.doc { 720.0 } else { 560.0 }))
            };
            let d = if m > 0 { "chi" } else { "dung" };
            s.nguoi(0, x * w, g, sp, 0.0, false, d);
            let (cx, h0) = (if kh.ngang { 0.66 } else { 0.71 } * w, cao - 120.0 * u);
            let c = (if kh.doc { 440.0 } else { 400.0 } * u).min(h0 * 0.8);
            let y0 = g - sp * 0.62;
            o = match m {
                1 => vec![(cx, y0.min(g - c * 0.66 - 60.0 * u), c)],
                2 => {
                    if kh.ngang {
                        vec![(0.56 * w, y0, c * 0.8), (0.79 * w, y0, c * 0.8)]
                    } else {
                        vec![(cx + 40.0 * u, g - h0 * 0.78, c * 0.66), (cx - 30.0 * u, g - h0 * 0.26, c * 0.66)]
                    }
                }
                3 => {
                    if kh.ngang {
                        vec![(0.52 * w, y0, c * 0.66), (0.69 * w, y0, c * 0.66), (0.86 * w, y0, c * 0.66)]
                    } else {
                        vec![
                            (cx - 40.0 * u, g - h0 * 0.86, c * 0.52),
                            (cx + 90.0 * u, g - h0 * 0.52, c * 0.52),
                            (cx - 40.0 * u, g - h0 * 0.18, c * 0.52),
                        ]
                    }
                }
                _ => vec![],
            };
        }
        2 => {
            let sp = sz(if kh.doc { 640.0 } else { 560.0 }).min(if m > 0 { cao * 0.7 } else { cao });
            let d = if kh.ngang { 0.2 } else { 0.25 };
            s.nguoi(0, (0.5 - d) * w, g, sp, 0.0, false, "dung");
            s.nguoi(1, (0.5 + d) * w, g, sp, 0.0, true, "khoanh_tay");
            let c = (cao - sp * 0.95).clamp(170.0 * u, 360.0 * u);
            let y = (v.y0 + c * 0.5).min(g - sp - c * 0.1);
            o = (0..m)
                .map(|i| {
                    (
                        (0.5 + (i as f32 - (m as f32 - 1.0) / 2.0) * if kh.ngang { 0.18 } else { 0.27 }) * w,
                        y,
                        c * if m > 2 { 0.78 } else { 1.0 },
                    )
                })
                .collect();
        }
        _ => {
            let sp = sz(if kh.doc { 540.0 } else { 520.0 }).min(if m > 0 { cao * 0.66 } else { cao });
            for (i, x) in [0.2, 0.8, 0.5].into_iter().enumerate() {
                s.nguoi(
                    i,
                    x * w,
                    g + if i == 2 { 26.0 * u } else { 0.0 },
                    sp * if i == 2 { 1.08 } else { 1.0 },
                    0.0,
                    i == 1,
                    "dung",
                );
            }
            let c = (cao - sp).clamp(150.0 * u, 300.0 * u);
            o = (0..m).map(|i| ((0.5 + (i as f32 - (m as f32 - 1.0) / 2.0) * 0.26) * w, v.y0 + c * 0.45, c)).collect();
        }
    }
    for (i, h) in ds.iter().enumerate() {
        let (x, y, c) = o[i];
        if s.vat(&h.e, x, y, c, luc[i], Lac::Noi, 0.0) {
            s.nhan(&h.chu, x, y + c * 0.55, 0.44 * w, cn, luc[i], i);
        }
    }
}
/// Bong bóng lời nói có đuôi chỉ xuống người nói
fn bong_bong(s: &mut San, t: &str, x: f32, y: f32, w: f32, luc: f32, het: f32, duoi: f32) -> f32 {
    let (k, u) = (s.k, s.kh.u);
    let q = co::the(k);
    let p = k.phu.p;
    let b = dung(
        k,
        p,
        KC::Tran,
        q.chu,
        q.nhan,
        t,
        "",
        w - 70.0 * u,
        260.0 * u,
        (k.phu.co * 1.12 * u).min(70.0 * u).max(46.0 * u),
        1.16,
        false,
        u,
    );
    let (bw, bh) = (b.rong + 70.0 * u, b.cao + 46.0 * u);
    let le = 60.0 * u;
    let mut a = Tam::moi((bw + 2.0 * le) as i32, (bh + 2.0 * le) as i32);
    a.aa = k.hau.diem == 0;
    let tx = le + bw * duoi;
    let dn = pdg(&[
        (tx - 24.0 * u, le + bh - 6.0 * u),
        (tx + 24.0 * u, le + bh - 6.0 * u),
        (tx + if duoi < 0.5 { -26.0 } else { 26.0 } * u, le + bh + 44.0 * u),
    ]);
    if q.lw > 0.0 {
        a.net(&dn, ID, q.lw * u * 2.0, q.vien);
    }
    ve_the(&mut a, k, &q, le, le, bw, bh, u, bam_chu(t) % 99);
    a.to(&dn, ID, q.nen);
    a.dan(&b.t, (le + bw / 2.0 - b.t.w as f32 / 2.0) as i32, (le + bh / 2.0 - b.t.h as f32 / 2.0) as i32, 1.0);
    s.them(move |t, l| {
        let q = l.t - luc;
        if q < 0.0 || l.t > het {
            return;
        }
        let p = bat(kep(q / 0.32)).max(0.05) * (1.0 - 0.4 * kep((l.t - het + 0.15) / 0.15));
        let (px, py) = l.q.p(x, y + bh / 2.0);
        t.dat_nhanh(&a, dat_tr(&a, px, py, p * l.q.z, 0.0), kep(q / 0.08) * kep((het - l.t) / 0.12));
    });
    bh
}
fn doi_thoai(s: &mut San) {
    let v = s.tieu_de();
    let (kh, u) = (s.kh, s.kh.u);
    let g = kh.g + 60.0 * u;
    let cao = g - v.y0;
    let sp = (if kh.doc { 780.0 } else { 560.0 } * u / s.k.ng.dau.max(1.0).sqrt()).min(cao * 0.66);
    s.nguoi(0, 0.24 * kh.w, g, sp, 0.0, false, "dung");
    s.nguoi(1, 0.76 * kh.w, g, sp, 0.0, true, "dung");
    let ds: Vec<(String, usize)> = if s.c.hinh.iter().any(|h| !h.chu.is_empty()) {
        s.c.hinh
            .iter()
            .filter(|h| !h.chu.is_empty())
            .enumerate()
            .map(|(i, h)| (h.chu.clone(), if h.gt >= 1.0 { h.gt as usize - 1 } else { i } % 2))
            .collect()
    } else {
        vec![(s.c.loi.clone(), s.c.nguoi.iter().position(|n| co_noi(&n.noi)).unwrap_or(0) % 2)]
    };
    let luc = s.cac_luc(ds.len());
    for (i, (t, ai)) in ds.iter().enumerate() {
        let het = ds.iter().enumerate().skip(i + 1).find(|(_, d)| d.1 == *ai).map(|(j, _)| luc[j]).unwrap_or(99.0);
        let w = kh.w * if kh.doc { 0.62 } else { 0.42 };
        let x = kh.w
            * if *ai == 0 {
                if kh.doc {
                    0.37
                } else {
                    0.28
                }
            } else if kh.doc {
                0.63
            } else {
                0.72
            };
        let y = g
            - sp * s.k.ng.dau.max(1.0)
            - if kh.doc {
                if *ai == 0 {
                    400.0
                } else {
                    210.0
                }
            } else {
                190.0
            } * u;
        bong_bong(s, t, x, y.max(v.y0), w, luc[i], het, if *ai == 0 { 0.24 } else { 0.76 });
    }
}
fn vat_the(s: &mut San) {
    let v = s.tieu_de();
    let (kh, u) = (s.kh, s.kh.u);
    let h = s.c.hinh[0].clone();
    let co_nguoi = !s.c.nguoi.is_empty();
    let cn = co_nhan(s) * 1.1;
    let day = if co_nguoi { kh.g + 60.0 * u } else { v.y1 };
    let cao = day - v.y0;
    let nh = if h.chu.is_empty() { 0.0 } else { cn * 1.6 * u };
    let c = (if kh.doc { 640.0 } else { 520.0 } * u).min((cao - nh) * 0.94).min(kh.w * 0.62);
    let x = if co_nguoi {
        if kh.ngang {
            0.56
        } else {
            0.6
        }
    } else {
        0.5
    } * kh.w;
    let y = v.y0 + (cao - nh) * 0.5;
    let luc = s.luc(0, 1).min(0.5);
    s.vang(x, y, c * 0.6, luc);
    s.vat(&h.e, x, y, c, luc, Lac::Noi, 0.0);
    s.nhan(&h.chu, x, y + c * 0.56, 0.8 * kh.w, cn, luc, 0);
    if co_nguoi {
        let sp = (430.0 * u).min(cao * 0.72);
        s.nguoi(0, 0.17 * kh.w, day, sp, 0.15, false, "chi");
    }
    for i in 1..s.c.hinh.len().min(4) {
        let e = s.c.hinh[i].clone();
        let l = s.luc(i, s.c.hinh.len());
        let (dx, dy) = [(0.62, -0.5), (0.66, 0.42), (-0.64, -0.46)][i - 1];
        let r = c * 0.72;
        if co_nguoi && dx < 0.0 {
            continue;
        }
        let (px, py) = (x + dx * r, y + dy * r);
        s.vat(&e.e, px.min(kh.w - c * 0.16), py, c * 0.3, l, Lac::Lac, 0.0);
    }
}
fn the_nao(k: &Kieu) -> bool {
    matches!(k.ma, "sp_sang" | "sp_toi" | "in_muc" | "do_thi" | "b1" | "a2" | "ve_tay" | "b9" | "vi_sao")
}
fn nhieu_hinh(s: &mut San) {
    let v = s.tieu_de();
    let u = s.kh.u;
    let n = s.c.hinh.len().min(6);
    let luc = s.cac_luc(n);
    let o = if s.kh.doc && n == 2 {
        let (w, h) = (v.w(), v.h());
        vec![
            (v.cx() - 0.17 * w, v.y0 + 0.26 * h, 0.62 * w, 0.5 * h),
            (v.cx() + 0.17 * w, v.y0 + 0.75 * h, 0.62 * w, 0.5 * h),
        ]
    } else {
        o_luoi(&v, n, s.kh.doc)
    };
    let cn = co_nhan(s) * if n > 4 { 0.84 } else { 1.0 };
    let the = the_nao(s.k);
    let ds: Vec<HinhDat> = s.c.hinh.iter().take(n).cloned().collect();
    for (i, h) in ds.iter().enumerate() {
        let (x, y, w, ch) = o[i];
        let (w, ch) = (w - 24.0 * u, (ch - 24.0 * u).min(560.0 * u));
        let nh = if h.chu.is_empty() { 0.0 } else { cn * 1.45 * u };
        let c = (w * 0.78).min((ch - nh) * if the { 0.8 } else { 0.95 }).min(420.0 * u);
        let yy = y - nh / 2.0;
        if the {
            let cw = w.min(c * 1.9).max(w * 0.9);
            s.the(x - cw / 2.0, y - ch / 2.0, cw, ch, luc[i], false);
        }
        s.vat(
            &h.e,
            x,
            yy,
            c,
            luc[i] + if the { 0.08 } else { 0.0 },
            Lac::Noi,
            if the { 0.0 } else { (i as f32 % 2.0 - 0.5) * 0.08 },
        );
        s.nhan(&h.chu, x, yy + c * 0.52, w, cn, luc[i], i);
    }
}
fn phan_tram(s: &San) -> Option<f32> {
    let so = &s.c.so;
    let g = doc_so(&so.gt)?;
    (so.gt.contains('%')
        || so.dv.trim().starts_with('%')
        || so.dv.to_lowercase().starts_with("phần trăm")
        || so.dv.to_lowercase().starts_with("percent"))
    .then_some(g / 100.0)
    .filter(|p| *p > 0.0 && *p <= 1.0)
}
fn so_lon(s: &mut San) {
    let v = s.tieu_de();
    let (k, kh, u) = (s.k, s.kh, s.kh.u);
    let so = s.c.so.clone();
    let luc = s.m.luc(&so.gt, 0, 1).min(s.m.dai * 0.5).min(0.8);
    let e = s.c.hinh.first().map(|h| h.e.clone());
    let co_hinh = e.as_ref().map(|e| hinh::lay(e).is_some()).unwrap_or(false);
    let co_nguoi = !s.c.nguoi.is_empty();
    let lau = (s.m.dai * 0.35).clamp(0.6, 1.3);
    let dv = so.dv.trim().to_string();
    let cs = if kh.doc { 330.0 } else { 260.0 } * u;
    if let Some(p) = phan_tram(s) {
        let r = (v.w().min(v.h()) * 0.4).min(330.0 * u);
        let (x, y) = (
            if kh.ngang && co_hinh { 0.36 * kh.w } else { v.cx() },
            v.cy() - if co_hinh && !kh.ngang { 40.0 * u } else { 0.0 },
        );
        vong_tron(s, x, y, r, p, luc, lau);
        let t = if so.gt.contains('%') { so.gt.clone() } else { format!("{}%", so.gt) };
        s.so(&t, x, y, r * 1.5, r * 0.72, luc, lau, Some(if s.canh_nen() { s.chu } else { s.nhan }));
        if co_hinh {
            let (px, py, c) = if kh.ngang { (0.68 * kh.w, y, r * 1.3) } else { (x + r * 0.92, y - r * 0.92, r * 0.72) };
            s.vat(&e.unwrap(), px, py, c, luc + 0.2, Lac::Lac, 0.0);
        }
        let d = dv.trim_start_matches('%').trim().to_string();
        s.nhan(&d, x, y + r * 1.2, 0.8 * kh.w, co_nhan(s) * 1.15, luc, 0);
        return;
    }
    if matches!(k.nen, Nen::Rieng(R::DoThi)) {
        let y = if kh.doc { 0.26 } else { 0.24 } * kh.h;
        let b = crate::chu::vua(P::Bvp9, &so.gt, 0.8 * kh.w, cs * 1.3, cs, 1.1, 60.0 * u);
        s.so(&so.gt, 0.08 * kh.w + b.rong / 2.0, y, 0.84 * kh.w, cs, 0.05, s.m.dai * 0.8, Some(k.muc));
        let c = Rc::new(dung(
            k,
            P::Bvp6,
            KC::Tran,
            h(0x6a6e76),
            k.nhan2,
            &dv,
            "",
            0.8 * kh.w,
            120.0 * u,
            58.0 * u,
            1.2,
            true,
            u,
        ));
        let (w, yy) = (c.rong, y + b.cao * 0.62 + c.cao / 2.0);
        s.khoi(c, 0.08 * kh.w + w / 2.0, yy, 0.2, Vao::Mo, false);
        if let Some(e) = e {
            s.vat(&e, 0.84 * kh.w, if kh.doc { 0.7 } else { 0.24 } * kh.h, 210.0 * u, 0.5, Lac::Noi, 0.0);
        }
        return;
    }
    let g = kh.g + 60.0 * u;
    let (x, mut y) = (if kh.ngang && (co_hinh || co_nguoi) { 0.62 * kh.w } else { v.cx() }, v.cy());
    if co_hinh {
        let c = if kh.ngang { (v.h() * 0.8).min(420.0 * u) } else { (v.h() * 0.46).min(400.0 * u) };
        let (px, py) = if kh.ngang { (0.25 * kh.w, v.cy()) } else { (x, v.y0 + c * 0.52) };
        s.vang(px, py, c * 0.58, 0.05);
        s.vat(&e.unwrap(), px, py, c, 0.08, Lac::Noi, 0.0);
        if !kh.ngang {
            y = v.y0 + c * 1.08 + (v.y1 - v.y0 - c * 1.08) * 0.42;
        }
    } else if co_nguoi {
        let sp = (v.h() * 0.62).min(520.0 * u);
        s.nguoi(0, if kh.ngang { 0.25 * kh.w } else { 0.5 * kh.w }, g, sp, 0.0, false, "gio_tay");
        if !kh.ngang {
            y = v.y0 + (g - sp - v.y0) * 0.45;
        }
    }
    let con = (v.y1 - y) * 2.0;
    let c = cs.min(con.max(200.0 * u) * 0.8);
    s.so(&so.gt, x, y, if kh.ngang && (co_hinh || co_nguoi) { 0.6 } else { 0.86 } * kh.w, c, luc, lau, None);
    s.nhan(&dv, x, y + c * 0.56, 0.86 * kh.w, co_nhan(s) * 1.2, luc, 0);
}
fn vong_tron(s: &mut San, x: f32, y: f32, r: f32, p: f32, luc: f32, lau: f32) {
    let (k, u) = (s.k, s.kh.u);
    let (m, v) = s.net_mau();
    let nen = if s.canh_nen() { ha(0x000000, 0.3) } else { s.chu.mo(0.14) };
    let mau = if k.chat == Chat::Net {
        k.muc
    } else if s.canh_nen() {
        m
    } else if matches!(k.nen, Nen::Rieng(R::ChuDong)) {
        s.nhan
    } else {
        k.nhan2
    };
    let w = if k.chat == Chat::Net { 5.0 * u } else { r * 0.2 };
    s.them(move |t, l| {
        let q = l.t - luc;
        if q < 0.0 {
            return;
        }
        let a = ra(kep(q / lau));
        let (px, py) = l.q.p(x, y);
        let r = r * l.q.z * bat(kep(q / 0.3)).max(0.1);
        let c = |t0: f32, t1: f32| {
            let d = But::moi().cung(px, py, r, r, -PI / 2.0 + TAU * t0, -PI / 2.0 + TAU * t1, 0.0).xong();
            if k.run > 0.0 {
                d.as_ref().and_then(|p| run(p, k.run * u * 1.4, 40.0 * u, 4))
            } else {
                d
            }
        };
        if let Some(v) = v {
            t.net(&c(0.0, 1.0), ID, w + 12.0 * u, v);
        }
        t.net(&c(0.0, 1.0), ID, w, nen);
        if v.is_some() {
            t.net(&c(0.0, 1.0), ID, w, ha(0xffffff, 0.35));
        }
        t.net_k(&c(0.0, (p * a).max(0.002)), ID, w, mau, true);
    });
}
fn so_sanh(s: &mut San) {
    let v = s.tieu_de();
    let (k, kh, u) = (s.k, s.kh, s.kh.u);
    let ds: Vec<HinhDat> = s.c.hinh.iter().take(2).cloned().collect();
    let luc = s.cac_luc(2);
    let gap = 40.0 * u;
    let w = (v.w() - gap) / 2.0;
    let ch = v.h().min(760.0 * u);
    let y0 = v.cy() - ch / 2.0;
    let cn = co_nhan(s) * 1.05;
    let so = ds.iter().any(|h| h.gt != 0.0);
    let ln = ds.iter().map(|h| h.gt.abs()).fold(0.0, f32::max).max(0.001);
    let mang = matches!(k.chat, Chat::Net | Chat::Bong) || the_nao(k) || k.chat == Chat::But;
    for (i, h) in ds.iter().enumerate() {
        let x0 = v.x0 + i as f32 * (w + gap);
        let cx = x0 + w / 2.0;
        let l = luc[i];
        if s.ba.is_some() {
            let nh = if h.chu.is_empty() { 0.0 } else { cn * 1.5 * u } + if so { cn * 1.5 * u } else { 0.0 };
            let mut c = (w * 0.8).min((ch - nh) * 0.8).min(400.0 * u);
            if so {
                c *= 0.72 + 0.28 * (h.gt.abs() / ln).sqrt();
            }
            let cy = y0 + (ch - nh) * 0.5;
            let y1 = cy + c * 0.56;
            s.ba.as_mut().unwrap().cot.push(DatCot {
                x: cx,
                y: y1 + 34.0 * u,
                w: w * 0.8,
                h: 34.0 * u,
                mau: if i == 0 { k.nhan } else { k.nhan2 },
                luc: if i == 0 { 0.05 } else { l.min(0.6) },
            });
        } else if mang {
            s.the(x0, y0, w, ch, if i == 0 { 0.05 } else { l.min(0.6) }, false);
        } else {
            let m = if i == 0 { k.nhan } else { k.nhan2 };
            let dam = s.canh_nen();
            let l0 = if i == 0 { 0.05 } else { l.min(0.6) };
            s.them(move |t, lu| {
                let q = ra(kep((lu.t - l0) / 0.4));
                if q <= 0.0 {
                    return;
                }
                let c = ch * q;
                let (px, py) = lu.q.p(x0, y0 + (ch - c));
                let d = pcn(px, py, w * lu.q.z, c * lu.q.z, if k.hau.diem > 0 { 0.0 } else { 34.0 * u });
                let d = if k.run > 0.0 || matches!(k.chat, Chat::Giay | Chat::Vox) {
                    d.as_ref().and_then(|p| run(p, 3.0 * u, 60.0 * u, 9 + i as u32))
                } else {
                    d
                };
                if matches!(k.chat, Chat::Giay | Chat::Vox) {
                    do_bong(t, &d, ID, 0.0, 8.0 * u, 12.0 * u, ha(0x28190f, 0.4));
                }
                t.to(&d, ID, m.mo(if dam { 0.8 } else { 0.9 }));
                if k.lw[2] > 0.0 {
                    t.net(&d, ID, k.lw[2] * u, k.muc);
                }
            });
        }
        let nh = if h.chu.is_empty() { 0.0 } else { cn * 1.5 * u } + if so { cn * 1.5 * u } else { 0.0 };
        let mut c = (w * 0.8).min((ch - nh) * 0.8).min(400.0 * u);
        if so {
            c *= 0.72 + 0.28 * (h.gt.abs() / ln).sqrt();
        }
        let cy = y0 + (ch - nh) * 0.5;
        s.vat(&h.e, cx, cy, c, l, Lac::Noi, 0.0);
        let mut y = y0 + ch - nh - 10.0 * u;
        if so {
            let t = so_gon(h.gt);
            s.so(
                &t,
                cx,
                y + cn * 0.7 * u,
                w * 0.8,
                cn * 1.7 * u,
                l,
                0.7,
                if s.ba.is_some() {
                    Some(TRANG)
                } else if mang {
                    None
                } else {
                    Some(if s.canh_nen() { TRANG } else { k.muc })
                },
            );
            y += cn * 1.5 * u;
        }
        let the = if i == 0 { k.nhan } else { k.nhan2 };
        let mc = if s.ba.is_none() && !mang && !s.canh_nen() {
            Some(if the.sang() > 0.55 { DEN } else { TRANG })
        } else {
            None
        };
        s.nhan_mau(&h.chu, cx, y, w * 0.94, cn, l, i, mc);
    }
    let b = Rc::new(dung(
        k,
        if k.chu.p == P::Cormo { P::LoraI } else { k.chu.p },
        KC::Hop(
            if k.nen == Nen::Toi || k.chat == Chat::Net { k.giay } else { k.muc },
            if k.muc.sang() < 0.4 { TRANG } else { k.muc },
        ),
        if k.nen == Nen::Toi || (k.chat == Chat::Net && k.giay.sang() < 0.5) || k.muc.sang() < 0.5 {
            TRANG
        } else {
            DEN
        },
        TRANG,
        "VS",
        "",
        300.0 * u,
        110.0 * u,
        64.0 * u,
        1.1,
        false,
        u,
    ));
    let l = luc[1].min(0.7);
    s.khoi(b, v.cx(), v.cy() - 40.0 * u, l, Vao::Bat, true);
    let _ = kh;
}
/// Viết số gọn: bỏ phần lẻ thừa, thêm dấu nhóm nghìn, theo cách viết của ngôn ngữ đang dùng
pub fn so_gon(x: f32) -> String {
    let (le, nhom) = if crate::loi_van::so_kieu_anh() { ('.', ',') } else { (',', '.') };
    if x.abs() < 1000.0 {
        let n = if (x - x.round()).abs() < 0.005 {
            format!("{}", x.round() as i64)
        } else if x.abs() < 0.1 {
            format!("{x:.2}")
        } else {
            format!("{x:.1}")
        };
        return n.replace('.', &le.to_string());
    }
    let c: Vec<char> = format!("{}", x.abs().round() as i64).chars().collect();
    let mut o = String::from(if x < 0.0 { "-" } else { "" });
    for (i, d) in c.iter().enumerate() {
        if i > 0 && (c.len() - i) % 3 == 0 {
            o.push(nhom)
        }
        o.push(*d)
    }
    o
}
fn danh_sach(s: &mut San) {
    let v = s.tieu_de();
    let (k, u) = (s.k, s.kh.u);
    let n = s.c.hinh.len().min(6);
    let luc = s.cac_luc(n);
    let ds: Vec<HinhDat> = s.c.hinh.iter().take(n).cloned().collect();
    let gap = 18.0 * u;
    let cao = ((v.h() - gap * (n - 1) as f32) / n as f32).min(if s.kh.doc { 176.0 } else { 140.0 } * u);
    let w = v.w().min(1240.0 * u);
    let x0 = v.cx() - w / 2.0;
    let tong = cao * n as f32 + gap * (n - 1) as f32;
    let y0 = v.y0 + ((v.h() - tong) / 2.0).max(0.0);
    let q = co::the(k);
    let tran = matches!(k.chat, Chat::Net) || matches!(k.nen, Nen::Rieng(R::ChuDong));
    for (i, h) in ds.iter().enumerate() {
        let y = y0 + i as f32 * (cao + gap);
        if !tran {
            s.the(x0, y, w, cao, luc[i], false);
        } else {
            let (m, l) = (s.chu.mo(0.35), luc[i]);
            s.them(move |t, lu| {
                let p = ra(kep((lu.t - l) / 0.5));
                if p > 0.0 {
                    t.net_k(&pgap(&[(x0, y + cao), (x0 + w * p, y + cao)]), ID, 1.6 * u, m, false);
                }
            });
        }
        let c = cao * 0.76;
        let xc = x0 + cao * 0.62;
        let co_hinh = s.vat(&h.e, xc, y + cao / 2.0, c, luc[i] + 0.06, Lac::Khong, 0.0);
        let mc = if tran { s.chu } else { q.chu };
        if !co_hinh {
            let b = Rc::new(dung(
                k,
                k.chu.p,
                KC::Tran,
                if tran { s.nhan } else { q.nhan },
                q.nhan,
                &format!("{}", i + 1),
                "",
                cao,
                cao,
                cao * 0.56,
                1.0,
                false,
                u,
            ));
            s.khoi(b, xc, y + cao / 2.0, luc[i] + 0.06, Vao::Bat, true);
        }
        let xt = x0 + cao * 1.2;
        let b = Rc::new(dung(
            k,
            k.phu.p,
            KC::Tran,
            mc,
            if tran { s.nhan } else { q.nhan },
            &doi_hoa(&h.chu, k.phu.hoa),
            "",
            w - cao * 1.35,
            cao * 0.84,
            (k.phu.co * u).min(cao * 0.42),
            1.12,
            true,
            u,
        ));
        let r = b.rong;
        s.khoi(b, xt + r / 2.0, y + cao / 2.0, luc[i] + 0.1, if k.vao == Vao::Roi { Vao::Mo } else { k.vao }, true);
    }
}
fn bieu_do(s: &mut San) {
    let v = s.tieu_de();
    let (k, u) = (s.k, s.kh.u);
    let n = s.c.hinh.len().min(6);
    let ds: Vec<HinhDat> = s.c.hinh.iter().take(n).cloned().collect();
    let luc = s.cac_luc(n);
    let cn = co_nhan(s) * if n > 4 { 0.68 } else { 0.86 };
    let cw = v.w() / n as f32;
    let day = v.y1 - cn * 2.1 * u;
    let anh = (cw * 0.86).min(210.0 * u);
    let hm = (day - v.y0 - anh - cn * 1.7 * u).max(120.0 * u);
    let ln = ds.iter().map(|h| h.gt.abs()).fold(0.0, f32::max).max(1e-3);
    let w = (cw * 0.56).min(180.0 * u);
    let (m, vi) = s.net_mau();
    let nut = ds.iter().enumerate().max_by(|a, b| a.1.gt.total_cmp(&b.1.gt)).map(|x| x.0).unwrap_or(0);
    let dv = s.c.so.dv.clone();
    let chu = s.chu;
    let (x0, x1) = (v.x0, v.x1);
    let tm = if s.canh_nen() { m } else { chu.mo(0.6) };
    if s.ba.is_none() {
        s.them(move |t, l| {
            let p = ra(kep(l.t / 0.5));
            let (a, b) = (l.q.p(x0, day), l.q.p(x0 + (x1 - x0) * p, day));
            if let Some(vi) = vi {
                t.net(&pgap(&[a, b]), ID, 13.0 * u, vi);
            }
            t.net(&pgap(&[a, b]), ID, if k.chat == Chat::Net { 2.0 } else { 5.0 } * u, tm);
        });
    }
    for (i, h) in ds.iter().enumerate() {
        let x = v.x0 + cw * (i as f32 + 0.5);
        let c = (h.gt.abs() / ln).max(0.02) * hm;
        let l0 = luc[i];
        let mau = if i == nut {
            if matches!(k.nen, Nen::Rieng(R::ChuDong)) {
                s.nhan
            } else {
                k.nhan2
            }
        } else if matches!(k.nen, Nen::Rieng(R::ChuDong)) {
            chu.mo(0.55)
        } else if k.nhan.sang() > 0.93 && !s.canh_nen() || k.ma == "do_thi" {
            h2(0xc4cad2)
        } else {
            k.nhan
        };
        let net = k.chat == Chat::Net;
        let muc = k.muc;
        if let Some(b3) = &mut s.ba {
            b3.cot.push(DatCot { x, y: day, w, h: c, mau, luc: l0 });
        } else {
            s.them(move |t, l| {
                let q = l.t - l0;
                if q < 0.0 {
                    return;
                }
                let p = if k.vao == Vao::Bat { bat(kep(q / 0.6)) } else { ra(kep(q / 0.8)) }.max(0.01);
                let a = l.q.p(x - w / 2.0, day - c * p);
                let d = pcn4(
                    a.0,
                    a.1,
                    w * l.q.z,
                    c * p * l.q.z,
                    if k.hau.diem > 0 || net || matches!(k.chat, Chat::Giay | Chat::Vox) {
                        [0.0; 4]
                    } else {
                        [16.0 * u, 16.0 * u, 0.0, 0.0]
                    },
                );
                let d =
                    if k.run > 0.0 { d.as_ref().and_then(|p| run(p, k.run * u, 40.0 * u, i as u32 + 3)) } else { d };
                if net {
                    t.to(
                        &d,
                        ID,
                        if k.ma == "toan" {
                            mau.mo(0.35)
                        } else if i == nut {
                            muc.mo(0.35)
                        } else {
                            muc.mo(0.06)
                        },
                    );
                    t.net(&d, ID, 2.0 * u, if k.ma == "toan" { mau } else { muc });
                    return;
                }
                if matches!(k.chat, Chat::Giay | Chat::Vox) {
                    do_bong(t, &d, ID, 3.0 * u, 5.0 * u, 9.0 * u, ha(0x28190f, 0.4));
                }
                co::chat(t, k, &d, ID, mau, false, u);
                if k.lw[2] > 0.0 {
                    t.net(&d, ID, k.lw[2] * u, muc);
                }
            });
        }
        let t = if dv.trim() == "%" { format!("{}%", so_gon(h.gt)) } else { so_gon(h.gt) };
        s.so(
            &t,
            x,
            day - c - cn * 0.8 * u,
            cw * 0.96,
            cn * 1.4 * u,
            l0,
            0.6,
            Some(if s.canh_nen() { TRANG } else { chu }),
        );
        if !h.e.is_empty() {
            s.vat(&h.e, x, day - c - cn * 1.5 * u - anh * 0.5, anh, l0 + 0.25, Lac::Noi, 0.0);
        }
        s.nhan(&h.chu, x, day + 12.0 * u, cw * 0.97, cn, l0, i);
    }
    if !dv.trim().is_empty() && dv.trim() != "%" {
        let y = v.y1 + 6.0 * u;
        let _ = y;
    }
}
fn h2(x: u32) -> Mau {
    h(x)
}
fn duong_di(s: &mut San) {
    let v = s.tieu_de();
    let (k, u) = (s.k, s.kh.u);
    let n = s.c.hinh.len().min(8);
    let ds: Vec<HinhDat> = s.c.hinh.iter().take(n).cloned().collect();
    let cn = co_nhan(s) * if n > 4 { 0.62 } else { 0.78 };
    let (lo, hi) = ds.iter().fold((f32::MAX, f32::MIN), |a, h| (a.0.min(h.gt), a.1.max(h.gt)));
    let d = (hi - lo).max(1e-3);
    let dinh = ds.iter().enumerate().any(|(i, h)| (i == 0 || i + 1 == n) && !h.e.is_empty() && h.gt > lo + d * 0.5);
    let (x0, x1, y0, y1) = (
        v.x0 + 40.0 * u,
        v.x1 - 60.0 * u,
        v.y0 + if dinh { (cn * 1.8 + 160.0) * u } else { 130.0 * u },
        v.y1 - cn * 2.2 * u,
    );
    let y1 = y1.min(y0 + 720.0 * u);
    let p: Vec<(f32, f32)> = ds
        .iter()
        .enumerate()
        .map(|(i, h)| (lerp(x0, x1, i as f32 / (n - 1) as f32), lerp(y1, y0, (h.gt - lo) / d * 0.94 + 0.03)))
        .collect();
    let (m, vi) = s.net_mau();
    let mau = if matches!(k.nen, Nen::Rieng(R::ChuDong)) {
        s.nhan
    } else if s.canh_nen() || k.chat == Chat::Net {
        m
    } else {
        k.nhan2
    };
    let nen = if s.canh_nen() { ha(0xffffff, 0.35) } else { s.chu.mo(0.16) };
    let lau = (s.m.dai * 0.62).max(0.9);
    let q = p.clone();
    let day = v.x0;
    s.them(move |t, l| {
        for j in 0..4 {
            let y = lerp(y1, y0, j as f32 / 3.0);
            let (a, b) = (l.q.p(day, y), l.q.p(x1 + 50.0 * u, y));
            t.net(&pgap(&[a, b]), ID, if j == 0 { 3.0 } else { 1.6 } * u, nen);
        }
        let pr = em(kep((l.t - 0.2) / lau));
        if pr <= 0.0 {
            return;
        }
        let f = pr * (q.len() - 1) as f32;
        let i = (f as usize).min(q.len() - 2);
        let e = (lerp(q[i].0, q[i + 1].0, f - i as f32), lerp(q[i].1, q[i + 1].1, f - i as f32));
        let mut r: Vec<(f32, f32)> = q[..=i].iter().map(|a| l.q.p(a.0, a.1)).collect();
        let e = l.q.p(e.0, e.1);
        r.push(e);
        let d = pgap(&r);
        let d = if k.run > 0.0 { d.as_ref().and_then(|p| run(p, k.run * u, 40.0 * u, 5)) } else { d };
        let mut nd = r.clone();
        nd.push((e.0, l.q.p(0.0, y1).1));
        nd.push((r[0].0, l.q.p(0.0, y1).1));
        t.to(&pdg(&nd), ID, mau.mo(0.14));
        let w = if k.chat == Chat::Net { 3.0 } else { 12.0 } * u;
        if let Some(vi) = vi {
            t.net(&d, ID, w + 10.0 * u, vi);
        }
        t.net(&d, ID, w, mau);
        for a in &r[..r.len() - 1] {
            t.to(&pvong(a.0, a.1, w * 1.05), ID, vi.unwrap_or(mau));
            t.to(&pvong(a.0, a.1, w * 0.62), ID, TRANG);
        }
        t.to(&pvong(e.0, e.1, w * 2.6), ID, mau.mo(0.25));
        t.to(&pvong(e.0, e.1, w * 1.4), ID, mau);
    });
    for (i, h) in ds.iter().enumerate() {
        let l = 0.2 + lau * i as f32 / (n - 1) as f32 * 0.9;
        s.nhan(&h.chu, p[i].0, y1 + 16.0 * u, v.w() / n as f32 * 1.02, cn, l, i);
        if n <= 5 || i % 2 == 0 || i + 1 == n {
            s.so(
                &so_gon(h.gt),
                p[i].0,
                p[i].1 - cn * 1.05 * u,
                v.w() / n as f32 * 1.1,
                cn * 1.3 * u,
                l,
                0.3,
                Some(if s.canh_nen() || s.ba.is_some() && k.ba != Some(Ba::ThanhPho) { TRANG } else { s.chu }),
            );
        }
        if !h.e.is_empty() && (i + 1 == n || i == 0) {
            let c = 150.0 * u;
            s.vat(&h.e, p[i].0, p[i].1 - cn * 1.8 * u - c * 0.5, c, l, Lac::Noi, 0.0);
        }
    }
}
/// Chữ lấp đầy khung, từng dòng đập xuống theo nhịp (dạng chữ nhảy)
fn chu_day(s: &mut San, t: &str, v: V) -> f32 {
    let (k, u) = (s.k, s.kh.u);
    let t = doi_hoa(t.trim_end_matches(['.', '!']), k.chu.hoa);
    let n = t.split_whitespace().count();
    let w = v.w();
    let tr = crate::chu::rong(k.chu.p, 100.0, &t);
    let tran = if s.kh.doc { 420.0 } else { 330.0 } * u;
    let mut d = vec![t.clone()];
    let mut tot = 0.0;
    for so in 1..=n.clamp(1, 6) {
        for f in [1.0, 1.12, 1.3] {
            let x = crate::chu::chia(k.chu.p, 100.0, &t, tr / so as f32 * f + 1.0);
            let c: Vec<f32> =
                x.iter().map(|y| (100.0 * w / crate::chu::rong(k.chu.p, 100.0, y).max(1.0)).min(tran)).collect();
            let z = (v.h() / (c.iter().sum::<f32>() * 1.1)).min(1.0);
            let nho = c.iter().fold(f32::MAX, |a, b| a.min(*b)) * z;
            let dt: f32 =
                x.iter().zip(&c).map(|(y, c)| crate::chu::rong(k.chu.p, *c * z, y) * c * z).sum::<f32>() * nho.sqrt();
            if dt > tot {
                tot = dt;
                d = x;
            }
        }
    }
    let mut co: Vec<f32> = d
        .iter()
        .map(|x| {
            (100.0 * w / crate::chu::rong(k.chu.p, 100.0, x).max(1.0)).min(if s.kh.doc { 420.0 } else { 330.0 } * u)
        })
        .collect();
    let g = 1.1;
    let tong: f32 = co.iter().sum::<f32>() * g;
    if tong > v.h() {
        let z = v.h() / tong;
        co.iter_mut().for_each(|c| *c *= z);
    }
    let tong: f32 = co.iter().sum::<f32>() * g;
    let mut y = v.y0 + ((v.h() - tong) * 0.42).max(0.0);
    let y00 = y;
    let mot = d.len() == 1;
    let mut dem = 0;
    let sl = d.len();
    for (i, x) in d.iter().enumerate() {
        let c = co[i];
        let b = Rc::new(dung(k, k.chu.p, KC::Tran, s.chu, s.nhan, x, &s.c.nhan, w * 1.2, c * 2.0, c, g, true, u));
        let l0 = s.m.tu.get(dem).map(|t| t.a.min(i as f32 * 0.5)).unwrap_or(i as f32 * 0.16).max(i as f32 * 0.12);
        dem += x.split_whitespace().count();
        let (cx, cy) = (v.x0 + b.rong / 2.0, y + b.cao / 2.0);
        let bb = b.clone();
        let rong = b.rong;
        if mot {
            let p = crate::chu::net(k.chu.p, c, x, v.x0, crate::chu::chan(k.chu.p, c, y, c * g));
            let m = s.chu;
            let b2 = c * 0.98;
            s.them(move |t, l| {
                for j in [-2i32, -1, 1, 2] {
                    let a = kep((l.t - l0 - 0.12 * j.abs() as f32) / 0.25);
                    if a > 0.0 {
                        t.net(
                            &p,
                            Transform::from_translate(0.0, j as f32 * b2 * ra(a)),
                            2.4 * u,
                            m.mo(a * if j.abs() == 1 { 0.55 } else { 0.25 }),
                        );
                    }
                }
            });
        }
        s.them(move |t, l| {
            let q = l.t - l0;
            if q < 0.0 {
                return;
            }
            let p = kep(q / 0.2);
            let z = 1.0 + (1.0 - ra(p)) * 0.5;
            let rung = if q < 0.3 { (q * 90.0).sin() * 6.0 * u * (1.0 - q / 0.3) } else { 0.0 };
            t.dat_nhanh(&bb.t, dat_tr(&bb.t, cx, cy + rung, z, 0.0), kep(q / 0.06));
        });
        if i + 1 == sl && !t.ends_with('?') {
            let (a, m) = (c * 0.15, s.nhan);
            let (px, py) =
                ((v.x0 + rong + c * 0.05).min(s.kh.w - a - 20.0 * u), crate::chu::chan(k.chu.p, c, y, c * g) - a);
            s.them(move |t, l| {
                let p = bat(kep((l.t - l0 - 0.25) / 0.25));
                if p > 0.0 {
                    t.to(&pcn(px, py + a * (1.0 - p), a, a * p, 0.0), ID, m);
                }
            });
        }
        y += c * g;
    }
    let _ = y00;
    y
}
fn chu_lon(s: &mut San, lon: bool) {
    let (k, kh, u) = (s.k, s.kh, s.kh.u);
    let t = if s.c.chu.trim().is_empty() {
        if s.c.bo_cuc == "mo_man" && !s.da.ten.is_empty() {
            s.da.ten.clone()
        } else {
            s.c.loi.clone()
        }
    } else {
        s.c.chu.clone()
    };
    let n = s.c.nguoi.len();
    let m = s.c.hinh.len().min(3);
    let g = kh.g + 60.0 * u;
    let le = 0.07 * kh.w;
    let tren = if kh.doc { 210.0 } else { 90.0 } * u;
    let day = if n > 0 { g } else { kh.phu - 110.0 * u };
    let nua = n + m > 0;
    let hm = if !nua {
        (day - tren) * 0.8
    } else if kh.ngang {
        (day - tren) * 0.8
    } else {
        (day - tren) * 0.44
    };
    let ngang2 = kh.ngang && nua;
    let vt = V { x0: le, y0: tren, x1: if ngang2 { kh.w * 0.56 } else { kh.w - le }, y1: tren + hm };
    let y = if matches!(k.nen, Nen::Rieng(R::ChuDong)) {
        chu_day(s, &t, vt)
    } else {
        let q = &k.chu;
        let co = q.co * u * if !nua { 1.5 } else { 1.22 } * if kh.doc { 1.0 } else { 0.86 };
        let b = Rc::new(dung(
            k,
            q.p,
            q.k,
            s.chu,
            s.nhan,
            &doi_hoa(&t, q.hoa),
            &s.c.nhan,
            vt.w(),
            hm,
            co,
            q.gian,
            q.trai || ngang2,
            u,
        ));
        let y = if nua && !ngang2 { tren } else { vt.cy() - b.cao / 2.0 };
        let (r, c) = (b.rong, b.cao);
        let v = s.vao_chu();
        s.khoi(b, if q.trai || ngang2 { le + r / 2.0 } else { kh.w / 2.0 }, y + c / 2.0, 0.06, v, false);
        y + c
    };
    if !nua {
        return;
    }
    let v = if ngang2 {
        V { x0: kh.w * 0.58, x1: kh.w - le, y0: tren, y1: day }
    } else {
        V { x0: le, x1: kh.w - le, y0: y + 40.0 * u, y1: day }
    };
    let _ = lon;
    if n > 0 {
        let cao = v.h();
        let sp =
            (if kh.doc { 760.0 } else { 600.0 } * u / k.ng.dau.max(1.0).sqrt()).min(cao * 0.93 / k.ng.dau.max(1.0));
        let nn = n.min(3);
        for j in 0..nn {
            let x = if nn == 1 {
                if m > 0 {
                    v.x0 + v.w() * 0.3
                } else {
                    v.cx()
                }
            } else {
                v.x0 + v.w() * (j as f32 + 0.5) / nn as f32
            };
            s.nguoi(
                j,
                x,
                g,
                sp * if nn > 1 { 0.86 } else { 1.0 },
                0.1,
                j % 2 == 1,
                if s.c.bo_cuc == "ket" { "vay" } else { "gio_tay" },
            );
        }
        if nn == 1 {
            for i in 0..m {
                let h = s.c.hinh[i].clone();
                let c = (v.w() * 0.4).min(cao * if m > 1 { 0.46 } else { 0.6 });
                let (dx, dy) = [(0.75, 0.42), (0.82, 0.84), (0.6, 0.1)][i];
                let l = s.luc(i, m);
                s.vat(&h.e, v.x0 + v.w() * dx, v.y0 + cao * dy, c, l, Lac::Lac, 0.0);
            }
        }
        return;
    }
    let c = (v.w() / m as f32 * 0.92).min(v.h() * 0.9).min(if m == 1 { 560.0 } else { 380.0 } * u);
    for i in 0..m {
        let h = s.c.hinh[i].clone();
        let x = v.x0 + v.w() * (i as f32 + 0.5) / m as f32;
        let l = s.luc(i, m).min(s.m.dai * 0.7);
        let yy = v.y0 + v.h() * 0.48;
        if m == 1 {
            s.vang(x, yy, c * 0.58, l);
        }
        s.vat(&h.e, x, yy, c, l, Lac::Noi, 0.0);
    }
}
fn phong_to(s: &mut San) {
    let v = s.tieu_de();
    let (k, kh, u) = (s.k, s.kh, s.kh.u);
    let h = s.c.hinh[0].clone();
    let phu = s.c.hinh.get(1).cloned();
    let c = (v.h() * 0.78).min(v.w() * 0.7).min(620.0 * u);
    let (x, y) = (v.x0 + v.w() * if kh.ngang { 0.36 } else { 0.4 }, v.y0 + v.h() * 0.42);
    s.vat(&h.e, x, y, c, 0.08, Lac::Khong, 0.0);
    let r = c * 0.36;
    let trong = phu.as_ref().map(|p| p.e.clone()).filter(|e| hinh::lay(e).is_some());
    let ti = if trong.is_some() { r * 1.35 } else { c * 1.9 };
    let Some(hi) = hinh::lay(trong.as_deref().unwrap_or(&h.e)) else { return };
    let to = if let Some(b) = k.ba { Rc::new(s.kho3.anh(b, k, &hi, ti, 0.0)) } else { s.kho.hinh(k, &hi, ti, 1, u) };
    let nn = (r * 2.3) as i32;
    let mut a = Tam::moi(nn, nn);
    a.aa = k.hau.diem == 0;
    let q = nn as f32 / 2.0;
    let nen = if k.chat == Chat::Net {
        k.giay
    } else if s.canh_nen() || k.nen == Nen::Toi {
        k.giay.tron(TRANG, 0.3)
    } else {
        TRANG
    };
    let nen = if k.nen == Nen::Toi || matches!(k.nen, Nen::Rieng(R::SpToi)) { h2(0x16202c) } else { nen };
    a.to(&pvong(q, q, r), ID, nen);
    let (ox, oy) = if trong.is_some() { (0.0, 0.0) } else { (c * 0.12, c * 0.1) };
    a.dan(&to, (q - to.w as f32 / 2.0 - ox) as i32, (q - to.h as f32 / 2.0 - oy) as i32, 1.0);
    a.cat_theo(&pvong(q, q, r), ID);
    let vi = if k.chat == Chat::Net {
        k.muc
    } else if k.muc.sang() > 0.6 || k.nen == Nen::Toi {
        TRANG
    } else {
        k.muc
    };
    let lw = if k.chat == Chat::Net { 3.0 } else { 14.0 } * u;
    a.net(&pvong(q, q, r), ID, lw, vi);
    if k.chat != Chat::Net {
        a.net(
            &But::moi().cung(q, q, r * 0.82, r * 0.82, PI * 1.08, PI * 1.4, 0.0).xong(),
            ID,
            9.0 * u,
            ha(0xffffff, 0.55),
        );
    }
    let (lx, ly) = (x + c * 0.36, y + c * 0.36);
    let l0 = s.luc(1, 2).min(s.m.dai * 0.5).max(0.4);
    let day = vi;
    s.them(move |t, l| {
        let p = ra(kep((l.t - l0) / 0.5));
        if p <= 0.0 {
            return;
        }
        let (px, py) = l.q.p(lx + (1.0 - p) * 300.0 * u, ly + (1.0 - p) * 200.0 * u);
        let z = l.q.z;
        if lw > 6.0 * u {
            let a0 = PI * 0.25;
            let (sx, sy) = (px + a0.cos() * r * z, py + a0.sin() * r * z);
            t.net(&pgap(&[(sx, sy), (sx + r * 0.62, sy + r * 0.62)]), ID, 30.0 * u, day);
        }
        t.dat_nhanh(&a, dat_tr(&a, px, py, z, 0.0), kep(p * 5.0));
    });
    let cn = co_nhan(s);
    let nh = phu.map(|p| p.chu).filter(|t| !t.is_empty()).unwrap_or(h.chu.clone());
    let cd = nhan_chu(k, nh.trim(), cn * 1.1 * u, 0.86 * kh.w, 0, None, u).cao;
    s.nhan(&nh, v.cx(), (y + c * 0.36 + r + 60.0 * u).min(v.y1 - cd - 4.0 * u), 0.86 * kh.w, cn * 1.1, l0 + 0.1, 0);
}
fn hanh_trinh(s: &mut San) {
    let v = s.tieu_de();
    let (k, kh, u) = (s.k, s.kh, s.kh.u);
    let di = s.c.hinh[0].gt >= 1.0 && s.c.hinh.len() > 2;
    let xe = if di { Some(s.c.hinh[0].e.clone()) } else { None };
    let ds: Vec<HinhDat> = s.c.hinh.iter().skip(di as usize).take(5).cloned().collect();
    let n = ds.len();
    let luc: Vec<f32> = {
        let a = s.cac_luc(s.c.hinh.len().min(6));
        a[di as usize..].to_vec()
    };
    let cn = co_nhan(s) * 0.92;
    let p: Vec<(f32, f32)> = (0..n)
        .map(|i| {
            let q = i as f32 / (n - 1).max(1) as f32;
            if !kh.doc {
                (
                    lerp(v.x0 + 120.0 * u, v.x1 - 120.0 * u, q),
                    v.y1 - (if i % 2 == 0 { 120.0 * u } else { 120.0 * u + v.h() * 0.15 }),
                )
            } else {
                (v.x0 + v.w() * if i % 2 == 0 { 0.24 } else { 0.76 }, lerp(v.y1 - 100.0 * u, v.y0 + 130.0 * u, q))
            }
        })
        .collect();
    let cong = |a: (f32, f32), b: (f32, f32), t: f32| {
        let (c1, c2) = if !kh.doc {
            let m = (b.0 - a.0) * 0.5;
            ((a.0 + m, a.1), (b.0 - m, b.1))
        } else {
            let m = (b.1 - a.1) * 0.55;
            ((a.0, a.1 + m), (b.0, b.1 - m))
        };
        let w = 1.0 - t;
        (
            w * w * w * a.0 + 3.0 * w * w * t * c1.0 + 3.0 * w * t * t * c2.0 + t * t * t * b.0,
            w * w * w * a.1 + 3.0 * w * w * t * c1.1 + 3.0 * w * t * t * c2.1 + t * t * t * b.1,
        )
    };
    let mut d: Vec<(f32, f32)> = vec![];
    for i in 0..n - 1 {
        for j in 0..24 {
            d.push(cong(p[i], p[i + 1], j as f32 / 24.0));
        }
    }
    d.push(p[n - 1]);
    let l2 = luc.clone();
    let toi = move |t: f32| {
        let mut f = 0.0;
        for i in 1..l2.len() {
            let a = (l2[i] - 0.9).max(l2[i - 1]);
            f += em(kep((t - a) / (l2[i] - a).max(0.2)));
        }
        f / (l2.len() - 1) as f32
    };
    let toi = Rc::new(toi);
    let (m, _) = s.net_mau();
    let canh = s.canh_nen();
    let dd = d.clone();
    let t1 = toi.clone();
    let nh2 = k.nhan2;
    if s.ba.is_some() {
        let di = xe.as_deref().and_then(hinh::lay);
        let (vai, _) = s.vai(&s.c.nguoi.first().map(|n| n.ai.clone()).unwrap_or_default(), 0);
        let co_di = di.is_some();
        let b3 = s.ba.as_mut().unwrap();
        b3.dat = true;
        b3.duong = Some(DatDuong {
            p: d.clone(),
            toi: toi.clone(),
            di,
            vai: if co_di { None } else { Some(vai) },
            diem: p.iter().zip(&luc).map(|(q, l)| (q.0, q.1, *l)).collect(),
        });
    } else {
        s.them(move |t, l| {
            let q: Vec<(f32, f32)> = dd.iter().map(|a| l.q.p(a.0, a.1)).collect();
            let w = if k.chat == Chat::Net {
                0.0
            } else if canh {
                58.0 * u
            } else {
                0.0
            };
            let ca = pgap(&q);
            if w > 0.0 {
                t.net(&ca, ID, w + 12.0 * u, k.muc);
                t.net(&ca, ID, w, h2(0x5a5e6a).tron(k.giay, 0.12));
                t.net_dut(&ca, ID, 5.0 * u, TRANG.mo(0.85), &[26.0 * u, 26.0 * u], 0.0);
            } else {
                t.net_dut(
                    &ca,
                    ID,
                    if k.chat == Chat::Net { 2.0 } else { 6.0 } * u,
                    m.mo(0.4),
                    &[4.0 * u, 16.0 * u],
                    0.0,
                );
            }
            let f = t1(l.t) * (q.len() - 1) as f32;
            let i = (f as usize).min(q.len() - 2);
            let mut r = q[..=i].to_vec();
            r.push((lerp(q[i].0, q[i + 1].0, f - i as f32), lerp(q[i].1, q[i + 1].1, f - i as f32)));
            let d = pgap(&r);
            let d = if k.run > 0.0 { d.as_ref().and_then(|p| run(p, k.run * u, 40.0 * u, 3)) } else { d };
            t.net(
                &d,
                ID,
                if k.chat == Chat::Net { 3.0 } else { 14.0 } * u,
                if canh {
                    k.nhan
                } else if k.chat == Chat::Net {
                    m
                } else {
                    nh2
                },
            );
        });
    }
    for (i, h) in ds.iter().enumerate() {
        let (x, y) = p[i];
        let l0 = luc[i];
        let c = if n > 3 { 180.0 } else { 230.0 } * u;
        let mk = if canh { k.nhan2 } else { m };
        let muc = k.muc;
        if s.ba.is_none() {
            s.them(move |t, l| {
                let (px, py) = l.q.p(x, y);
                let q = bat(kep((l.t - l0) / 0.35));
                let r = 26.0 * u;
                t.to(&pvong(px, py, r), ID, if canh { muc } else { k.giay });
                t.net(&pvong(px, py, r), ID, 6.0 * u, if canh { TRANG } else { mk });
                if q > 0.0 {
                    t.to(&pvong(px, py, r * 0.62 * q), ID, mk);
                }
            });
        }
        let c = if !kh.doc { c.min((y - v.y0 - 130.0 * u).max(110.0 * u)) } else { c.min(v.h() / n as f32 * 0.86) };
        let (hx, hy) = if !kh.doc {
            (x, y - c * 0.5 - 120.0 * u)
        } else {
            (x + if i % 2 == 0 { 1.0 } else { -1.0 } * (c * 0.5 + 130.0 * u), y - 30.0 * u)
        };
        let co_hinh = s.vat(&h.e, hx, hy, c, l0, Lac::Noi, 0.0);
        if !kh.doc {
            s.nhan(&h.chu, x, y + 44.0 * u, v.w() / n as f32, cn, l0, i);
        } else {
            s.nhan(&h.chu, hx, if co_hinh { hy + c * 0.5 + 4.0 * u } else { y - 30.0 * u }, 0.5 * kh.w, cn, l0, i);
        }
    }
    if s.ba.is_some() {
        return;
    }
    let (e, w) = (xe, 176.0 * u);
    let sp = e.as_deref().and_then(hinh::lay).map(|hi| s.kho.hinh(k, &hi, w, 1, u));
    if let Some(b) = sp {
        s.them(move |t, l| {
            let f = toi(l.t) * (d.len() - 1) as f32;
            let i = (f as usize).min(d.len() - 2);
            let (x, y) = (lerp(d[i].0, d[i + 1].0, f - i as f32), lerp(d[i].1, d[i + 1].1, f - i as f32));
            let (px, py) = l.q.p(x, y - w * 0.3 + (l.t * 14.0).sin() * 3.0 * u);
            let m = dat_tr(&b, px, py, l.q.z, 0.0);
            t.dat_nhanh(&b, m, 1.0);
        });
    } else {
        let (vai, _) = s.vai(&s.c.nguoi.first().map(|n| n.ai.clone()).unwrap_or_default(), 0);
        s.them(move |t, l| {
            let f = toi(l.t) * (d.len() - 1) as f32;
            let i = (f as usize).min(d.len() - 2);
            let (x, y) = (lerp(d[i].0, d[i + 1].0, f - i as f32), lerp(d[i].1, d[i + 1].1, f - i as f32));
            let (px, py) = l.q.p(x, y + 10.0 * u);
            let chay = f > 0.02 && f < (d.len() - 1) as f32 - 0.02 && (toi(l.t + 0.05) - toi(l.t)).abs() > 1e-4;
            ve_nguoi(
                t,
                k,
                &Nv {
                    vai: &vai,
                    x: px,
                    y: py,
                    s: 230.0 * u * l.q.z,
                    t: l.tt,
                    lech: 0.0,
                    dang: if chay { "chay" } else { "dung" },
                    mat: "vui",
                    noi: 0.0,
                    lat: d[i + 1].0 < d[i].0,
                    a: 1.0,
                    nghieng: 0.0,
                    ep: 1.0,
                    nhin: None,
                    cam: None,
                    khong_bong: false,
                    hat: 1,
                },
            );
        });
    }
}
fn chuoi(s: &mut San) {
    let v = s.tieu_de();
    let (kh, u) = (s.kh, s.kh.u);
    let n = s.c.hinh.len().min(5);
    let ds: Vec<HinhDat> = s.c.hinh.iter().take(n).cloned().collect();
    let luc = s.cac_luc(n);
    let cn = co_nhan(s) * if n > 3 { 0.86 } else { 1.0 };
    let doc = kh.doc && n > 2 || (!kh.ngang && !kh.doc && n > 3);
    let nh = cn * 1.5 * u;
    let (p, c): (Vec<(f32, f32)>, f32) = if doc {
        let b = v.h() / n as f32;
        let c = ((b - nh) * 1.04).min(300.0 * u);
        (
            (0..n)
                .map(|i| (v.x0 + v.w() * if i % 2 == 0 { 0.27 } else { 0.73 }, v.y0 + b * i as f32 + c * 0.52))
                .collect(),
            c,
        )
    } else {
        let b = v.w() / n as f32;
        let c = (b * if n == 2 { 0.74 } else { 0.68 }).min(v.h() * 0.62).min(400.0 * u);
        ((0..n).map(|i| (v.x0 + b * (i as f32 + 0.5), v.cy() - nh * 0.5)).collect(), c)
    };
    for i in 1..n {
        let (a, b) = (p[i - 1], p[i]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l = dx.hypot(dy).max(1.0);
        let r = c * 0.56;
        let q = |t: f32| (a.0 + dx / l * t, a.1 + dy / l * t);
        let (s0, s1) = if doc {
            ((a.0 + dx.signum() * r, a.1 + r * 0.1), (b.0 - dx.signum() * r * 0.35, b.1 - r * 1.02))
        } else {
            (q(r), q(l - r))
        };
        s.mui(s0, s1, if doc { -0.22 * dx.signum() } else { -0.16 }, (luc[i] - 0.4).max(luc[i - 1] + 0.1));
    }
    for (i, h) in ds.iter().enumerate() {
        let (x, y) = p[i];
        s.vat(&h.e, x, y, c, luc[i], Lac::Noi, 0.0);
        s.nhan(&h.chu, x, y + c * 0.53, if doc { v.w() * 0.52 } else { v.w() / n as f32 * 0.98 }, cn, luc[i], i);
    }
}
fn moc_thoi_gian(s: &mut San) {
    let v = s.tieu_de();
    let (k, kh, u) = (s.k, s.kh, s.kh.u);
    let n = s.c.hinh.len().min(5);
    let ds: Vec<HinhDat> = s.c.hinh.iter().take(n).cloned().collect();
    let luc = s.cac_luc(n);
    let (m, vi) = s.net_mau();
    let ngang = kh.ngang;
    let b = if ngang { v.w() } else { v.h() } / n as f32;
    let p: Vec<(f32, f32)> = (0..n)
        .map(|i| {
            if ngang {
                (v.x0 + b * (i as f32 + 0.5), v.y0 + v.h() * 0.58)
            } else {
                (v.x0 + 60.0 * u, v.y0 + b * (i as f32 + 0.5))
            }
        })
        .collect();
    let (a, e) = if ngang { ((v.x0, p[0].1), (v.x1, p[0].1)) } else { ((p[0].0, v.y0), (p[0].0, v.y1)) };
    let het = luc[n - 1];
    let w = if k.chat == Chat::Net { 2.0 } else { 10.0 } * u;
    let lk = luc.clone();
    let pp = p.clone();
    let nh2 = if matches!(k.nen, Nen::Rieng(R::ChuDong)) {
        s.nhan
    } else if s.canh_nen() {
        k.nhan2
    } else {
        k.nhan2
    };
    s.them(move |t, l| {
        let q = kep(l.t / (het + 0.3));
        let d = pgap(&[l.q.p(a.0, a.1), l.q.p(lerp(a.0, e.0, q), lerp(a.1, e.1, q))]);
        let d = if k.run > 0.0 { d.as_ref().and_then(|p| run(p, k.run * u, 40.0 * u, 3)) } else { d };
        if let Some(vi) = vi {
            t.net(&d, ID, w + 10.0 * u, vi);
        }
        t.net(&d, ID, w, m);
        for (i, c) in pp.iter().enumerate() {
            let q = bat(kep((l.t - lk[i]) / 0.35));
            if q <= 0.0 {
                continue;
            }
            let (x, y) = l.q.p(c.0, c.1);
            if let Some(vi) = vi {
                t.to(&pvong(x, y, 27.0 * u * q), ID, vi);
            }
            t.to(&pvong(x, y, 21.0 * u * q), ID, m);
            t.to(&pvong(x, y, 12.0 * u * q), ID, if k.chat == Chat::Net { k.giay } else { nh2 });
        }
    });
    for (i, h) in ds.iter().enumerate() {
        let (nam, y) = match h.chu.split_once([':', '|']) {
            Some((a, b)) => (a.trim().to_string(), b.trim().to_string()),
            None => {
                if !h.luc.is_empty() && h.luc != h.chu && h.luc.chars().count() < 14 {
                    (h.luc.clone(), h.chu.clone())
                } else {
                    (h.chu.clone(), String::new())
                }
            }
        };
        let l = luc[i];
        let c = if ngang { (b * 0.7).min(v.h() * 0.4) } else { (b * 0.86).min(230.0 * u) };
        let q = &k.chu;
        let kc = match q.k {
            KC::Vien(a, b) if s.canh_nen() => KC::Vien(a, b),
            KC::Bong(b) => KC::Bong(b),
            KC::Phat(b) => KC::Phat(b),
            _ => {
                if s.canh_nen() {
                    KC::Vien(0.16, if s.nhan.sang() > 0.5 { k.muc.tron(DEN, 0.3) } else { k.giay.tron(TRANG, 0.5) })
                } else {
                    KC::Tran
                }
            }
        };
        let co = (q.co * 0.66).min(84.0) * u;
        let mau = if matches!(k.nen, Nen::Rieng(R::ChuDong)) || s.canh_nen() {
            s.nhan
        } else {
            if k.nhan2.tron(k.giay, 0.0).sang() > 0.0 {
                k.nhan2
            } else {
                s.chu
            }
        };
        let mau = if k.chat == Chat::Net { s.nhan } else { mau };
        let the3 = s.ba.is_some();
        let qt = co::the(k);
        let (mau, kc) = if !the3 {
            (mau, kc)
        } else if ngang {
            (TRANG, KC::Vien(0.16, if k.muc.sang() < 0.4 { k.muc } else { DEN }))
        } else {
            (ro(k.nhan2, qt.nen, qt.chu), KC::Tran)
        };
        if ngang {
            let (x, yy) = p[i];
            s.vat(&h.e, x, yy - c * 0.68, c, l, Lac::Noi, 0.0);
            let t = Rc::new(dung(k, q.p, kc, mau, mau, &nam, "", b * 0.82, co * 1.4, co, 1.1, false, u));
            let h1 = t.cao;
            s.khoi(t, x, yy + 44.0 * u + h1 / 2.0, l, k.vao, true);
            s.nhan(&y, x, yy + 50.0 * u + h1, b * 0.94, co_nhan(s) * 0.84, l, i);
        } else {
            let x = p[i].0 + 60.0 * u;
            let wt = v.w() - c - 100.0 * u;
            let t = Rc::new(dung(k, q.p, kc, mau, mau, &nam, "", wt, co * 1.4, co, 1.1, true, u));
            let (r, h1) = (t.rong, t.cao);
            let co_y = !y.is_empty();
            let y0 = p[i].1 - if co_y { h1 * 0.86 } else { h1 / 2.0 };
            let v2 = if k.vao == Vao::Roi { Vao::Mo } else { k.vao };
            if the3 {
                let ht = if co_y { h1 + co_nhan(s) * 1.2 * u } else { h1 } + 34.0 * u;
                s.the(x - 22.0 * u, y0 - 16.0 * u, wt + 24.0 * u, ht, l, false);
            }
            s.khoi(t, x + r / 2.0, y0 + h1 / 2.0, l, v2, true);
            if co_y {
                let t = Rc::new(dung(
                    k,
                    k.phu.p,
                    match k.phu.k {
                        KP::Vien(a, b) if s.canh_nen() => KC::Vien(a, b),
                        KP::Hop(n) if s.canh_nen() => KC::Hop(n, k.muc),
                        _ => KC::Tran,
                    },
                    if the3 {
                        qt.chu
                    } else if s.canh_nen() {
                        k.phu.mau
                    } else {
                        s.chu
                    },
                    s.nhan,
                    &y,
                    "",
                    wt,
                    b * 0.5,
                    co_nhan(s) * 0.92 * u,
                    1.14,
                    true,
                    u,
                ));
                let r = t.rong;
                let ht = t.cao;
                s.khoi(t, x + r / 2.0, y0 + h1 + 4.0 * u + ht / 2.0, l + 0.1, v2, true);
            }
            s.vat(&h.e, v.x1 - c * 0.5, p[i].1, c, l + 0.05, Lac::Noi, 0.0);
        }
    }
}
fn dam_dong(s: &mut San) {
    let v = s.tieu_de();
    let (k, kh, u) = (s.k, s.kh, s.kh.u);
    let g = kh.g + 60.0 * u;
    let c0 = s.c.nguoi.first().cloned().unwrap_or_default();
    let dang = if nguoi::TEN_DANG.iter().any(|d| d.0 == c0.dang) { c0.dang.clone() } else { "gio_tay".into() };
    let mat = if nguoi::TEN_MAT.iter().any(|d| d.0 == c0.mat) { c0.mat.clone() } else { "vui".into() };
    let co_chinh = s.c.nguoi.len() > 1;
    let mut ban = vec![];
    let cao = g - v.y0;
    let s0 = (cao * 0.62).min(430.0 * u);
    if let Some(b3) = &mut s.ba {
        b3.dam = Some((dang.clone(), mat.clone(), co_chinh));
    }
    if s.ba.is_none() {
        for f in 0..4 {
            let mut a = Tam::moi(kh.w as i32, kh.h as i32);
            a.aa = k.hau.diem == 0;
            for hg in 0..3 {
                let sp = s0 * (0.66 + 0.15 * hg as f32);
                let n = (kh.w / (sp * 0.42)) as i32 + 1;
                for i in 0..n {
                    let x = (i as f32 + if hg % 2 == 0 { 0.2 } else { 0.7 }) * kh.w / (n as f32 - 0.3);
                    if co_chinh && hg == 2 && (x - kh.w / 2.0).abs() < sp * 0.5 {
                        continue;
                    }
                    let vai = nguoi::Vai::tu(&do_san(k, (i * 3 + hg * 5) as usize + (bam(i, hg) * 7.0) as usize));
                    let y = g - (2 - hg) as f32 * s0 * 0.24;
                    ve_nguoi(
                        &mut a,
                        k,
                        &Nv {
                            vai: &vai,
                            x,
                            y,
                            s: sp * (0.94 + 0.12 * bam(i, hg + 9)),
                            t: f as f32 * 0.22,
                            lech: bam(i, hg) * 3.0,
                            dang: &dang,
                            mat: &mat,
                            noi: 0.0,
                            lat: bam(i, hg + 3) > 0.5,
                            a: 1.0,
                            nghieng: 0.0,
                            ep: 1.0,
                            nhin: None,
                            cam: None,
                            khong_bong: false,
                            hat: 1,
                        },
                    );
                }
            }
            ban.push(Rc::new(a));
        }
    }
    let l0 = 0.0;
    if s.ba.is_none() {
        s.them(move |t, l| {
            let a = &ban[(l.tt * 4.5) as usize % 4];
            let m = l.q.tr();
            let q = bat(kep((l.t - l0 + 0.4) / 0.6));
            let m = Transform::from_row(m.sx, 0.0, 0.0, m.sy, m.tx, m.ty + (1.0 - q) * 200.0 * u);
            t.dat_nhanh(a, m, 1.0);
        });
    }
    if co_chinh {
        s.nguoi(1, kh.w / 2.0, g + 40.0 * u, s0 * 1.24, 0.2, false, "dung");
    }
    let m = s.c.hinh.len().min(3);
    let c = (cao - s0 * 1.1).clamp(130.0 * u, 280.0 * u);
    for i in 0..m {
        let h = s.c.hinh[i].clone();
        let l = s.luc(i, m);
        s.vat(&h.e, kh.w * (0.5 + (i as f32 - (m as f32 - 1.0) / 2.0) * 0.27), v.y0 + c * 0.5, c, l, Lac::Noi, 0.0);
    }
}
fn man_hinh(s: &mut San) {
    let v = s.tieu_de();
    let (k, kh, u) = (s.k, s.kh, s.kh.u);
    let n = s.c.hinh.len().min(5);
    let ds: Vec<HinhDat> = s.c.hinh.iter().take(n).cloned().collect();
    let luc = s.cac_luc(n.max(1));
    let co_nguoi = !s.c.nguoi.is_empty() && kh.ngang;
    let day = if s.canh_nen() { kh.g + 90.0 * u } else { v.y1 };
    let (w, ch) = if kh.ngang {
        ((v.w() * 0.58).min(940.0 * u), day - v.y0)
    } else {
        ((v.w() * 0.78).min((day - v.y0) * 0.78), day - v.y0)
    };
    let ch = if n > 0 {
        ch.min(n as f32 * 250.0 * u + if kh.ngang { 120.0 } else { 170.0 } * u)
            .max(w * if kh.ngang { 0.4 } else { 0.9 })
    } else {
        ch
    };
    let (x0, y0) = (if co_nguoi { v.x1 - w } else { v.cx() - w / 2.0 }, v.y0 + ((day - v.y0 - ch) * 0.45).max(0.0));
    let q = co::the(k);
    let net = k.chat == Chat::Net;
    let toi = matches!(k.nen, Nen::Toi | Nen::Rieng(R::SpToi | R::MoXe | R::Cay | R::BacThang | R::Toan));
    let man = if net {
        k.giay
    } else if toi {
        h2(0x121826)
    } else {
        h2(0xf6f7fa)
    };
    let chu = if toi || (net && k.giay.sang() < 0.5) { h2(0xf2f4fa) } else { h2(0x1c222c) };
    let than = if net { k.giay } else { h2(0x171a21) };
    let le = 50.0 * u;
    let mut a = Tam::moi((w + 2.0 * le) as i32, (ch + 2.0 * le) as i32);
    a.aa = k.hau.diem == 0;
    let bo = if k.hau.diem > 0 {
        0.0
    } else if kh.ngang {
        26.0 * u
    } else {
        58.0 * u
    };
    let d = pcn(le, le, w, ch, bo);
    if !net {
        do_bong(&mut a, &d, ID, 0.0, 12.0 * u, 22.0 * u, ha(0x0a1020, 0.35));
    }
    let vm = 18.0 * u;
    a.to(&d, ID, than);
    if net || k.lw[2] > 0.0 {
        a.net(&d, ID, if net { 2.0 * u } else { k.lw[2] * u }, k.muc);
    }
    let mh = ch - if kh.ngang { 2.0 * vm } else { 2.0 * vm };
    a.to(&pcn(le + vm, le + vm, w - 2.0 * vm, mh, (bo - vm).max(0.0)), ID, man);
    if !kh.ngang {
        a.to(&pcn(le + w / 2.0 - 70.0 * u, le + vm + 16.0 * u, 140.0 * u, 34.0 * u, 17.0 * u), ID, than);
    } else {
        for (i, c) in [0xff5f57u32, 0xfebc2e, 0x28c840].into_iter().enumerate() {
            a.to(
                &pvong(le + vm + 34.0 * u + i as f32 * 34.0 * u, le + vm + 30.0 * u, 10.0 * u),
                ID,
                if net { k.muc } else { h2(c) },
            );
        }
    }
    if let Some(b3) = &mut s.ba {
        b3.che.push((x0, y0, x0 + w, y0 + ch));
    }
    let v0 = if k.vao == Vao::Ve { Vao::Mo } else { Vao::Bat };
    let (cx, cy) = (x0 + w / 2.0, y0 + ch / 2.0);
    s.them(move |t, l| {
        let Some(d) = hien(v0, l.t, u, 0) else { return };
        let (px, py) = l.q.p(cx + d.dx, cy + d.dy);
        t.dat_nhanh(&a, dat_tr(&a, px, py, (0.85 + 0.15 * d.s) * l.q.z, 0.0), d.a);
    });
    if n == 0 {
        return;
    }
    let (tx, ty, tw) = (x0 + vm + 28.0 * u, y0 + vm + if kh.ngang { 64.0 } else { 78.0 } * u, w - 2.0 * vm - 56.0 * u);
    let th = ch - vm * 2.0 - if kh.ngang { 80.0 } else { 100.0 } * u;
    let gap = 16.0 * u;
    let hc = ((th - gap * (n - 1) as f32) / n as f32).min(232.0 * u);
    for (i, h) in ds.iter().enumerate() {
        let y = ty + i as f32 * (hc + gap);
        let l = luc[i].max(0.35);
        let nm = if net { k.giay } else { [k.nhan, k.nhan2][i % 2].tron(man, 0.82) };
        let nm = if toi && !net { h2(0x1e2740) } else { nm };
        let vi = if net { Some(k.muc) } else { None };
        s.them(move |t, lu| {
            let p = bat(kep((lu.t - l) / 0.35));
            if p <= 0.0 {
                return;
            }
            let (px, py) = lu.q.p(tx + tw * (1.0 - p) * 0.1, y);
            let d = pcn(px, py, tw * p.min(1.0) * lu.q.z, hc * lu.q.z, if k.hau.diem > 0 { 0.0 } else { 26.0 * u });
            t.to(&d, ID, nm.mo(kep(p * 2.0)));
            if let Some(v) = vi {
                t.net(&d, ID, 1.8 * u, v);
            }
        });
        let c = hc * 0.7;
        let co_hinh = s.vat(&h.e, tx + hc * 0.55, y + hc / 2.0, c, l + 0.05, Lac::Khong, 0.0);
        let xt = tx + if co_hinh { hc * 1.08 } else { 30.0 * u };
        let b = Rc::new(dung(
            k,
            if k.hau.diem > 0 { k.phu.p } else { P::Bvp6 },
            KC::Tran,
            chu,
            q.nhan,
            &h.chu,
            "",
            tw - (xt - tx) - 24.0 * u,
            hc * 0.86,
            (46.0 * u).min(hc * 0.4),
            1.18,
            true,
            u,
        ));
        let r = b.rong;
        s.khoi(b, xt + r / 2.0, y + hc / 2.0, l + 0.1, Vao::Mo, true);
    }
    if co_nguoi {
        s.nguoi(0, v.x0 + 170.0 * u, kh.g + 60.0 * u, (v.h() * 0.8).min(560.0 * u), 0.0, false, "chi");
    }
}
fn cong_thuc(s: &mut San) {
    let (k, kh, u) = (s.k, s.kh, s.kh.u);
    let ct = s.c.chu.clone();
    let tieu = s.c.nhan.clone();
    let q = &k.chu;
    let tren = if kh.doc { 230.0 } else { 90.0 } * u;
    let b = Rc::new(dung(
        k,
        if k.ma == "toan" { P::LoraI } else { q.p },
        q.k,
        s.chu,
        s.nhan,
        &ct,
        &tieu,
        0.86 * kh.w,
        260.0 * u,
        q.co * 1.3 * u,
        1.2,
        false,
        u,
    ));
    let y = tren + b.cao / 2.0;
    let h1 = b.cao;
    let vc = s.vao_chu();
    s.khoi(b, kh.w / 2.0, y, 0.1, vc, false);
    let v = V { x0: 0.09 * kh.w, x1: 0.91 * kh.w, y0: tren + h1 + 60.0 * u, y1: kh.phu - 130.0 * u };
    let loai = crate::chu::bo_dau(&s.c.so.dv);
    let n = s.c.hinh.len();
    let hop = v.w().min(v.h()) * 0.94;
    let (cx, cy) = (v.cx(), v.cy());
    let (m, _) = s.net_mau();
    let mau = if s.canh_nen() {
        k.nhan
    } else if k.ma == "toan" {
        k.nhan2
    } else {
        k.nhan2
    };
    let nhat = if s.canh_nen() { TRANG } else { m.mo(0.8) };
    let lw = if k.chat == Chat::Net { 4.0 } else { 9.0 } * u;
    if loai.is_empty() && n > 0 {
        let o = o_luoi(&V { y0: v.y0, ..v }, n.min(4), kh.doc);
        let luc = s.cac_luc(n.min(4));
        for i in 0..n.min(4) {
            let h = s.c.hinh[i].clone();
            let (x, y, w, c) = o[i];
            let z = (w * 0.7).min(c * 0.7);
            s.vat(&h.e, x, y - 20.0 * u, z, luc[i], Lac::Noi, 0.0);
            s.nhan(&h.chu, x, y - 20.0 * u + z * 0.54, w, co_nhan(s), luc[i], i);
        }
        return;
    }
    let r = hop / 2.0;
    s.them(move |t, l| {
        let p = em(kep((l.t - 0.3) / 0.7));
        if p <= 0.0 {
            return;
        }
        let f = |x: f32, y: f32| l.q.p(cx + x * r, cy - y * r);
        if !loai.contains("tron") {
            for d in [pgap(&[f(-p, -0.62), f(p, -0.62)]), pgap(&[f(0.0, -0.62 - 0.3 * p), f(0.0, -0.62 + 1.6 * p)])] {
                t.net(&d, ID, 3.0 * u, nhat);
            }
        }
        let q = em(kep((l.t - 0.9) / 1.3));
        if q <= 0.0 {
            return;
        }
        let ham: Box<dyn Fn(f32) -> (f32, f32)> = if loai.contains("sin") || loai.contains("song") {
            let ph = l.t * 1.2;
            Box::new(move |a| {
                let x = a * 2.0 - 1.0;
                (x, (x * 7.0 + ph).sin() * 0.42 + 0.1)
            })
        } else if loai.contains("thang") || loai.contains("line") {
            Box::new(|a| {
                let x = a * 1.7 - 0.85;
                (x, x * 0.75 + 0.05)
            })
        } else if loai.contains("tron") {
            Box::new(|a| {
                let g = a * TAU;
                (g.cos() * 0.78, g.sin() * 0.78)
            })
        } else if loai.contains("mu") || loai.contains("exp") {
            Box::new(|a| {
                let x = a * 1.8 - 0.9;
                (x, -0.58 + 0.12 * (x * 2.6).exp())
            })
        } else {
            Box::new(|a| {
                let x = a * 1.5 - 0.75;
                (x, x * x * 2.3 - 0.6)
            })
        };
        let n = (70.0 * q) as i32 + 1;
        let p: Vec<_> = (0..=n)
            .map(|i| {
                let (x, y) = ham(q * i as f32 / n as f32);
                f(x, y.min(0.98))
            })
            .collect();
        let d = pgap(&p);
        let d = if k.run > 0.0 { d.as_ref().and_then(|p| run(p, k.run * u, 40.0 * u, 3)) } else { d };
        t.net(&d, ID, lw, mau);
        let e = p[p.len() - 1];
        t.to(&pvong(e.0, e.1, lw * 2.0), ID, k.nhan);
        if loai.contains("tron") {
            t.net(&pgap(&[f(0.0, 0.0), e]), ID, lw * 0.6, k.nhan);
            t.to(&pvong(f(0.0, 0.0).0, f(0.0, 0.0).1, lw), ID, nhat);
        }
    });
}
fn anh(s: &mut San) {
    let v = s.tieu_de();
    let (k, u) = (s.k, s.kh.u);
    let h = s.c.hinh[0].clone();
    let Some(hi) = hinh::lay(&h.e) else { return nhan_vat(s) };
    let cn = co_nhan(s);
    let nh = if h.chu.is_empty() { 0.0 } else { cn * 1.6 * u };
    let (w, c) = (v.w(), v.h() - nh);
    let ti = if hi.anh.is_some() { hi.anh.as_ref().map(|a| a.w as f32 / a.h as f32).unwrap_or(1.0) } else { 1.0 };
    let rong = w.min(c * ti);
    let co = rong.max(rong / ti) * 0.98;
    let b = s.kho.hinh(k, &hi, co, 1, u);
    let (x, y) = (v.cx(), v.y0 + c / 2.0);
    let goc = if matches!(k.chat, Chat::Giay | Chat::Vox | Chat::Chi) { -0.03 } else { 0.0 };
    let vk = k.vao;
    s.them(move |t, l| {
        let Some(d) = hien(vk, l.t - 0.05, u, 1) else { return };
        let (px, py) = l.q.p(x + d.dx, y + d.dy);
        t.dat_nhanh(&b, dat_tr(&b, px, py, d.s * l.q.z * (1.0 + 0.012 * l.t), goc + d.g), d.a);
    });
    s.nhan(&h.chu, x, y + rong / ti / 2.0 + 14.0 * u, w, cn * 1.1, 0.3, 0);
}
/// Các hình xếp thành từng lớp nghiêng, tách ra dần và có nhãn chỉ vào từng lớp
fn tung_lop(s: &mut San) {
    let v = s.tieu_de();
    let (k, kh, u) = (s.k, s.kh, s.kh.u);
    let ds: Vec<HinhDat> = s.c.hinh.iter().take(5).cloned().collect();
    let n = ds.len();
    let luc = s.cac_luc(n);
    let v = V { y1: if s.c.nguoi.is_empty() { kh.phu - 120.0 * u } else { v.y1 }, ..v };
    let b = v.h() / (n as f32 + 0.35);
    let co = (b * 1.75).min(v.w() * if kh.ngang { 0.26 } else { 0.36 }).min(400.0 * u);
    let x = v.x0 + v.w() * if kh.ngang { 0.34 } else { 0.35 };
    let giua = v.cy();
    let cn = co_nhan(s) * 0.95;
    let m = if k.chat == Chat::Net { k.muc } else { h2(0x7a8892) };
    for i in (0..n).rev() {
        let h = ds[i].clone();
        let y = v.y0 + b * (i as f32 + 0.62);
        let l = luc[i];
        s.vat_nghieng(&h.e, x, y, co, l, if k.chat == Chat::Net { 26.0 * u } else { 12.0 * u }, lerp(giua, y, 0.35));
    }
    for (i, h) in ds.iter().enumerate() {
        if h.chu.is_empty() {
            continue;
        }
        let y = v.y0 + b * (i as f32 + 0.62);
        let l0 = luc[i] + 0.3;
        let x1 = x + co * 0.92;
        let x2 = v.x0 + v.w() * 0.7;
        s.them(move |t, l| {
            let p = ra(kep((l.t - l0) / 0.4));
            if p <= 0.0 {
                return;
            }
            let (a, b) = (l.q.p(x1, y), l.q.p(lerp(x1, x2, p), y));
            t.net(&pgap(&[a, b]), ID, 1.8 * u, m);
            t.to(&pvong(a.0, a.1, 5.0 * u), ID, m);
        });
        let t = Rc::new(dung(
            k,
            k.phu.p,
            KC::Tran,
            s.chu,
            s.nhan,
            &doi_hoa(&h.chu, k.phu.hoa),
            "",
            v.x1 - x2 - 14.0 * u + 40.0 * u,
            b * 0.8,
            cn * u,
            1.16,
            true,
            u,
        ));
        let r = t.rong;
        s.khoi(t, x2 + 14.0 * u + r / 2.0, y, l0 + 0.2, Vao::Mo, true);
    }
    if !s.c.nguoi.is_empty() {
        s.nguoi(0, 0.86 * kh.w, kh.g + 60.0 * u, 380.0 * u, 0.2, true, "chi");
    }
}

/// Bảng nhỏ quen mắt của từng dạng 3D: thanh đồ dùng, thanh nhu cầu, bản đồ tròn và sao
fn phu_ba(s: &mut San, b: Ba) {
    let (k, kh, u) = (s.k, s.kh, s.kh.u);
    if !kh.doc && !kh.ngang {
        return;
    }
    match b {
        Ba::Khoi if kh.doc => {
            let (n, c) = (9, 92.0 * u);
            let vach = (4.0 * u).max(2.0).round();
            let (w, x0, y0) = (n as f32 * c, (kh.w - n as f32 * c) / 2.0, kh.h - 230.0 * u);
            let mut a = Tam::moi((w + 4.0 * vach) as i32, (c + 74.0 * u) as i32);
            a.aa = false;
            let y1 = 62.0 * u;
            let o = (6.0 * u).round().max(2.0);
            let tim = [".##.##.", "#######", "#######", ".#####.", "..###..", "...#..."];
            for i in 0..10 {
                let x = 6.0 * u + i as f32 * o * 7.6;
                for (y, h) in tim.iter().enumerate() {
                    for (j, v) in h.bytes().enumerate() {
                        if v == b'#' {
                            let m = if y == 1 && j == 1 {
                                h2(0xffb0b0)
                            } else if i > 7 {
                                h2(0x5a2a2a)
                            } else {
                                h2(0xe02828)
                            };
                            a.to(&pcn(x + j as f32 * o, 2.0 + y as f32 * o, o, o, 0.0), ID, m);
                        }
                    }
                }
            }
            a.to(&pcn(0.0, y1, w + 4.0 * vach, c + 2.0 * vach, 0.0), ID, ha(0x101010, 0.62));
            let ds: Vec<_> =
                s.c.hinh
                    .iter()
                    .filter_map(|h| hinh::lay(&h.e))
                    .chain(["🗡️", "⛏️", "🍎", "🧱"].iter().filter_map(|e| hinh::lay(e)))
                    .take(n)
                    .collect();
            for i in 0..n {
                let x = 2.0 * vach + i as f32 * c;
                let chon = i == s.i % n.min(5);
                a.net_k(&pcn(x, y1 + vach, c, c, 0.0), ID, vach, h2(0x8b8b8b), false);
                if chon {
                    a.net_k(&pcn(x, y1 + vach, c, c, 0.0), ID, vach * 2.0, TRANG, false);
                }
                if let Some(h) = ds.get(i) {
                    let t = s.kho3.anh(b, k, h, c * 0.62, 0.0);
                    a.dan(
                        &t,
                        (x + c / 2.0 - t.w as f32 / 2.0) as i32,
                        (y1 + vach + c / 2.0 - t.h as f32 / 2.0) as i32,
                        1.0,
                    );
                }
            }
            s.them(move |t, _| t.dan(&a, x0 as i32, y0 as i32, 1.0));
        }
        Ba::Nha => {
            let buon =
                s.c.nguoi
                    .first()
                    .map(|n| matches!(n.mat.as_str(), "buon" | "khoc" | "gian" | "so" | "met" | "dau" | "xiu"))
                    .unwrap_or(false);
            let (w, c) = if kh.doc { (430.0 * u, 176.0 * u) } else { (236.0 * u, 236.0 * u) };
            let (x0, y0) = if kh.doc { (44.0 * u, kh.h - 250.0 * u) } else { (26.0 * u, kh.h - 262.0 * u) };
            let mut a = Tam::moi(w as i32 + 4, c as i32 + 4);
            a.to(&pcn(2.0, 2.0, w, c, 24.0 * u), ID, ha(0x1f5fa6, 0.86));
            a.net(&pcn(2.0, 2.0, w, c, 24.0 * u), ID, 3.0 * u, ha(0xbfe0ff, 0.9));
            let cot = if kh.doc { 2 } else { 1 };
            let hang = 4 / cot;
            let (ow, oh) = (w / cot as f32, c / hang as f32);
            let nh: Vec<f32> = (0..4)
                .map(|i| {
                    let v = 0.35 + 0.6 * bam(s.i as i32, i * 7 + 3);
                    if buon {
                        v * 0.5
                    } else {
                        v
                    }
                })
                .collect();
            let mut o = vec![];
            for (i, e) in ["🍔", "💤", "🛁", "👥"].iter().enumerate() {
                let (x, y) = ((i % cot) as f32 * ow, (i / cot) as f32 * oh);
                if let Some(h) = hinh::lay(e) {
                    let t = co::hinh(&Kieu { ba: None, ..*k }, &h, 40.0 * u, 1, 1.0);
                    a.dan(
                        &t,
                        (x + 34.0 * u - t.w as f32 / 2.0) as i32 + 2,
                        (y + oh / 2.0 - t.h as f32 / 2.0) as i32 + 2,
                        1.0,
                    );
                }
                let r = (x + 64.0 * u, y + oh / 2.0 - 10.0 * u, ow - 86.0 * u);
                a.to(&pcn(r.0, r.1, r.2, 20.0 * u, 10.0 * u), ID, ha(0x0c2a4c, 0.8));
                o.push(r);
            }
            s.them(move |t, l| {
                t.dan(&a, x0 as i32, y0 as i32, 1.0);
                for (i, (x, y, w)) in o.iter().enumerate() {
                    let v = (nh[i] * ra(kep(l.t / 0.8)) + 0.02 * (l.t * 1.3 + i as f32).sin()).clamp(0.04, 1.0);
                    let m = if v > 0.5 {
                        h2(0xf0d040).tron(h2(0x6fdc3a), (v - 0.5) * 2.0)
                    } else {
                        h2(0xe8402f).tron(h2(0xf0d040), v * 2.0)
                    };
                    t.to(&pcn(x0 + x, y0 + y, (w * v).max(20.0 * u), 20.0 * u, 10.0 * u), ID, m);
                    t.to(
                        &pcn(x0 + x + 8.0 * u, y0 + y + 4.0 * u, (w * v - 16.0 * u).max(4.0 * u), 5.0 * u, 2.5 * u),
                        ID,
                        ha(0xffffff, 0.45),
                    );
                }
            });
        }
        Ba::Ps2 => {
            let r = if kh.doc { 104.0 } else { 78.0 } * u;
            let (cx, cy) = if kh.doc { (150.0 * u, kh.h - 190.0 * u) } else { (112.0 * u, kh.h - 112.0 * u) };
            let n = (r * 2.0) as i32 + 8;
            let c = n as f32 / 2.0;
            let hat = s.i as i32;
            let sao = 1 + (s.i + 1) * 4 / s.n.max(1);
            let co = 30.0 * u;
            let nh = k.nhan;
            s.them(move |t, l| {
                let mut a = Tam::moi(n, n);
                a.to(&pvong(c, c, r), ID, h2(0x2b2350));
                let g = 0.25 * (l.t * 0.4).sin() + 0.3;
                let (sn, cs) = g.sin_cos();
                let tr = Transform::from_row(cs, sn, -sn, cs, c, c);
                let dx = (l.tt * 14.0 * u) % (r * 0.9);
                for i in -3..=3 {
                    let q = i as f32 * r * 0.9 + dx;
                    let w = if bam(i, hat) > 0.5 { 20.0 } else { 12.0 } * u;
                    a.net_k(&pgap(&[(q, -r * 2.0), (q, r * 2.0)]), tr, w, h2(0x8d84b8), false);
                    let q = i as f32 * r * 0.8 - dx * 0.4;
                    a.net_k(&pgap(&[(-r * 2.0, q), (r * 2.0, q)]), tr, w * 0.8, h2(0x8d84b8), false);
                }
                a.to(&pvong(r * 0.42, -r * 0.3, 9.0 * u), tr, h2(0xff4fa0));
                a.cat_theo(&pvong(c, c, r), ID);
                a.to(
                    &pdg(&[
                        (c, c - 15.0 * u),
                        (c + 11.0 * u, c + 12.0 * u),
                        (c, c + 5.0 * u),
                        (c - 11.0 * u, c + 12.0 * u),
                    ]),
                    ID,
                    TRANG,
                );
                a.net(&pvong(c, c, r), ID, 6.0 * u, h2(0x0d0820));
                t.dan(&a, (cx - c) as i32, (cy - c) as i32, 0.94);
                for i in 0..5 {
                    let x = kh.w - (44.0 + (4 - i) as f32 * 62.0) * u - co;
                    let p = psao(x, 50.0 * u, co, co * 0.44, 5, 0.0);
                    let sang = i < sao && !(i + 1 == sao && (l.tt * 3.0).fract() > 0.6);
                    t.net(&p, ID, 7.0 * u, h2(0x0d0820));
                    t.to(&p, ID, if sang { nh } else { ha(0x6a5f98, 0.7) });
                }
            });
        }
        _ => {}
    }
}
