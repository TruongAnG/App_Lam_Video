//! Làm bộ video mẫu từ các tệp chữ trong `kich_ban_mau/`: soát lỗi, đọc giọng, ghi JSON và vẽ ảnh bìa vào `app/mau/`.
//!
//! Cú pháp của một mẫu (dấu | ngăn tiếng Việt | tiếng Anh | tiếng Trung):
//!   == mã kiểu định_dạng giọng nhạc        mở đầu một mẫu
//!   dòng kế tiếp                            tên video
//!   ~ câu tả ngắn      @ nhân vật      + nhân vật chỗ gắn :: <svg>      * hình riêng :: <svg>      ! cài đặt của video
//!   > lời đọc          rồi tới một dòng: bố_cục bối_cảnh máy_quay; trường=giá trị; …
use crate::du_lieu as dl;
use crate::noi::{mp3, Cach, Dan};
use crate::{dung, ghi_png, goc, moc, nap_phong_trung};
use loi::{canh::*, hinh, kieu, nguoi::*};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

pub const NGU: [&str; 3] = ["vi", "en", "zh"];

/// Một mẫu đã đọc từ tệp chữ, đủ ba thứ tiếng
pub struct BaiMau {
    pub ma: String,
    pub ta: String,
    pub repo: u8,
    pub du: [DuAn; 3],
}

/// Tách "Việt | Anh | Trung"; chỉ có một phần thì dùng chung cho cả ba
fn ba(s: &str) -> [String; 3] {
    let v: Vec<&str> = s.split('|').map(str::trim).collect();
    let l = |i: usize| v.get(i).copied().unwrap_or(v[0]).to_string();
    [l(0), l(1), l(2)]
}
/// 1.726,5 của tiếng Việt thành 1,726.5
fn doi_so(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '.' => ',',
            ',' => '.',
            c => c,
        })
        .collect()
}
fn bo_tu(s: &str) -> String {
    s.split(',').map(|x| x.split('@').next().unwrap_or("").trim()).collect::<Vec<_>>().join(",")
}

fn doc_hinh(s: &str) -> [Vec<HinhDat>; 3] {
    let mut ra: [Vec<HinhDat>; 3] = Default::default();
    for x in s.split(" + ") {
        let (x, luc) = x.split_once('@').map_or((x.trim(), ""), |(a, b)| (a.trim(), b.trim()));
        let (x, gt) = match x.rsplit_once('=') {
            Some((a, b)) if b.trim().parse::<f32>().is_ok() => (a.trim(), b.trim().parse().unwrap()),
            _ => (x, 0.0),
        };
        let (e, nhan) = x.split_once(' ').unwrap_or((x, ""));
        let e = if e == "." { "" } else { e };
        for (i, n) in ba(nhan).into_iter().enumerate() {
            ra[i].push(HinhDat { e: e.into(), chu: n, gt, luc: if i == 0 { luc.into() } else { String::new() } });
        }
    }
    ra
}
fn doc_nguoi(s: &str) -> Vec<NguoiDat> {
    s.split(" + ")
        .map(|x| {
            let v: Vec<&str> = x.trim().split('.').collect();
            let l = |i: usize| v.get(i).copied().unwrap_or("").to_string();
            NguoiDat { ai: l(0), dang: l(1), mat: l(2), cam: l(3), noi: String::new() }
        })
        .collect()
}
/// "khoá=giá trị khoá=giá trị", giá trị được có dấu cách
fn doc_khoa(s: &str) -> BTreeMap<String, String> {
    let mut m: BTreeMap<String, String> = BTreeMap::new();
    let mut cu = String::new();
    for t in s.split_whitespace() {
        if let Some((k, v)) = t.split_once('=') {
            cu = k.into();
            m.insert(cu.clone(), v.into());
        } else if let Some(v) = m.get_mut(&cu) {
            v.push(' ');
            v.push_str(t);
        }
    }
    m
}

