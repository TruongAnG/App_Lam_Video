//! Trộn: giọng đọc ở giữa, nhạc nền tự nhỏ lại khi có người nói, tiếng động rơi đúng lúc hình hiện.
use crate::{giai_ma::Am, HZ};
use loi::{
    canh::{cac_luc, DuAn, Moc},
    kieu::{lay, Ch, Chat},
    ve::chuyen,
};
use std::sync::Arc;
/// Một tiếng động trên dòng thời gian; `keo` là độ dài khi tiếng được lặp làm nền
#[derive(Clone, Debug, PartialEq)]
pub struct SuKien {
    pub t: f32,
    pub khoa: String,
    pub to: f32,
    pub keo: Option<f32>,
}
/// Tiếng nền hợp với bối cảnh
pub fn nen_cua(boi_canh: &str) -> Option<&'static str> {
    Some(match boi_canh {
        "bien" => "nen_song",
        "duoi_nuoc" => "nen_bong",
        "rung" | "dong_que" => "nen_chim",
        "mua" => "nen_mua",
        "pho_viet" | "duong" | "thanh_pho" => "nen_xe",
        "nha_may" => "nen_may",
        "bang_tuyet" | "nui" | "sa_mac" => "nen_gio",
        "the_thao" => "nen_ngoai_troi",
        _ => return None,
    })
}
/// Các tiếng động của cả phim, suy từ cảnh và kiểu hình
pub fn su_kien(da: &DuAn, moc: &[Moc]) -> Vec<SuKien> {
    let k = lay(&da.kieu);
    let mut o: Vec<SuKien> = vec![];
    let mut nen: Option<(&str, f32, f32)> = None;
    let hien = match k.chat {
        Chat::Giay | Chat::Vox => "giay_dan",
        Chat::But | Chat::Chi | Chat::Gach => "tach",
        Chat::Muc | Chat::Truyen => "bup",
        _ if k.hau.diem > 0 || k.ba == Some(loi::kieu::Ba::Khoi) => "bat",
        _ => "bong_bong",
    };
    for (i, (c, m)) in da.canh.iter().zip(moc).enumerate() {
        let ch = chuyen(k, da, i);
        let (s, to) = match ch {
            Ch::Cat => ("", 0.0),
            Ch::Giay => ("giay_lat", 0.55),
            Ch::Nhieu => ("nhieu", 0.3),
            Ch::Phong => ("vut_nhanh", 0.5),
            Ch::Sap => ("dat_xuong", 0.5),
            Ch::Tron | Ch::Den | Ch::Mo => ("vut_nhe", 0.4),
            Ch::Diem => ("vut_nhe", 0.4),
            _ => ("vut", 0.5),
        };
        if i > 0 && !s.is_empty() {
            o.push(SuKien { t: (m.dau - 0.04).max(0.0), khoa: s.into(), to, keo: None });
        }
        // hình hiện lần lượt
        let n = c.hinh.len().min(6);
        let co = !matches!(
            c.bo_cuc.as_str(),
            "anh" | "chu_lon" | "phong_to" | "doi_thoai" | "dam_dong" | "cong_thuc" | "duong_di" | "hanh_trinh"
        );
        if co && n > 0 {
            let mut truoc = -1.0f32;
            for (j, t) in cac_luc(c, m, n).into_iter().enumerate() {
                if t - truoc < 0.3 || (j == 0 && i > 0 && !s.is_empty() && t < 0.35) {
                    continue;
                }
                truoc = t;
                o.push(SuKien { t: m.dau + t, khoa: hien.into(), to: 0.3, keo: None });
            }
        }
        if c.bo_cuc == "so_lon" {
            o.push(SuKien { t: m.dau + (0.95f32).min(m.dai * 0.6), khoa: "ting".into(), to: 0.42, keo: None });
        }
        if c.bo_cuc == "phong_to" {
            o.push(SuKien { t: m.dau + (m.dai * 0.3).min(0.6), khoa: "phong_to".into(), to: 0.3, keo: None });
        }
        // tiếng người viết kịch bản chọn: "khoá" hoặc "khoá@từ được đọc tới"
        for t in c.tieng.split([',', ';']).map(str::trim).filter(|t| !t.is_empty()).take(3) {
            let (khoa, tu) = t.split_once('@').unwrap_or((t, ""));
            let luc = if tu.is_empty() { 0.12 } else { m.luc(tu, 0, 1) };
            o.push(SuKien {
                t: m.dau + luc,
                khoa: khoa.trim().into(),
                to: 0.8,
                keo: if khoa.starts_with("nen_") { Some(m.dai) } else { None },
            });
        }
        // nền của bối cảnh, nối liền khi các cảnh kề nhau cùng chỗ
        let moi = nen_cua(&c.boi_canh)
            .filter(|_| !matches!(k.nen, loi::kieu::Nen::Giay | loi::kieu::Nen::Rieng(_)) && !c.tieng.contains("nen_"));
        match (&mut nen, moi) {
            (Some(a), Some(b)) if a.0 == b => a.2 = m.dau + m.dai,
            (a, b) => {
                if let Some((s, x, y)) = a.take() {
                    o.push(SuKien { t: x, khoa: s.into(), to: 0.22, keo: Some(y - x) });
                }
                *a = b.map(|b| (b, m.dau, m.dau + m.dai));
            }
        }
    }
    if let Some((s, x, y)) = nen {
        o.push(SuKien { t: x, khoa: s.into(), to: 0.22, keo: Some(y - x) });
    }
    o.sort_by(|a, b| a.t.total_cmp(&b.t));
    o
}
/// Độ to trung bình của phần có tiếng
fn rms_noi(x: &[f32]) -> f32 {
    let m: Vec<f32> = x.chunks(882).map(|c| c.iter().map(|v| v * v).sum::<f32>() / c.len() as f32).collect();
    let to = m.iter().fold(0.0f32, |a, v| a.max(*v));
    let c: Vec<f32> = m.into_iter().filter(|v| *v > to * 0.01).collect();
    if c.is_empty() {
        0.0
    } else {
        (c.iter().sum::<f32>() / c.len() as f32).sqrt()
    }
}
/// Hai bộ lọc chuẩn hoá độ to theo tai người (BS.1770) ở 44,1 kHz
fn loc_tai(x: &[f32]) -> Vec<f32> {
    let hai = |x: &[f32], b: [f64; 3], a: [f64; 2]| -> Vec<f32> {
        let (mut x1, mut x2, mut y1, mut y2) = (0.0f64, 0.0, 0.0, 0.0);
        x.iter()
            .map(|v| {
                let v = *v as f64;
                let y = b[0] * v + b[1] * x1 + b[2] * x2 - a[0] * y1 - a[1] * y2;
                x2 = x1;
                x1 = v;
                y2 = y1;
                y1 = y;
                y as f32
            })
            .collect()
    };
    hai(
        &hai(
            x,
            [1.5308412300503478, -2.6509799951547297, 1.169079079921587],
            [-1.6636551132560204, 0.7125954280732254],
        ),
        [1.0, -2.0, 1.0],
        [-1.9891696736297957, 0.9891990357870394],
    )
}
/// Độ to tổng (LUFS), bỏ qua các quãng im
pub fn lufs(k: &[Vec<f32>; 2]) -> f32 {
    let (a, b) = (loc_tai(&k[0]), loc_tai(&k[1]));
    let w = HZ as usize * 4 / 10;
    let s = w / 4;
    let mut v = vec![];
    let mut i = 0;
    while i + w <= a.len() {
        let e = a[i..i + w].iter().zip(&b[i..i + w]).map(|(x, y)| x * x + y * y).sum::<f32>() / w as f32;
        v.push(e);
        i += s;
    }
    let l = |e: f32| -0.691 + 10.0 * e.max(1e-12).log10();
    let v: Vec<f32> = v.into_iter().filter(|e| l(*e) > -70.0).collect();
    if v.is_empty() {
        return -70.0;
    }
    let tb = v.iter().sum::<f32>() / v.len() as f32;
    let ng = l(tb) - 10.0;
    let v: Vec<f32> = v.into_iter().filter(|e| l(*e) > ng).collect();
    l(v.iter().sum::<f32>() / v.len().max(1) as f32)
}
/// Chặn đỉnh, nhìn trước 5 ms để không vỡ tiếng
fn chan(k: &mut [Vec<f32>; 2], tran: f32) {
    let n = k[0].len();
    let nt = (HZ as usize * 5) / 1000;
    let can: Vec<f32> = (0..n)
        .map(|i| {
            let p = k[0][i].abs().max(k[1][i].abs());
            if p > tran {
                tran / p
            } else {
                1.0
            }
        })
        .collect();
    let mut g = 1.0f32;
    let nha = 1.0 - (-1.0 / (0.09 * HZ as f32)).exp();
    let bat = 1.0 - (-1.0 / (0.0012 * HZ as f32)).exp();
    let mut dq: std::collections::VecDeque<usize> = Default::default();
    let mut j = 0;
    for i in 0..n {
        while j < n && j <= i + nt {
            while dq.back().is_some_and(|b| can[*b] >= can[j]) {
                dq.pop_back();
            }
            dq.push_back(j);
            j += 1;
        }
        while dq.front().is_some_and(|f| *f < i) {
            dq.pop_front();
        }
        let m = dq.front().map_or(1.0, |f| can[*f]);
        g += (m - g) * if m < g { bat } else { nha };
        let q = g.min(can[i].max(m));
        for k in k.iter_mut() {
            k[i] = (k[i] * q).clamp(-tran, tran);
        }
    }
}
/// Lặp nhạc cho đủ dài; `vong` là số mẫu của một vòng
fn lap(x: &[f32], vong: usize, n: usize) -> Vec<f32> {
    let v = vong.clamp(1, x.len().max(1));
    if x.is_empty() {
        return vec![0.0; n];
    }
    (0..n).map(|i| x[i % v]).collect()
}
/// Vật liệu để trộn
pub struct Lieu<'a> {
    pub giong: &'a [&'a [f32]],
    pub nhac: Option<&'a Am>,
    /// một vòng nhạc dài bao nhiêu giây
    pub vong: f32,
}
/// Trộn thành hai kênh, độ to chung khoảng −14 LUFS
pub fn tron(da: &DuAn, moc: &[Moc], l: &Lieu, lay_tieng: &mut dyn FnMut(&str) -> Option<Arc<Am>>) -> [Vec<f32>; 2] {
    let hz = HZ as f32;
    let dai = moc.last().map_or(0.0, |m| m.dau + m.dai) + 0.25;
    let n = (dai * hz) as usize;
    let mut giong = vec![0.0f32; n];
    for (g, m) in l.giong.iter().zip(moc) {
        let r = rms_noi(g);
        if r < 1e-5 {
            continue;
        }
        let q = (0.12 / r).clamp(0.3, 6.0);
        let o = (m.dau * hz) as usize;
        let mm = (0.004 * hz) as usize;
        for (i, v) in g.iter().enumerate() {
            if o + i >= n {
                break;
            }
            let f = (i.min(g.len() - i) as f32 / mm as f32).min(1.0);
            giong[o + i] += v * q * f;
        }
    }
    let mut k = [giong.clone(), giong.clone()];
    if let Some(nh) = l.nhac.filter(|_| da.nhac_to > 0.001) {
        let (a, b) = (&nh.k[0], nh.k.get(1).unwrap_or(&nh.k[0]));
        let r = rms_noi(a).max(1e-4);
        let v = if l.vong > 0.5 { (l.vong * nh.hz as f32) as usize } else { a.len() };
        let v = v.min(a.len());
        let goc = 0.075 / r * (da.nhac_to * 2.0).powf(1.4);
        let (x, y) = (lap(a, v, n), lap(b, v, n));
        let (mut e, mut g) = (0.0f32, 1.0f32);
        let (bat, nha) = (1.0 - (-1.0 / (0.05 * hz)).exp(), 1.0 - (-1.0 / (0.4 * hz)).exp());
        let truoc = (0.12 * hz) as usize;
        for i in 0..n {
            let p = giong.get(i + truoc).copied().unwrap_or(0.0).abs();
            e += (p - e) * if p > e { bat } else { nha * 0.5 };
            let dich = 1.0 - 0.64 * (e * 14.0).min(1.0);
            g += (dich - g) * if dich < g { bat * 0.3 } else { nha };
            let t = i as f32 / hz;
            let f = (t / 0.4).min(1.0) * ((dai - t) / 1.4).clamp(0.0, 1.0);
            let q = goc * g * f;
            k[0][i] += x[i] * q;
            k[1][i] += y[i] * q;
        }
    }
    if da.tieng_to > 0.001 {
        for s in su_kien(da, moc) {
            let Some(a) = lay_tieng(&s.khoa) else { continue };
            let x = &a.k[0];
            let y = a.k.get(1).unwrap_or(x);
            if x.is_empty() {
                continue;
            }
            let dinh = x.iter().fold(0.0f32, |a, v| a.max(v.abs())).max(1e-4);
            let r = rms_noi(x).max(1e-4);
            let q = (0.17 / r).min(0.62 / dinh) * s.to * da.tieng_to * 1.4;
            let o = (s.t * hz) as usize;
            match s.keo {
                None => {
                    for i in 0..x.len() {
                        if o + i >= n {
                            break;
                        }
                        k[0][o + i] += x[i] * q;
                        k[1][o + i] += y[i] * q;
                    }
                }
                Some(d) => {
                    let m = (d * hz) as usize;
                    let mm = (0.5 * hz).min(m as f32 / 3.0);
                    let noi = (x.len() / 6).min((0.5 * hz) as usize).max(1);
                    let v = x.len() - noi;
                    for i in 0..m {
                        if o + i >= n {
                            break;
                        }
                        let j = i % v;
                        let tr = |c: &Vec<f32>| {
                            if i >= v && j < noi {
                                let f = j as f32 / noi as f32;
                                c[j] * f + c[v + j] * (1.0 - f)
                            } else {
                                c[j]
                            }
                        };
                        let f = (i as f32 / mm).min((m - i) as f32 / mm).min(1.0);
                        k[0][o + i] += tr(x) * q * f;
                        k[1][o + i] += tr(y) * q * f;
                    }
                }
            }
        }
    }
    // hai lượt: chặn đỉnh làm tiếng nhỏ đi một chút, lượt sau bù lại. Đỉnh để thấp hơn 0 dB vì nén AAC làm nó nhô lên.
    for _ in 0..2 {
        let g = 10f32.powf((-14.0 - lufs(&k)).clamp(-20.0, 14.0) / 20.0);
        for v in k.iter_mut().flatten() {
            *v *= g;
        }
        chan(&mut k, 0.76);
    }
    k
}
/// Ghi tệp WAV 16 bit
pub fn wav(k: &[Vec<f32>], hz: u32) -> Vec<u8> {
    let c = k.len() as u16;
    let n = k.first().map_or(0, |k| k.len());
    let d = (n * c as usize * 2) as u32;
    let mut o = Vec::with_capacity(d as usize + 44);
    o.extend(b"RIFF");
    o.extend((d + 36).to_le_bytes());
    o.extend(b"WAVEfmt ");
    o.extend(16u32.to_le_bytes());
    o.extend(1u16.to_le_bytes());
    o.extend(c.to_le_bytes());
    o.extend(hz.to_le_bytes());
    o.extend((hz * c as u32 * 2).to_le_bytes());
    o.extend((c * 2).to_le_bytes());
    o.extend(16u16.to_le_bytes());
    o.extend(b"data");
    o.extend(d.to_le_bytes());
    for i in 0..n {
        for k in k {
            o.extend(((k[i].clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
        }
    }
    o
}
/// Nén cả bản trộn thành các gói AAC
pub fn nen_aac(k: &[Vec<f32>; 2], bit: u32) -> Vec<Vec<u8>> {
    let mut e = crate::aac::SoftwareAacEncoder::new(HZ, 2, Some(bit));
    let mut o = vec![];
    for i in (0..k[0].len()).step_by(16384) {
        let j = (i + 16384).min(k[0].len());
        o.extend(e.encode(&[&k[0][i..j], &k[1][i..j]]));
    }
    o.extend(e.finish());
    o
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chan_dinh() {
        let mut k = [
            (0..44100).map(|i| (i as f32 * 0.07).sin() * if i > 20000 { 1.8 } else { 0.3 }).collect::<Vec<_>>(),
            vec![0.0; 44100],
        ];
        chan(&mut k, 0.87);
        assert!(k[0].iter().all(|v| v.abs() <= 0.8701));
        assert!(k[0][..15000].iter().fold(0.0f32, |a, v| a.max(v.abs())) > 0.29);
    }
    #[test]
    fn do_to_chuan() {
        let k = [
            (0..44100 * 3).map(|i| (i as f32 / 44100.0 * 997.0 * std::f32::consts::TAU).sin()).collect::<Vec<_>>(),
            vec![0.0; 44100 * 3],
        ];
        let l = lufs(&k);
        assert!((l + 3.01).abs() < 0.12, "{l}");
    }
    #[test]
    fn nen_roi_giai_nen() {
        let x: Vec<f32> =
            (0..44100).map(|i| (i as f32 / 44100.0 * 440.0 * std::f32::consts::TAU).sin() * 0.4).collect();
        let g = nen_aac(&[x.clone(), x.clone()], 128000);
        assert!(g.len() > 42 && g.len() < 47, "{}", g.len());
    }
}
