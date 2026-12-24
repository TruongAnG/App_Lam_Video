//! Con AI chạy ngay trong máy: không cần mạng, không cần khoá, hỏi bao nhiêu lần cũng được.
//!
//! Mô hình là Gemma 4 E2B của Google (bản nén 4 bit). Tệp mô hình nặng 2,6 GB, lúc chạy chiếm khoảng 1,4 GB RAM.
mod gguf;
mod mo_hinh;
mod nhan;
mod nhom;
mod tach;

use gguf::Gguf;
use mo_hinh::MoHinh;
pub use nhan::nhanh;
use nhom::Nhom;
use std::{
    io,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::Instant,
};
pub use tach::Tach;

/// Dài nhất gồm cả câu hỏi lẫn câu trả lời, tính bằng mẩu chữ
pub const DAI: usize = 8192;
/// Đọc câu hỏi từng nhóm bấy nhiêu mẩu, giữa hai nhóm thì xem người dùng có bấm dừng không
const NHOM: usize = 64;

const BOS: u32 = 2;
const MO_LUOT: u32 = 105;
const HET_LUOT: u32 = 106;
const EOS: u32 = 1;

/// Cách viết: càng nóng càng phóng khoáng, 0 là luôn chọn chữ chắc nhất
#[derive(Clone, Debug)]
pub struct Cach {
    pub nong: f32,
    pub top_k: usize,
    pub top_p: f32,
    pub toi_da: usize,
    pub hat: u64,
}
impl Default for Cach {
    fn default() -> Self {
        Cach { nong: 0.7, top_k: 64, top_p: 0.95, toi_da: 1024, hat: 1 }
    }
}
/// Vì sao ngừng viết
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Het {
    Xong,
    DaiQua,
    BamDung,
    /// nói đi nói lại một đoạn nên bị ngắt
    Lap,
}
#[derive(Debug)]
pub struct Dap {
    pub chu: String,
    pub het: Het,
    /// số mẩu phải đọc, số mẩu đã viết, và số giây cho từng việc
    pub doc: usize,
    pub viet: usize,
    pub giay_doc: f64,
    pub giay_viet: f64,
}
#[derive(Debug)]
pub enum Loi {
    DaiQua,
    Tep(io::Error),
}
impl From<io::Error> for Loi {
    fn from(e: io::Error) -> Loi {
        Loi::Tep(e)
    }
}

pub struct Nao {
    mau: MoHinh,
    tach: Tach,
    cam: Vec<u32>,
    /// các mẩu đang nằm trong bảng nhớ, câu sau giống đoạn đầu thì khỏi đọc lại
    da: Vec<u32>,
    nhom: Nhom,
}

/// Người nói trong một lượt
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Vai {
    /// lời dặn chung
    Dan,
    Nguoi,
    Ai,
}

impl Nao {
    /// `luong` là số luồng tính, `dau_luong` chạy một lần ở đầu mỗi luồng
    pub fn mo(tep: &Path, luong: usize, dau_luong: impl Fn() + Send + Sync + 'static) -> io::Result<Nao> {
        let mut nhom = Nhom::moi(luong.max(1), dau_luong)?;
        nhom.thuc();
        let mut g = Gguf::mo(tep)?;
        let tach = Tach::moi(&mut g)?;
        let mau = MoHinh::mo(&mut nhom, g)?;
        nhom.ngu();
        if mau.so_mau() != tach.len() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "tệp AI hỏng: bảng chữ khác cỡ"));
        }
        let mut cam = tach.dieu_khien();
        cam.retain(|i| ![EOS, HET_LUOT].contains(i));
        Ok(Nao { mau, tach, cam, da: vec![], nhom })
    }
    pub fn tach(&self) -> &Tach {
        &self.tach
    }
    /// Xếp cuộc trò chuyện thành dãy mẩu đúng khuôn mà mô hình đã học
    pub fn xep(&self, loi: &[(Vai, &str)]) -> Vec<u32> {
        let mut v = vec![BOS];
        for (vai, s) in loi {
            let ten = match vai {
                Vai::Dan => "system",
                Vai::Nguoi => "user",
                Vai::Ai => "model",
            };
            v.push(MO_LUOT);
            v.extend(self.tach.tach(&format!("{ten}\n{}", s.trim())));
            v.push(HET_LUOT);
            v.extend(self.tach.tach("\n"));
        }
        v.push(MO_LUOT);
        v.extend(self.tach.tach("model\n"));
        v
    }
    /// Hỏi và chờ viết xong. `nghe` nhận từng đoạn chữ mới.
    pub fn hoi(
        &mut self,
        loi: &[(Vai, &str)],
        c: &Cach,
        dung: &AtomicBool,
        nghe: &mut dyn FnMut(&str),
    ) -> Result<Dap, Loi> {
        let v = self.xep(loi);
        if v.len() + 16 > DAI {
            return Err(Loi::DaiQua);
        }
        let Nao { mau, tach, cam, da, nhom } = self;
        nhom.thuc();
        let r = viet(nhom, mau, tach, cam, da, v, c, dung, nghe);
        nhom.ngu();
        r
    }
}