/// Đọc mọi mẫu trong một tệp
pub fn doc_tep(noi_dung: &str, loi: &mut Vec<String>) -> Vec<BaiMau> {
    let mut ra: Vec<BaiMau> = vec![];
    let mut cho_ten = false;
    let mut loi_doc: Option<[String; 3]> = None;
    for dong in noi_dung.lines().map(str::trim_end).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        if let Some(x) = dong.strip_prefix("== ") {
            let v: Vec<&str> = x.split_whitespace().collect();
            let k = kieu::lay(v[1]);
            if k.ma != v[1] {
                loi.push(format!("{}: không có kiểu {}", v[0], v[1]));
            }
            let du = [0, 1, 2].map(|i| DuAn {
                ma: format!("mau/{}", v[0]),
                kieu: v[1].into(),
                dinh_dang: v[2].into(),
                ngu: NGU[i].into(),
                khung: "9:16".into(),
                giong: if i == 2 { dl::giong_cua_kieu(v[1], "zh").into() } else { v[3].into() },
                nhac: v[4].into(),
                ..Default::default()
            });
            ra.push(BaiMau {
                ma: v[0].into(),
                ta: String::new(),
                repo: if v[0].starts_with("tl_") { 8 } else { k.repo },
                du,
            });
            cho_ten = true;
            continue;
        }
        let Some(b) = ra.last_mut() else { continue };
        if cho_ten {
            for (d, t) in b.du.iter_mut().zip(ba(dong)) {
                d.ten = t;
            }
            cho_ten = false;
            continue;
        }
        if let Some(x) = dong.strip_prefix("~ ") {
            b.ta = x.into();
            continue;
        }
        if let Some(x) = dong.strip_prefix("! ") {
            for (k, v) in doc_khoa(x) {
                for d in &mut b.du {
                    if k == "nhac_to" {
                        d.nhac_to = v.parse().unwrap();
                    }
                }
            }
            continue;
        }
        if let Some(x) = dong.strip_prefix("* ") {
            let (a, svg) = x.split_once(" :: ").unwrap();
            let (ma, ten) = a.split_once(' ').unwrap();
            for d in &mut b.du {
                d.rieng.push(HinhRieng { ma: ma.into(), ten: ten.trim().into(), svg: svg.into(), anh: String::new() });
            }
            continue;
        }
        if let Some(x) = dong.strip_prefix("@ ") {
            let m = doc_khoa(x);
            let l = |k: &str| m.get(k).cloned().unwrap_or_default();
            let ten = ba(&l("ten"));
            for (i, d) in b.du.iter_mut().enumerate() {
                d.nhan_vat.push(NhanVat {
                    ma: l("ma"),
                    ten: ten[i].clone(),
                    ao: l("ao"),
                    kieu_ao: l("kieu_ao"),
                    toc: l("toc"),
                    mau_toc: l("mau_toc"),
                    mu: l("mu"),
                    mau_mu: l("mau_mu"),
                    kinh: l("kinh"),
                    rau: l("rau") == "1",
                    mau_rau: l("mau_rau"),
                    da: l("da"),
                    co: l("co").parse().unwrap_or(1.0),
                    giong: if i == 2 { l("giong_zh") } else { l("giong") },
                    ..Default::default()
                });
            }
            continue;
        }
        if let Some(x) = dong.strip_prefix("+ ") {
            let (a, svg) = x.split_once(" :: ").unwrap();
            let (ma, gan) = a.split_once(' ').unwrap();
            for d in &mut b.du {
                if let Some(n) = d.nhan_vat.iter_mut().find(|n| n.ma == ma) {
                    n.manh.push(ManhNV { gan: gan.trim().into(), svg: svg.into() });
                }
            }
            continue;
        }
        if let Some(x) = dong.strip_prefix('>') {
            loi_doc = Some(ba(x.trim()));
            continue;
        }
        let Some(l) = loi_doc.take() else {
            loi.push(format!("{}: dòng lạ: {dong}", b.ma));
            continue;
        };
        let mut phan = dong.split("; ");
        let dau: Vec<&str> = phan.next().unwrap().split_whitespace().collect();
        let mut c = [0, 1, 2].map(|i| Canh {
            loi: l[i].clone(),
            bo_cuc: dau[0].into(),
            boi_canh: dau[1].into(),
            may_quay: dau[2].into(),
            ..Default::default()
        });
        for p in phan {
            let (k, v) = p.split_once('=').unwrap_or((p, ""));
            match k {
                "chu" => {
                    for (c, t) in c.iter_mut().zip(ba(v)) {
                        c.chu = t;
                    }
                }
                "nhan" => {
                    for (c, t) in c.iter_mut().zip(ba(v)) {
                        c.nhan = t;
                    }
                }
                "hinh" => {
                    for (c, t) in c.iter_mut().zip(doc_hinh(v)) {
                        c.hinh = t;
                    }
                }
                "nguoi" => {
                    for c in &mut c {
                        c.nguoi = doc_nguoi(v);
                    }
                }
                "tieng" => {
                    for (i, c) in c.iter_mut().enumerate() {
                        c.tieng = if i == 0 { v.trim().into() } else { bo_tu(v) };
                    }
                }
                "nghi" => {
                    for c in &mut c {
                        c.nghi = v.trim().parse().unwrap();
                    }
                }
                "vai" => {
                    for c in &mut c {
                        c.vai = v.trim().into();
                    }
                }
                "so" => {
                    let (g, d) = v.split_once('|').unwrap_or((v, ""));
                    let d = ba(d);
                    for (i, c) in c.iter_mut().enumerate() {
                        let g = g.trim();
                        c.so = So { gt: if i == 0 { g.into() } else { doi_so(g) }, dv: d[i].clone() };
                    }
                }
                _ => loi.push(format!("{}: trường lạ {k}", b.ma)),
            }
        }
        for (d, c) in b.du.iter_mut().zip(c) {
            d.canh.push(c);
        }
    }
    ra
}

