//! Dự án video: các cảnh, nhân vật, giọng, mốc thời gian. Đây là thứ được lưu lại và là thứ các AI trả về.
use crate::{mem, nguoi::NhanVat};
use serde::{Deserialize, Serialize};
#[derive(Clone, Serialize, Deserialize, Debug, Default, PartialEq)]
#[serde(default)]
pub struct HinhDat {
    #[serde(deserialize_with = "mem::chu")]
    pub e: String,
    #[serde(deserialize_with = "mem::chu")]
    pub chu: String,
    #[serde(deserialize_with = "mem::so")]
    pub gt: f32,
    #[serde(deserialize_with = "mem::chu")]
    pub luc: String,
}
#[derive(Clone, Serialize, Deserialize, Debug, Default, PartialEq)]
#[serde(default)]
pub struct NguoiDat {
    #[serde(deserialize_with = "mem::ma")]
    pub ai: String,
    #[serde(deserialize_with = "mem::ma")]
    pub dang: String,
    #[serde(deserialize_with = "mem::ma")]
    pub mat: String,
    #[serde(deserialize_with = "mem::ma")]
    pub cam: String,
    #[serde(deserialize_with = "mem::chu")]
    pub noi: String,
}
#[derive(Clone, Serialize, Deserialize, Debug, Default, PartialEq)]
#[serde(default)]
pub struct So {
    #[serde(deserialize_with = "mem::chu")]
    pub gt: String,
    #[serde(deserialize_with = "mem::chu")]
    pub dv: String,
}
#[derive(Clone, Serialize, Deserialize, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Canh {
    #[serde(deserialize_with = "mem::chu")]
    pub loi: String,
    #[serde(deserialize_with = "mem::ma")]
    pub vai: String,
    #[serde(deserialize_with = "mem::ma")]
    pub bo_cuc: String,
    #[serde(deserialize_with = "mem::ma")]
    pub boi_canh: String,
    #[serde(deserialize_with = "mem::chu")]
    pub chu: String,
    #[serde(deserialize_with = "mem::chu")]
    pub nhan: String,
    #[serde(deserialize_with = "mem::ds_hinh")]
    pub hinh: Vec<HinhDat>,
    #[serde(deserialize_with = "mem::ds_nguoi")]
    pub nguoi: Vec<NguoiDat>,
    #[serde(deserialize_with = "mem::so_dat")]
    pub so: So,
    #[serde(deserialize_with = "mem::chu")]
    pub tieng: String,
    #[serde(deserialize_with = "mem::ma")]
    pub may_quay: String,
    /// Cảnh không lời thì dài bao lâu (giây)
    #[serde(deserialize_with = "mem::so")]
    pub nghi: f32,
    /// Lời đọc lấy từ tệp có sẵn: "kho/mã@từ-đến" (giọng người dùng nhập) hoặc "mau/mã@từ-đến" (giọng của video mẫu)
    #[serde(skip_serializing_if = "String::is_empty", deserialize_with = "mem::chu")]
    pub am: String,
}
impl Canh {
    /// Tách "kho/mã@từ-đến" thành (tệp, từ, đến)
    pub fn tep_am(&self) -> Option<(String, f32, f32)> {
        let (t, k) = self.am.split_once('@')?;
        let (a, b) = k.split_once('-')?;
        Some((t.to_string(), a.parse().ok()?, b.parse().ok()?))
    }
}
/// Hình riêng của dự án: AI vẽ (SVG) hoặc ảnh người dùng tải lên (cất trong máy, ở đây chỉ giữ mã)
#[derive(Clone, Serialize, Deserialize, Debug, Default, PartialEq)]
#[serde(default)]
pub struct HinhRieng {
    pub ma: String,
    pub ten: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub svg: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub anh: String,
}
/// Đề bài: những gì người dùng đưa vào trước khi AI viết
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct De {
    pub y: String,
    pub tu_lieu: String,
    pub cach: String,
    pub tim: bool,
    pub moi: bool,
    pub dinh_dang: String,
    pub chuyen_muc: String,
    pub tu_chon_kieu: bool,
    pub dai: u32,
    pub y_khac: String,
    pub ngu: String,
    pub anh: Vec<HinhRieng>,
    pub nv: Vec<NhanVat>,
}
impl Default for De {
    fn default() -> Self {
        De {
            y: String::new(),
            tu_lieu: String::new(),
            cach: "viet_lai".into(),
            tim: true,
            moi: false,
            dinh_dang: String::new(),
            chuyen_muc: String::new(),
            tu_chon_kieu: false,
            dai: 45,
            y_khac: String::new(),
            ngu: "vi".into(),
            anh: vec![],
            nv: vec![],
        }
    }
}
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct DuAn {
    pub ma: String,
    pub ten: String,
    pub ngu: String,
    pub kieu: String,
    pub khung: String,
    pub the_loai: String,
    pub canh: Vec<Canh>,
    pub nhan_vat: Vec<NhanVat>,
    pub giong: String,
    pub toc_do: f32,
    pub cao_do: f32,
    pub nhac: String,
    pub nhac_to: f32,
    pub tieng_to: f32,
    pub phu_de: bool,
    pub nguon: Vec<(String, String)>,
    pub rieng: Vec<HinhRieng>,
    pub dinh_dang: String,
    pub de: De,
}
impl Default for DuAn {
    fn default() -> Self {
        DuAn {
            ma: String::new(),
            ten: String::new(),
            ngu: "vi".into(),
            kieu: "nguoi_que".into(),
            khung: "9:16".into(),
            the_loai: String::new(),
            canh: vec![],
            nhan_vat: vec![],
            giong: String::new(),
            toc_do: 1.0,
            cao_do: 0.0,
            nhac: String::new(),
            nhac_to: 0.5,
            tieng_to: 0.7,
            phu_de: true,
            nguon: vec![],
            rieng: vec![],
            dinh_dang: String::new(),
            de: De::default(),
        }
    }
}
impl DuAn {
    pub fn co(&self, dai: i32) -> (i32, i32) {
        match self.khung.as_str() {
            "16:9" => (dai * 16 / 9 / 2 * 2, dai),
            "1:1" => (dai, dai),
            _ => (dai, dai * 16 / 9 / 2 * 2),
        }
    }
}
/// Một từ trong lời đọc: bắt đầu và kết thúc, tính từ đầu cảnh
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tu {
    pub s: String,
    pub a: f32,
    pub b: f32,
}
/// Mốc của một cảnh trên dòng thời gian
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Moc {
    pub dau: f32,
    pub dai: f32,
    pub tu: Vec<Tu>,
    pub mieng: Vec<f32>,
}
impl Moc {
    /// Miệng mở bao nhiêu tại giây `t` của cảnh
    pub fn mo(&self, t: f32) -> f32 {
        if !self.mieng.is_empty() {
            return self.mieng.get((t * 30.0).max(0.0) as usize).copied().unwrap_or(0.0);
        }
        self.tu
            .iter()
            .find(|w| t >= w.a && t < w.b)
            .map(|w| {
                let p = (t - w.a) / (w.b - w.a).max(0.05);
                (p * 3.14159).sin() * 0.8
            })
            .unwrap_or(0.0)
    }
    /// Lúc một từ khoá được đọc tới; không thấy thì chia đều
    pub fn luc(&self, khoa: &str, i: usize, n: usize) -> f32 {
        use crate::chu::bo_dau;
        let k: Vec<String> = bo_dau(khoa)
            .split_whitespace()
            .map(|s| s.trim_matches(|c: char| !c.is_alphanumeric()).to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if !k.is_empty() {
            let w: Vec<String> =
                self.tu.iter().map(|t| bo_dau(&t.s).trim_matches(|c: char| !c.is_alphanumeric()).to_string()).collect();
            for m in (1..=k.len()).rev() {
                if let Some(j) = w.windows(m).position(|x| x == &k[..m]) {
                    return (self.tu[j].a - 0.12).max(0.0);
                }
            }
        }
        if n <= 1 {
            return 0.12;
        }
        let cuoi = self.tu.last().map(|t| t.b).unwrap_or(self.dai);
        0.12 + (cuoi * 0.72) * i as f32 / n as f32
    }
}
/// Lúc từng món trong cảnh hiện ra: theo lời đọc, giữ khoảng cách để không dồn cục. Hình và tiếng động cùng dùng
pub fn cac_luc(c: &Canh, m: &Moc, n: usize) -> Vec<f32> {
    let mot = |i: usize| match c.hinh.get(i) {
        None => m.luc("", i, n),
        Some(h) => m.luc(if h.luc.trim().is_empty() { &h.chu } else { &h.luc }, i, n),
    };
    let mut v: Vec<f32> = (0..n).map(mot).collect();
    if let Some(a) = v.first_mut() {
        *a = a.min(0.7);
    }
    let het = (m.dai - 1.35).max(m.dai * 0.5);
    for i in 0..n {
        let t = if i == 0 { 0.1 } else { v[i - 1] + 0.18 };
        if v[i] < t {
            v[i] = t;
        }
    }
    for i in (0..n).rev() {
        let t = (het - (n - 1 - i) as f32 * 0.22).max(0.08 + i as f32 * 0.1);
        if v[i] > t {
            v[i] = t;
        }
    }
    v
}
/// Ghép các cảnh thành dòng thời gian. `dai[i]` là (độ dài lời đọc, mốc từng từ, độ mở miệng)
pub fn dong(da: &DuAn, dai: &[(f32, Vec<Tu>, Vec<f32>)]) -> Vec<Moc> {
    let mut t = 0.0;
    da.canh
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let (d, tu, m) = dai.get(i).cloned().unwrap_or_default();
            let hoi = if c.bo_cuc == "ket" { 0.9 } else { 0.22 };
            let d = if d > 0.0 { d + hoi } else { c.nghi.clamp(1.2, 12.0).max(1.2) }.max(1.0);
            let m = Moc { dau: t, dai: d, tu, mieng: m };
            t += d;
            m
        })
        .collect()
}
pub const BO_CUC: &[(&str, &str, &str)] = &[
    ("nhan_vat", "Nhân vật", "1-3 nhân vật đứng trong bối cảnh, thêm 0-3 hình đồ vật bên cạnh"),
    ("doi_thoai", "Đối thoại", "2 nhân vật nói chuyện, chữ hiện trong bong bóng"),
    ("vat_the", "Một đồ vật", "1 hình thật to ở giữa, có thể thêm 1 nhân vật nhỏ"),
    ("nhieu_hinh", "Nhiều hình", "2-6 hình có nhãn, hiện lần lượt theo lời"),
    ("so_lon", "Con số lớn", "1 con số to chạy lên, có đơn vị và 1 hình"),
    ("so_sanh", "So sánh", "đúng 2 hình có nhãn, đặt đối nhau; có thể kèm gt"),
    ("danh_sach", "Danh sách", "2-5 dòng, mỗi dòng 1 hình và chữ ngắn"),
    ("bieu_do", "Biểu đồ cột", "2-6 hình có nhãn và gt là số thật để so"),
    ("duong_di", "Đường biểu đồ", "đường tăng giảm, 3-7 điểm có chu và gt là số thật"),
    ("chu_lon", "Chữ lớn", "chỉ một câu ngắn thật to, có thể kèm 1 hình"),
    ("phong_to", "Soi gần", "1 hình được kính lúp phóng to, nhãn chỉ vào"),
    ("hanh_trinh", "Hành trình", "2-5 điểm dừng nối nhau bằng đường đi, hình đầu tiên là thứ di chuyển nếu có gt=1"),
    ("chuoi", "Chuỗi nguyên nhân", "2-4 hình nối bằng mũi tên: cái này dẫn tới cái kia"),
    ("moc_thoi_gian", "Dòng thời gian", "2-5 mốc, chu là năm hoặc lúc nào"),
    ("dam_dong", "Đám đông", "nhiều người cùng làm một việc, 1 nhân vật nổi bật"),
    ("man_hinh", "Màn hình", "điện thoại hoặc máy tính hiện 1-4 dòng chữ, hình"),
    ("cong_thuc", "Công thức", "một công thức ngắn trong chu, đồ thị trong so.dv: parabol, sin, duong_thang, tron"),
    ("anh", "Ảnh của bạn", "một ảnh người dùng tải lên, chiếm gần hết khung"),
    ("mo_man", "Mở đầu", "tên video thật to và 1-2 hình hoặc nhân vật"),
    ("ket", "Kết", "lời kết và nhân vật chào"),
];
pub const MAY_QUAY: &[(&str, &str)] = &[
    ("vao", "Tiến vào"),
    ("ra", "Lùi ra"),
    ("trai", "Lướt sang trái"),
    ("phai", "Lướt sang phải"),
    ("rung", "Rung"),
    ("dung", "Đứng yên"),
];