#[allow(clippy::too_many_arguments)]
fn viet(
    p: &mut Nhom,
    mau: &mut MoHinh,
    tach: &Tach,
    cam: &[u32],
    da: &mut Vec<u32>,
    v: Vec<u32>,
    c: &Cach,
    dung: &AtomicBool,
    nghe: &mut dyn FnMut(&str),
) -> Result<Dap, Loi> {
    let t = Instant::now();
    // phần đầu giống câu trước thì giữ, nhưng luôn đọc lại ít nhất một mẩu để có điểm cho chữ tiếp theo
    let chung = v.iter().zip(da.iter()).take_while(|(a, b)| a == b).count().min(v.len() - 1).min(mau.da());
    mau.ve(chung);
    da.truncate(chung);
    let mut dap =
        Dap { chu: String::new(), het: Het::DaiQua, doc: v.len() - chung, viet: 0, giay_doc: 0.0, giay_viet: 0.0 };
    let mut diem = vec![];
    let mut con = &v[chung..];
    while !con.is_empty() {
        if dung.load(Ordering::Relaxed) {
            dap.het = Het::BamDung;
            return Ok(dap);
        }
        let (a, b) = con.split_at(con.len().min(NHOM));
        con = b;
        if let Some(d) = mau.doc(p, a, con.is_empty())? {
            diem = d;
        }
        da.extend_from_slice(a);
    }
    dap.giay_doc = t.elapsed().as_secs_f64();
    let t = Instant::now();
    let mut so = Xuc(c.hat);
    let mut cho: Vec<u8> = vec![];
    let dau = da.len();
    let toi_da = c.toi_da.min(DAI - v.len());
    while dap.viet < toi_da {
        if dung.load(Ordering::Relaxed) {
            dap.het = Het::BamDung;
            break;
        }
        for i in cam {
            diem[*i as usize] = f32::NEG_INFINITY;
        }
        let m = chon(&diem, mau.ep, c, &mut so);
        if m == EOS || m == HET_LUOT {
            dap.het = Het::Xong;
            break;
        }
        dap.viet += 1;
        tach.ghep(m, &mut cho);
        // chữ có dấu có thể nằm ở hai mẩu, chờ đủ rồi mới đưa ra
        let du = match std::str::from_utf8(&cho) {
            Ok(_) => cho.len(),
            Err(e) if e.error_len().is_some() => cho.len(),
            Err(e) => e.valid_up_to(),
        };
        if du > 0 {
            let s = String::from_utf8_lossy(&cho[..du]).into_owned();
            nghe(&s);
            dap.chu.push_str(&s);
            cho.drain(..du);
        }
        if lap(&da[dau..], m) {
            dap.het = Het::Lap;
            break;
        }
        diem = mau.doc(p, &[m], true)?.expect("đã xin điểm");
        da.push(m);
    }
    dap.giay_viet = t.elapsed().as_secs_f64();
    Ok(dap)
}

/// Mẩu mới có làm thành lần thứ tư của cùng một đoạn không
fn lap(da: &[u32], moi: u32) -> bool {
    let lay = |i: usize| if i == 0 { moi } else { da[da.len() - i] };
    (1..=80).any(|k| {
        let can = (k * 4).max(40);
        da.len() + 1 >= can + k && (0..can).all(|i| lay(i) == lay(i + k))
    })
}

struct Xuc(u64);
impl Xuc {
    fn so(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// Chọn mẩu tiếp theo trong nhóm mẩu có điểm cao nhất
fn chon(diem: &[f32], ep: f32, c: &Cach, so: &mut Xuc) -> u32 {
    let k = if c.nong <= 0.0 { 1 } else { c.top_k.clamp(1, 256) };
    // giữ k điểm cao nhất, xếp giảm dần
    let mut cao: Vec<(f32, u32)> = Vec::with_capacity(k + 1);
    let mut nguong = f32::NEG_INFINITY;
    for (i, d) in diem.iter().enumerate() {
        if *d > nguong {
            let cho = cao.partition_point(|x| x.0 >= *d);
            cao.insert(cho, (*d, i as u32));
            cao.truncate(k);
            if cao.len() == k {
                nguong = cao[k - 1].0;
            }
        }
    }
    let Some(dau) = cao.first().copied() else { return EOS };
    if k == 1 {
        return dau.1;
    }
    let ep = |x: f32| if ep > 0.0 { (x / ep).tanh() * ep } else { x };
    let lon = ep(dau.0);
    let mut xs: Vec<f32> = cao.iter().map(|x| ((ep(x.0) - lon) / c.nong).exp()).collect();
    let tong: f32 = xs.iter().sum();
    let mut cong = 0.0;
    let giu = xs.iter().position(|x| {
        cong += x / tong;
        cong >= c.top_p
    });
    if let Some(i) = giu {
        xs.truncate(i + 1);
    }
    let mut r = so.so() * xs.iter().sum::<f32>();
    for (x, (_, id)) in xs.iter().zip(&cao) {
        r -= x;
        if r <= 0.0 {
            return *id;
        }
    }
    dau.1
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn biet_lap() {
        let mut v = vec![];
        for _ in 0..4 {
            v.extend(1..=20u32);
        }
        assert!(!lap(&v[..79], 20));
        v.extend(1..20);
        assert!(lap(&v, 20));
        assert!(!lap(&v, 21));
        let v: Vec<u32> = (0..500).collect();
        assert!(!lap(&v, 500));
    }
    #[test]
    fn chon_dung() {
        let d = [0.1, 5.0, -3.0, 4.9, 1.0];
        let mut x = Xuc(1);
        assert_eq!(chon(&d, 30.0, &Cach { nong: 0.0, ..Default::default() }, &mut x), 1);
        // nhóm hẹp thì chỉ ra hai mẩu đầu
        let c = Cach { nong: 1.0, top_k: 2, top_p: 1.0, ..Default::default() };
        let mut dem = [0; 5];
        for _ in 0..1000 {
            dem[chon(&d, 30.0, &c, &mut x) as usize] += 1;
        }
        assert!(dem[1] > 450 && dem[3] > 400 && dem[0] + dem[2] + dem[4] == 0, "{dem:?}");
    }
}