/// Soát mọi mã trong mẫu: hình, bố cục, bối cảnh, dáng, nét mặt, tiếng động, chữ tô nổi
pub fn soat(b: &BaiMau, tieng: &serde_json::Value, loi: &mut Vec<String>) {
    let co = |ds: &[&str], x: &str| ds.contains(&x);
    let bc: Vec<&str> = BO_CUC.iter().map(|x| x.0).collect();
    let nen: Vec<&str> = loi::boi_canh::DS.iter().map(|x| x.0).collect();
    let mq: Vec<&str> = MAY_QUAY.iter().map(|x| x.0).collect();
    let dang: Vec<&str> = TEN_DANG.iter().map(|x| x.0).collect();
    let mat: Vec<&str> = TEN_MAT.iter().map(|x| x.0).collect();
    for (n, d) in b.du.iter().enumerate() {
        let mut bao = |i: usize, s: String| loi.push(format!("{} [{}] cảnh {}: {s}", b.ma, NGU[n], i + 1));
        if dl::dinh_dang(&d.dinh_dang).is_none() {
            bao(0, format!("định dạng {}", d.dinh_dang));
        }
        for (i, c) in d.canh.iter().enumerate() {
            if !co(&bc, &c.bo_cuc) {
                bao(i, format!("bố cục {}", c.bo_cuc));
            }
            if !co(&nen, &c.boi_canh) {
                bao(i, format!("bối cảnh {}", c.boi_canh));
            }
            if !co(&mq, &c.may_quay) {
                bao(i, format!("máy quay {}", c.may_quay));
            }
            if !c.nhan.is_empty() && !c.chu.contains(&c.nhan) {
                bao(i, format!("chữ tô «{}» không nằm trong «{}»", c.nhan, c.chu));
            }
            for h in &c.hinh {
                if !h.e.is_empty() && hinh::lay(&h.e).is_none() {
                    bao(i, format!("thiếu hình {}", h.e));
                }
                if !h.luc.is_empty()
                    && !loi::loi_van::tach_tu(&c.loi)
                        .iter()
                        .any(|w| w.trim_matches(|x: char| !x.is_alphanumeric()) == h.luc)
                {
                    bao(i, format!("không thấy từ «{}» trong lời", h.luc));
                }
            }
            for p in &c.nguoi {
                if !p.ai.is_empty() && !d.nhan_vat.iter().any(|v| v.ma == p.ai) {
                    bao(i, format!("nhân vật {}", p.ai));
                }
                if !co(&dang, &p.dang) {
                    bao(i, format!("dáng {}", p.dang));
                }
                if !co(&mat, &p.mat) {
                    bao(i, format!("nét mặt {}", p.mat));
                }
            }
            for t in c.tieng.split(',').map(str::trim).filter(|t| !t.is_empty()) {
                let (m, w) = t.split_once('@').unwrap_or((t, ""));
                if tieng.get(m).is_none() {
                    bao(i, format!("tiếng động {m}"));
                }
                if !w.is_empty()
                    && !loi::loi_van::tach_tu(&c.loi)
                        .iter()
                        .any(|x| x.trim_matches(|x: char| !x.is_alphanumeric()) == w)
                {
                    bao(i, format!("tiếng động: không thấy từ «{w}» trong lời"));
                }
            }
        }
    }
}

/// Đọc giọng một thứ tiếng của một mẫu, ghi mp3 và điền đoạn tiếng vào từng cảnh. Trả về độ dài (giây).
fn doc_giong(dan: &mut Dan, d: &mut DuAn, ra: &Path, ten: &str, buoc: usize) -> f32 {
    let hz = tieng::HZ as f32;
    let mut x: Vec<f32> = vec![0.0; (hz * 0.1) as usize];
    let mut dai = 0.0;
    for i in 0..d.canh.len() {
        let loi = d.canh[i].loi.trim().to_string();
        if loi.is_empty() {
            dai += d.canh[i].nghi.max(1.5);
            continue;
        }
        let vai = d
            .nhan_vat
            .iter()
            .find(|n| !n.giong.is_empty() && !d.canh[i].vai.is_empty() && n.ma == d.canh[i].vai)
            .map(|n| n.giong.clone())
            .unwrap_or(d.giong.clone());
        let g = dl::giong(&vai, &d.ngu);
        let y = dan.doc(&loi, &d.ngu, Cach { so: g.so, cao: g.cao, nhanh: g.nhanh, tron: g.tron, buoc });
        let a = x.len() as f32 / hz;
        x.extend(&y);
        let b = x.len() as f32 / hz;
        x.extend(vec![0.0; (hz * 0.25) as usize]);
        d.canh[i].am = format!("mau/{ten}@{a:.3}-{b:.3}");
        dai += b - a + 0.35;
    }
    if x.len() > (hz * 0.2) as usize {
        mp3(&ra.join(format!("{ten}.mp3")), &x, 64);
    }
    dai
}

fn nguon() -> PathBuf {
    goc().join("kich_ban_mau")
}
fn ra() -> PathBuf {
    goc().join("app/mau")
}

/// Đọc và soát mọi kịch bản. Có lỗi thì in ra rồi dừng
fn tat_ca() -> Vec<BaiMau> {
    let doc = |p: &Path| fs::read_to_string(p).unwrap_or_else(|e| dung(format!("{}: {e}", p.display())));
    let tieng: serde_json::Value =
        serde_json::from_str(&doc(&goc().join("app/tieng/muc_luc.json"))).expect("mục lục tiếng động");
    let mut tep: Vec<_> = fs::read_dir(nguon())
        .unwrap_or_else(|e| dung(e))
        .flatten()
        .map(|f| f.path())
        .filter(|p| p.extension().is_some_and(|e| e == "txt"))
        .collect();
    tep.sort();
    let mut loi = vec![];
    let mut ds = vec![];
    for t in &tep {
        ds.extend(doc_tep(&doc(t), &mut loi));
    }
    for b in &ds {
        for d in &b.du {
            for r in &d.rieng {
                if let Some(h) = hinh::doc_svg(&r.ma, &r.ten, &r.svg) {
                    hinh::dat(h);
                } else {
                    loi.push(format!("{}: hình riêng {} hỏng", b.ma, r.ma));
                }
            }
        }
        soat(b, &tieng, &mut loi);
    }
    println!("{} mẫu, {} lỗi", ds.len(), loi.len());
    if !loi.is_empty() {
        dung(loi.join("\n"));
    }
    ds
}
/// Lọc theo mã mẫu, theo repo (`repo3`) hoặc `tat`; nhiều cái cách nhau dấu phẩy
fn trung_loc(loc: &str, ma: &str, repo: u64) -> bool {
    loc == "tat" || loc.split(',').any(|x| x == ma || x == format!("repo{repo}"))
}

/// Đọc giọng rồi ghi JSON và mp3
fn doc(loc: &str) {
    let ra = ra();
    let mut ds = tat_ca();
    let mut dan = Dan::default();
    for b in ds.iter_mut().filter(|b| trung_loc(loc, &b.ma, b.repo as u64)) {
        let mut giay = [0.0f32; 3];
        for i in 0..3 {
            let ten = if i == 0 { b.ma.clone() } else { format!("{}_{}", b.ma, NGU[i]) };
            giay[i] = doc_giong(&mut dan, &mut b.du[i], &ra, &ten, 8);
        }
        let v = |d: &DuAn| {
            let mut v = serde_json::to_value(d).unwrap();
            gon(&mut v);
            v
        };
        let j = serde_json::json!({ "du_an": v(&b.du[0]), "dich": { "en": v(&b.du[1]), "zh": v(&b.du[2]) }, "ta": b.ta, "repo": b.repo, "giay": (giay[0] * 10.0).round() / 10.0 });
        fs::write(ra.join(format!("{}.json", b.ma)), serde_json::to_string(&j).unwrap()).unwrap();
        println!("{:12} {:.1}s / {:.1}s / {:.1}s", b.ma, giay[0], giay[1], giay[2]);
    }
    muc_luc(&ds);
}
/// Bỏ các trường rỗng cho tệp gọn
fn gon(v: &mut serde_json::Value) {
    use serde_json::Value::*;
    match v {
        Object(o) => {
            for x in o.values_mut() {
                gon(x);
            }
            o.retain(|_, x| {
                !matches!(x, Null)
                    && x.as_str() != Some("")
                    && !x.as_array().is_some_and(|a| a.is_empty())
                    && !x.as_object().is_some_and(|a| a.is_empty())
                    && x.as_f64() != Some(0.0)
                    && x.as_bool() != Some(false)
            });
        }
        Array(a) => {
            for x in a {
                gon(x);
            }
        }
        _ => {}
    }
}
/// Gộp mục lục của mọi mẫu, đúng thứ tự trong các tệp nguồn
fn muc_luc(ds: &[BaiMau]) {
    let ra = ra();
    let ds: Vec<serde_json::Value> = ds.iter().filter_map(|b| {
        let v: serde_json::Value = serde_json::from_slice(&fs::read(ra.join(format!("{}.json", b.ma))).ok()?).ok()?;
        let d = &v["du_an"];
        Some(serde_json::json!({ "ma": b.ma, "ten": d["ten"], "ta": v["ta"], "repo": v["repo"], "kieu": d["kieu"], "dinh_dang": d["dinh_dang"], "giay": v["giay"], "ngu": NGU }))
    }).collect();
    fs::write(ra.join("muc_luc.json"), serde_json::to_string(&ds).unwrap()).unwrap();
    println!("{} mẫu trong mục lục", ds.len());
}

fn mo(ra: &Path, m: &str, ngu: &str) -> DuAn {
    let mut v: serde_json::Value = serde_json::from_slice(&fs::read(ra.join(format!("{m}.json"))).unwrap()).unwrap();
    serde_json::from_value(if ngu == "vi" { v["du_an"].take() } else { v["dich"][ngu].take() }).unwrap()
}
fn chon(ra: &Path, loc: &str) -> Vec<String> {
    let v: Vec<serde_json::Value> = serde_json::from_slice(&fs::read(ra.join("muc_luc.json")).unwrap()).unwrap();
    v.iter()
        .filter(|x| trung_loc(loc, x["ma"].as_str().unwrap_or(""), x["repo"].as_u64().unwrap_or(0)))
        .map(|x| x["ma"].as_str().unwrap().to_string())
        .collect()
}
fn nap_rieng(d: &DuAn) {
    for r in &d.rieng {
        if let Some(h) = hinh::doc_svg(&r.ma, &r.ten, &r.svg) {
            hinh::dat(h);
        }
    }
}
/// Bảng soát hình: mỗi hàng một mẫu, mỗi cột một cảnh
fn bang(loc: &str, ngu: &str) {
    let (ra, cao) = (ra(), 400);
    if ngu == "zh" {
        nap_phong_trung();
    }
    let ds: Vec<DuAn> = chon(&ra, loc).iter().map(|m| mo(&ra, m, ngu)).collect();
    let Some(dau) = ds.first() else { dung("Không có mẫu nào khớp") };
    let (w, h) = dau.co(540);
    let nw = cao * w / h;
    let cot = ds.iter().map(|d| d.canh.len()).max().unwrap() as i32;
    let mut s = loi::tam::Tam::moi(cot * (nw + 6) + 6, ds.len() as i32 * (cao + 6) + 6);
    s.do_kin(loi::mau::h(0x333333));
    for (j, d) in ds.into_iter().enumerate() {
        nap_rieng(&d);
        let n = d.canh.len();
        let m = moc(&d);
        let mut may = loi::ve::May::moi(d, m.clone(), w, h);
        for i in 0..n {
            let t = m[i].dau + m[i].dai * 0.8;
            let _ = may.ve(t);
            let g = may.ve(t + 0.09).thu(nw, cao);
            s.dan(&g, 6 + i as i32 * (nw + 6), 6 + j as i32 * (cao + 6), 1.0);
        }
    }
    let f = goc().join("bang_mau.png");
    ghi_png(&f, &s);
    println!("Đã ghi {}", f.display());
}
/// Ảnh bìa 3:4 của từng mẫu. Cảnh lấy làm bìa nằm trong `kich_ban_mau/bia_canh.md`
fn bia(loc: &str) {
    let ra = ra();
    let canh: BTreeMap<String, (usize, f32)> = fs::read_to_string(nguon().join("bia_canh.md"))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let v: Vec<&str> = l.split_whitespace().collect();
            Some((v.first()?.to_string(), (v.get(1)?.parse::<usize>().ok()? - 1, v.get(2)?.parse().ok()?)))
        })
        .collect();
    for m in chon(&ra, loc) {
        let mut d = mo(&ra, &m, "vi");
        nap_rieng(&d);
        let (c, l) = canh.get(&m).copied().unwrap_or((0, 0.8));
        let c = c.min(d.canh.len() - 1);
        let mo = moc(&d);
        let t = mo[c].dau + mo[c].dai * l;
        d.phu_de = false;
        let mut may = loi::ve::May::moi(d, mo, 720, 960);
        let _ = may.ve(t);
        let g = may.ve(t + 0.09).thu(360, 480);
        let png = ra.join(format!("{m}.bia.png"));
        ghi_png(&png, &g);
        let xong = std::process::Command::new("ffmpeg")
            .args(["-y", "-loglevel", "error", "-i"])
            .arg(&png)
            .args(["-q:v", "5"])
            .arg(ra.join(format!("{m}.jpg")))
            .status()
            .is_ok_and(|s| s.success());
        let _ = fs::remove_file(png);
        if !xong {
            dung("Cần cài ffmpeg để ghi ảnh jpg");
        }
        println!("{m}");
    }
}

/// Câu nghe thử của từng giọng
fn nghe_thu() {
    let ra = goc().join("app/giong/thu");
    fs::create_dir_all(&ra).unwrap();
    let mut dan = Dan::default();
    for ngu in NGU {
        for g in dl::ds_giong(ngu) {
            let cau = match ngu {
                "en" => "Hi there. This is how I sound. Would I fit your video?".to_string(),
                "zh" => "你好，这就是我的声音。听听看，适合你的视频吗？".to_string(),
                _ => format!("Chào bạn, {} đây. Nghe thử xem giọng này có hợp video của bạn không nhé.", g.ten),
            };
            let mut x = vec![0.0; 2205];
            x.extend(dan.doc(&cau, ngu, Cach { so: g.so, cao: g.cao, nhanh: g.nhanh, tron: g.tron, buoc: 8 }));
            x.extend(vec![0.0; 4410]);
            mp3(&ra.join(format!("{ngu}_{}.mp3", g.ma)), &x, 48);
            println!("{ngu} {}", g.ten);
        }
    }
}

/// `mau <việc> [lọc] [ngữ]`
pub fn chay(a: &[String]) {
    let l = |i: usize, m: &str| a.get(i).cloned().unwrap_or(m.into());
    match l(0, "").as_str() {
        "soat" => { tat_ca(); }
        "doc" => doc(&l(1, "tat")),
        "bia" => bia(&l(1, "tat")),
        "bang" => bang(&l(1, "tat"), &l(2, "vi")),
        "nghe_thu" => nghe_thu(),
        _ => dung("cargo run --release -p cong_cu -- mau <việc>\n  soat                   soát lỗi mọi kịch bản mẫu\n  doc [lọc]              đọc giọng, ghi lại app/mau (cần ffmpeg)\n  bia [lọc]              vẽ lại ảnh bìa (cần ffmpeg)\n  bang [lọc] [vi|en|zh]  vẽ bảng soát hình ra bang_mau.png\n  nghe_thu               đọc lại câu nghe thử của mọi giọng (cần ffmpeg)\nLọc: mã mẫu, repo1 tới repo8, hoặc tat. Nhiều cái thì cách nhau dấu phẩy."),
    }
}

#[cfg(test)]
mod thu {
    use loi::canh::*;
    use std::panic::{catch_unwind, AssertUnwindSafe};

    /// Cảnh thiếu, thừa, sai đủ kiểu, như khi AI trả lời lệch hoặc người dùng xoá trống
    fn canh_la(bo_cuc: &str, loai: usize) -> Canh {
        let h = |e: &str, chu: &str, gt: f32| HinhDat { e: e.into(), chu: chu.into(), gt, luc: "từ".into() };
        let n = |dang: &str, mat: &str| NguoiDat {
            dang: dang.into(),
            mat: mat.into(),
            noi: "1".into(),
            ..Default::default()
        };
        let dai =
            "Một câu rất dài để thử chữ tràn khung khi người viết quên mất là trên màn hình chỉ nên có vài từ thôi";
        let c = Canh {
            bo_cuc: bo_cuc.into(), loi: "Mỗi ngày có một từ mới để nhớ.".into(), ..Default::default()
        };
        match loai {
            0 => c,
            1 => Canh { hinh: vec![h("🐈", "", 0.0)], boi_canh: "bep".into(), may_quay: "vao".into(), ..c },
            2 => Canh {
                chu: "Sáu thứ một lúc".into(),
                hinh: ["🐈", "🇻🇳", "🚢", "🍜", "🌙", "👩‍🚀"]
                    .iter()
                    .zip([5.0, -3.0, 0.0, 9e7, 0.01, 5.0])
                    .map(|(e, g)| h(e, "nhãn hơi dài một chút", g))
                    .collect(),
                nguoi: vec![n("chay", "so"), n("ngu", "ngu"), n("khoc", "khoc")],
                boi_canh: "vu_tru".into(),
                may_quay: "rung".into(),
                ..c
            },
            3 => Canh {
                hinh: (0..5).map(|i| h("", &format!("{}", 1990 + i * 5), 4.0)).collect(),
                may_quay: "trai".into(),
                ..c
            },
            4 => Canh {
                chu: dai.into(),
                nhan: "không có trong câu".into(),
                loi: format!("{dai}. {dai}. {dai}"),
                hinh: vec![h("mã lạ", dai, f32::MAX)],
                nguoi: vec![n("bay_lượn", "???")],
                boi_canh: "chỗ lạ".into(),
                may_quay: "xoay".into(),
                so: So { gt: "không phải số".into(), dv: dai.into() },
                ..c
            },
            _ => Canh {
                loi: String::new(),
                nghi: 0.4,
                chu: " ".into(),
                so: So { gt: "-1.234.567,89".into(), dv: "%".into() },
                hinh: vec![h("🐈", "", -1.0), h("", "", 0.0)],
                ..c
            },
        }
    }
    /// Mọi kiểu hình × mọi cách bày × dữ liệu lạ: không được dừng giữa chừng
    #[test]
    #[ignore = "mất chừng một phút: cargo test --release -p cong_cu -- --ignored"]
    fn moi_to_hop() {
        let kieu: Vec<&str> = loi::kieu::KIEU.iter().map(|k| k.ma).collect();
        let bc: Vec<&str> = BO_CUC.iter().map(|b| b.0).chain(["cach_bay_la"]).collect();
        std::panic::set_hook(Box::new(|_| {}));
        let hong: Vec<String> = std::thread::scope(|s| {
            let bc = &bc;
            let t: Vec<_> = kieu
                .chunks(kieu.len().div_ceil(4))
                .map(|ks| {
                    s.spawn(move || {
                        crate::nap_hinh();
                        let mut hong = vec![];
                        for (i, k) in ks.iter().enumerate() {
                            for loai in 0..6 {
                                let khung = ["9:16", "16:9", "1:1"][(i + loai) % 3];
                                let d = DuAn {
                                    kieu: k.to_string(),
                                    khung: khung.into(),
                                    ten: "Thử".into(),
                                    canh: bc.iter().map(|b| canh_la(b, loai)).collect(),
                                    ..Default::default()
                                };
                                let m = crate::moc(&d);
                                let (w, h) = d.co(180);
                                for (j, b) in bc.iter().enumerate() {
                                    let (mot, mm) = (
                                        DuAn { canh: vec![d.canh[j].clone()], ..d.clone() },
                                        vec![Moc { dau: 0.0, ..m[j].clone() }],
                                    );
                                    let kq = catch_unwind(AssertUnwindSafe(|| {
                                        let mut may = loi::ve::May::moi(mot, mm.clone(), w, h);
                                        for p in [0.0, 0.3, 0.7, 0.999] {
                                            let g = may.ve(mm[0].dai * p);
                                            assert_eq!((g.w, g.h), (w, h));
                                        }
                                    }));
                                    if let Err(e) = kq {
                                        let e = e
                                            .downcast_ref::<String>()
                                            .cloned()
                                            .or(e.downcast_ref::<&str>().map(|s| s.to_string()));
                                        hong.push(format!("{k} {b} {loai} {khung}: {}", e.unwrap_or_default()));
                                    }
                                }
                            }
                        }
                        hong
                    })
                })
                .collect();
            t.into_iter().flat_map(|t| t.join().expect("luồng thử")).collect()
        });
        assert!(hong.is_empty(), "{} tổ hợp hỏng:\n{}", hong.len(), hong.join("\n"));
    }

    #[test]
    fn doc_mot_mau() {
        let mut loi = vec![];
        let ds = super::doc_tep("== x vox giai_thich m1 vui\nTên | Name | 名\n> Có 12 cái. | There are 12. | 有十二个。\nso_lon tron dung; so=1.726,5 | cái | pieces | 个; hinh=🚢 tàu | ship | 船 @cái\n", &mut loi);
        assert!(loi.is_empty(), "{loi:?}");
        let [vi, en, zh] = &ds[0].du;
        assert_eq!((vi.ten.as_str(), en.ten.as_str(), zh.ten.as_str()), ("Tên", "Name", "名"));
        assert_eq!((vi.canh[0].so.gt.as_str(), en.canh[0].so.gt.as_str()), ("1.726,5", "1,726.5"));
        assert_eq!((en.canh[0].hinh[0].chu.as_str(), vi.canh[0].hinh[0].luc.as_str()), ("ship", "cái"));
    }
}
