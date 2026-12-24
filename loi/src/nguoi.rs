//! Nhân vật: khung xương, 27 tư thế, 18 nét mặt, tóc, mũ, áo, và các mảng vẽ riêng do trợ lý tạo.
//! Khung xương phát triển từ chars.js của skill stick-figure (claude-animation-skills, MIT).
use crate::{
    duong::*,
    hinh::{doc_manh, Manh},
    mau::*,
    mem,
    nhip::*,
    tam::*,
};
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, PartialEq)]
pub enum Than {
    Ao,
    Que,
    Mot,
}
#[derive(Clone, Copy, PartialEq)]
pub enum MatK {
    Trang,
    Cham,
    Banh,
    Sang,
    Khong,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Phu {
    Phang,
    Gach,
    Chi,
    Phan,
    Nuoc,
    Cham,
}
/// Cách một kiểu hình vẽ con người
#[derive(Clone, Copy)]
pub struct KN {
    pub muc: Mau,
    pub mat: MatK,
    pub muc_mat: Mau,
    pub trang: Mau,
    pub da: Mau,
    pub da_toi: Option<Mau>,
    pub lw: f32,
    pub chi: f32,
    pub than: Than,
    pub gang: Option<Mau>,
    pub dep: Option<Mau>,
    pub ma: Option<Mau>,
    pub bong: Option<Mau>,
    pub toi: f32,
    pub ao: fn(Mau) -> Mau,
    pub to: fn(Mau) -> Mau,
    pub toc: fn(Mau) -> Mau,
    pub vien: Option<(Mau, f32)>,
    pub ria: Option<Mau>,
    pub cao_su: bool,
    pub phu: Phu,
    pub mieng: Mau,
    pub luoi: Mau,
    pub dau: f32,
    pub run: f32,
}
pub const NGUYEN: fn(Mau) -> Mau = |c| c;
pub const NG: KN = KN {
    muc: h(0x221c22),
    mat: MatK::Trang,
    muc_mat: h(0x221c22),
    trang: TRANG,
    da: h(0xf8f4ec),
    da_toi: Some(h(0xdcd5ca)),
    lw: 0.017,
    chi: 0.028,
    than: Than::Ao,
    gang: None,
    dep: None,
    ma: Some(ha(0xf07878, 0.4)),
    bong: Some(ha(0x28141e, 0.22)),
    toi: 0.18,
    ao: NGUYEN,
    to: NGUYEN,
    toc: NGUYEN,
    vien: None,
    ria: None,
    cao_su: false,
    phu: Phu::Phang,
    mieng: h(0x7a2630),
    luoi: h(0xe8707a),
    dau: 1.0,
    run: 0.0,
};
#[derive(Clone, Serialize, Deserialize, Default, Debug, PartialEq)]
#[serde(default)]
pub struct ManhNV {
    #[serde(deserialize_with = "mem::ma")]
    pub gan: String,
    #[serde(deserialize_with = "mem::chu")]
    pub svg: String,
}
/// Hồ sơ một nhân vật, lưu được và trợ lý sửa được
#[derive(Clone, Serialize, Deserialize, Default, Debug, PartialEq)]
#[serde(default)]
pub struct NhanVat {
    #[serde(deserialize_with = "mem::chu")]
    pub ma: String,
    #[serde(deserialize_with = "mem::chu")]
    pub ten: String,
    #[serde(deserialize_with = "mem::chu")]
    pub ta: String,
    #[serde(deserialize_with = "mem::ma")]
    pub ao: String,
    #[serde(deserialize_with = "mem::ma")]
    pub kieu_ao: String,
    #[serde(deserialize_with = "mem::ma")]
    pub toc: String,
    #[serde(deserialize_with = "mem::ma")]
    pub mau_toc: String,
    #[serde(deserialize_with = "mem::ma")]
    pub mu: String,
    #[serde(deserialize_with = "mem::ma")]
    pub mau_mu: String,
    #[serde(deserialize_with = "mem::ma")]
    pub kinh: String,
    #[serde(deserialize_with = "mem::co")]
    pub rau: bool,
    #[serde(deserialize_with = "mem::ma")]
    pub mau_rau: String,
    #[serde(deserialize_with = "mem::ma")]
    pub da: String,
    #[serde(deserialize_with = "mem::ma")]
    pub chi: String,
    #[serde(deserialize_with = "mem::ma")]
    pub dau: String,
    #[serde(deserialize_with = "mem::co")]
    pub an_mat: bool,
    #[serde(deserialize_with = "mem::so")]
    pub co: f32,
    #[serde(deserialize_with = "mem::ma")]
    pub giong: String,
    #[serde(deserialize_with = "mem::ds")]
    pub manh: Vec<ManhNV>,
}
#[derive(Clone)]
pub struct Gan {
    pub gan: G,
    pub manh: Vec<Manh>,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum G {
    SauDau,
    Dau,
    TruocDau,
    SauLung,
    Than,
    TayTrai,
    TayPhai,
    Chan,
}
/// Nhân vật đã đọc màu và mảng, sẵn sàng để vẽ
#[derive(Clone)]
pub struct Vai {
    pub ma: String,
    pub ten: String,
    pub ao: Mau,
    pub kieu_ao: String,
    pub toc: String,
    pub mau_toc: Mau,
    pub mu: String,
    pub mau_mu: Option<Mau>,
    pub kinh: String,
    pub rau: bool,
    pub mau_rau: Mau,
    pub da: Option<Mau>,
    pub chi: Option<Mau>,
    pub dau: String,
    pub an_mat: bool,
    pub co: f32,
    pub manh: Vec<Gan>,
}
impl Vai {
    pub fn tu(n: &NhanVat) -> Vai {
        let m = |s: &str, x: u32| Mau::doc(s).unwrap_or(h(x));
        let o = |s: &str| if s.is_empty() { None } else { Mau::doc(s) };
        let manh = n
            .manh
            .iter()
            .filter_map(|p| {
                let g = match p.gan.as_str() {
                    "sau_dau" => G::SauDau,
                    "dau" => G::Dau,
                    "truoc_dau" | "mat" | "mu" => G::TruocDau,
                    "sau_lung" | "canh" | "duoi" => G::SauLung,
                    "than" | "ao" => G::Than,
                    "tay_trai" => G::TayTrai,
                    "tay" | "tay_phai" => G::TayPhai,
                    "chan" | "giay" => G::Chan,
                    _ => return None,
                };
                let v = doc_manh(&p.svg).0;
                (!v.is_empty()).then_some(Gan { gan: g, manh: v })
            })
            .collect();
        Vai {
            ma: n.ma.clone(),
            ten: n.ten.clone(),
            ao: m(&n.ao, 0xe0392f),
            kieu_ao: n.kieu_ao.clone(),
            toc: n.toc.clone(),
            mau_toc: m(&n.mau_toc, 0x3a2a26),
            mu: n.mu.clone(),
            mau_mu: o(&n.mau_mu),
            kinh: n.kinh.clone(),
            rau: n.rau,
            mau_rau: m(&n.mau_rau, 0xefe9e0),
            da: o(&n.da),
            chi: o(&n.chi),
            dau: n.dau.clone(),
            an_mat: n.an_mat,
            co: if n.co > 0.3 && n.co < 1.6 { n.co } else { 1.0 },
            manh,
        }
    }
}
#[derive(Clone, Copy)]
pub enum K {
    G(f32, f32),
    I(f32, f32),
}
#[derive(Clone, Copy, PartialEq)]
pub enum Vat {
    Khong,
    Tay,
    O(f32, f32),
}
#[derive(Clone, Copy)]
pub struct Dang {
    pub tay: [K; 2],
    pub chan: [(f32, f32); 2],
    pub dau: f32,
    pub vai: f32,
    pub nhun: f32,
    pub ha: f32,
    pub nghieng: f32,
    pub lac: f32,
    pub xoay: f32,
    pub bay: f32,
    pub ghe: bool,
    pub vat: Vat,
    pub zzz: bool,
    pub tim: bool,
    pub mo_hoi: bool,
    pub sau: bool,
}
const D0: Dang = Dang {
    tay: [K::G(0.3, -0.12); 2],
    chan: [(0.1, -0.04); 2],
    dau: 0.0,
    vai: 0.0,
    nhun: 0.0,
    ha: 0.0,
    nghieng: 0.0,
    lac: 0.0,
    xoay: 0.0,
    bay: 0.0,
    ghe: false,
    vat: Vat::Khong,
    zzz: false,
    tim: false,
    mo_hoi: false,
    sau: false,
};
/// Các lựa chọn của nhân vật: mã và tên hiện cho người dùng
pub const TEN_TOC: &[(&str, &str)] = &[
    ("", "Không tóc"),
    ("ngan", "Ngắn"),
    ("dai", "Dài"),
    ("dung", "Dựng"),
    ("xoan", "Xoăn"),
    ("bui", "Búi"),
    ("duoi_ga", "Đuôi gà"),
    ("hoi", "Hói"),
    ("mot_soi", "Một sợi"),
];
pub const TEN_MU: &[(&str, &str)] = &[
    ("", "Không mũ"),
    ("non_la", "Nón lá"),
    ("bao_ho", "Mũ bảo hộ"),
    ("dau_bep", "Mũ đầu bếp"),
    ("vuong_mien", "Vương miện"),
    ("tot_nghiep", "Mũ tốt nghiệp"),
    ("len", "Mũ len"),
    ("luoi_trai", "Mũ lưỡi trai"),
    ("phi_hanh", "Mũ phi hành gia"),
    ("cao_boi", "Mũ cao bồi"),
    ("phu_thuy", "Mũ phù thuỷ"),
    ("tai_meo", "Tai mèo"),
    ("bang_do", "Băng đô"),
];
pub const TEN_AO: &[(&str, &str)] = &[
    ("", "Áo trơn"),
    ("soc", "Áo sọc"),
    ("blouse", "Áo blouse"),
    ("yem", "Áo yếm"),
    ("ao_so", "Áo bóng đá"),
    ("vest", "Áo vest"),
    ("hoodie", "Áo hoodie"),
    ("vay", "Váy"),
];
pub const TEN_KINH: &[(&str, &str)] = &[("", "Không kính"), ("can", "Kính cận"), ("ram", "Kính râm")];
pub const TEN_DANG: &[(&str, &str)] = &[
    ("dung", "Đứng"),
    ("vay", "Vẫy tay"),
    ("chi", "Chỉ sang bên"),
    ("chi_len", "Chỉ lên"),
    ("gio_tay", "Giơ hai tay"),
    ("nhun_vai", "Nhún vai"),
    ("suy_nghi", "Suy nghĩ"),
    ("om_dau", "Ôm đầu"),
    ("chay", "Chạy"),
    ("di", "Đi bộ"),
    ("nhay", "Nhảy lên"),
    ("ngoi", "Ngồi"),
    ("cam", "Ôm đồ vật"),
    ("cam_tay", "Cầm trên tay"),
    ("dien_thoai", "Xem điện thoại"),
    ("an", "Ăn uống"),
    ("ngu", "Ngủ"),
    ("khoc", "Khóc"),
    ("run", "Run rẩy"),
    ("lau_mo_hoi", "Lau mồ hôi"),
    ("khoanh_tay", "Khoanh tay"),
    ("chong_nanh", "Chống nạnh"),
    ("day", "Đẩy"),
    ("nga", "Ngã"),
    ("bay", "Bay"),
    ("tim", "Thả tim"),
    ("mua", "Múa"),
];
pub const TEN_MAT: &[(&str, &str)] = &[
    ("vui", "Vui"),
    ("binh_thuong", "Bình thường"),
    ("cuoi", "Cười lớn"),
    ("buon", "Buồn"),
    ("khoc", "Khóc"),
    ("so", "Sợ"),
    ("soc", "Sốc"),
    ("gian", "Giận"),
    ("met", "Mệt"),
    ("nghi", "Nghĩ ngợi"),
    ("ngau", "Ngầu"),
    ("yeu", "Yêu thích"),
    ("ngu", "Ngủ"),
    ("boi_roi", "Bối rối"),
    ("dau", "Đau"),
    ("choang", "Choáng"),
    ("xiu", "Xỉu"),
    ("phe", "Thư giãn"),
    ("tham", "Thèm"),
];
pub fn dang(m: &str, t: f32) -> Dang {
    use K::*;
    let s = |f: f32| (t * f).sin();
    let sp = |f: f32, p: f32| (t * f + p).sin();
    let chay = |f: f32, b: f32, g: f32| {
        let w = (t * f).sin() * b;
        let k = |v: f32| (-v).max(0.0) * g + 0.12;
        Dang {
            chan: [(w, k(-w)), (w, -k(w))],
            tay: [G(-w * 0.9, -1.1), G(-w * 0.9, 1.1)],
            nhun: -(t * f).cos().abs() * 0.025 * b / 0.7,
            ..D0
        }
    };
    match m {
        "vay" => Dang { tay: [G(0.3, -0.12), G(2.35, 0.3 + 0.42 * s(9.0))], dau: 0.05 * s(3.0), ..D0 },
        "chi" => Dang { tay: [G(0.9, -2.2), G(1.5 + 0.05 * s(5.0), 0.04)], nghieng: 0.03, ..D0 },
        "chi_len" => Dang { tay: [G(0.9, -2.2), G(2.82 + 0.05 * s(5.0), 0.06)], dau: -0.05, ..D0 },
        "gio_tay" => Dang {
            tay: [G(2.45, 0.3 + 0.2 * s(9.0)), G(2.45, 0.3 + 0.2 * sp(9.0, 1.0))],
            nhun: -s(5.2).abs() * 0.05,
            ..D0
        },
        "nhun_vai" => Dang { tay: [G(0.85, 0.95 + 0.08 * s(3.0)); 2], dau: 0.12, vai: -0.012, ..D0 },
        "suy_nghi" => Dang {
            tay: [I(0.1, -0.455), I(0.045, -0.575 + 0.004 * s(4.0))],
            dau: 0.09 + 0.03 * s(1.6),
            sau: true,
            ..D0
        },
        "om_dau" => {
            Dang { tay: [I(-0.185, -0.8), I(0.185, -0.8)], dau: 0.05 * s(11.0), nhun: 0.004 * s(15.0), sau: true, ..D0 }
        }
        "chay" => Dang { nghieng: 0.14, ..chay(13.0, 0.8, 1.5) },
        "di" => Dang { nghieng: 0.03, ..chay(7.5, 0.42, 1.1) },
        "nhay" => {
            let j = s(4.6).abs();
            Dang { tay: [G(2.3, 0.4); 2], chan: [(0.35 * j + 0.1, -0.8 * j); 2], nhun: -j * 0.17, bay: j, ..D0 }
        }
        "ngoi" => Dang {
            tay: [I(-0.13, -0.37), I(0.13, -0.37)],
            chan: [(1.15, -1.05); 2],
            ha: 0.15,
            nhun: 0.004 * s(2.4),
            ghe: true,
            ..D0
        },
        "cam" => Dang { tay: [I(-0.115, -0.43), I(0.115, -0.43)], nhun: 0.005 * s(3.0), vat: Vat::O(0.0, -0.43), ..D0 },
        "cam_tay" => Dang { tay: [G(0.3, -0.12), G(1.35, 0.95 + 0.06 * s(4.0))], vat: Vat::Tay, ..D0 },
        "dien_thoai" => Dang { tay: [G(0.3, -0.12), I(0.1, -0.5)], dau: 0.12, vat: Vat::Tay, ..D0 },
        "an" => Dang {
            tay: [G(0.35, -0.2), I(0.1 - 0.03 * s(7.0), -0.6 - 0.05 * s(7.0))],
            dau: 0.04 * s(7.0),
            vat: Vat::Tay,
            sau: true,
            ..D0
        },
        "ngu" => Dang { tay: [G(0.12, -0.04); 2], dau: 0.3 + 0.03 * s(1.7), nhun: 0.008 * s(1.7), zzz: true, ..D0 },
        "khoc" => {
            Dang { tay: [I(-0.085, -0.7), I(0.085, -0.7)], dau: 0.05 * s(9.0), nhun: 0.006 * s(12.0), sau: true, ..D0 }
        }
        "run" => Dang {
            tay: [I(0.085, -0.46), I(-0.085, -0.48)],
            lac: 0.006 * s(55.0),
            chan: [(0.03, 0.05); 2],
            vai: -0.015,
            ..D0
        },
        "lau_mo_hoi" => {
            Dang { tay: [G(0.3, -0.12), I(0.1 + 0.05 * s(5.0), -0.86)], dau: 0.06, mo_hoi: true, sau: true, ..D0 }
        }
        "khoanh_tay" => Dang { tay: [I(0.085, -0.47), I(-0.085, -0.45)], nhun: 0.004 * s(3.0), ..D0 },
        "chong_nanh" => Dang { tay: [G(0.95, -2.25); 2], nhun: 0.004 * s(3.0), dau: 0.03 * s(2.0), ..D0 },
        "day" => Dang {
            tay: [G(-1.3, -0.1), G(1.45, 0.1)],
            chan: [(0.55, 0.1), (-0.1, -0.35)],
            nghieng: 0.2 + 0.02 * s(6.0),
            ..D0
        },
        "nga" => Dang {
            tay: [G(2.2, 0.5 * s(12.0)), G(2.2, 0.5 * sp(12.0, 2.0))],
            chan: [(0.7 + 0.2 * s(10.0), -0.4), (0.7 - 0.2 * s(10.0), -0.4)],
            xoay: 0.5 + 0.25 * s(3.0),
            bay: 1.0,
            nhun: -0.12,
            ..D0
        },
        "bay" => Dang {
            tay: [G(1.6 + 0.3 * s(5.0), 0.1); 2],
            chan: [(0.25, 0.2); 2],
            nhun: -0.16 + 0.03 * s(2.5),
            bay: 1.0,
            ..D0
        },
        "tim" => Dang { tay: [I(-0.03, -0.42), I(0.03, -0.42)], dau: 0.08 * s(2.5), tim: true, ..D0 },
        "mua" => Dang {
            tay: [G(1.4 + 0.9 * s(7.0), 0.6), G(1.4 - 0.9 * s(7.0), 0.6)],
            chan: [(0.15 + 0.15 * s(7.0), -0.1), (0.15 - 0.15 * s(7.0), -0.1)],
            nghieng: 0.09 * s(7.0),
            nhun: -0.02 * s(7.0).abs(),
            dau: 0.1 * s(7.0),
            ..D0
        },
        _ => Dang {
            tay: [G(0.3 + 0.05 * s(2.1), -0.12), G(0.3 + 0.05 * sp(2.1, 0.8), -0.12)],
            nhun: 0.005 * s(3.0),
            ..D0
        },
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Mt {
    Thuong,
    Tit,
    Nham,
    Tron,
    LoDo,
    Tim,
    Nhan,
    Xoay,
    X,
    Sao,
}
#[derive(Clone, Copy, PartialEq)]
enum Mi {
    Phang,
    Cuoi,
    Toe,
    Meu,
    Rang,
    O,
    ONho,
    Nhech,
    Song,
}
struct Bieu {
    mat: Mt,
    mi: Mi,
    may: f32,
    ba: f32,
    nhin: Option<(f32, f32)>,
    lech: bool,
    le: bool,
}
fn bieu(m: &str) -> Bieu {
    let b = |mat, mi| Bieu { mat, mi, may: 0.0, ba: 0.0, nhin: None, lech: false, le: false };
    match m {
        "binh_thuong" => b(Mt::Thuong, Mi::Phang),
        "cuoi" => Bieu { may: 0.4, ..b(Mt::Tit, Mi::Toe) },
        "buon" => Bieu { may: 0.1, ba: 0.38, nhin: Some((0.0, 0.5)), ..b(Mt::Thuong, Mi::Meu) },
        "khoc" => Bieu { ba: 0.4, le: true, ..b(Mt::Nham, Mi::Meu) },
        "so" => Bieu { ba: 0.36, may: 0.7, nhin: Some((0.0, 0.0)), ..b(Mt::Tron, Mi::Rang) },
        "soc" => Bieu { may: 1.1, nhin: Some((0.0, 0.0)), ..b(Mt::Tron, Mi::O) },
        "gian" => Bieu { ba: -0.5, may: -0.35, nhin: Some((0.0, 0.1)), ..b(Mt::Thuong, Mi::Rang) },
        "met" => Bieu { ba: 0.15, ..b(Mt::LoDo, Mi::Phang) },
        "nghi" => Bieu { nhin: Some((0.7, -0.7)), may: 0.3, lech: true, ..b(Mt::Thuong, Mi::Phang) },
        "ngau" => Bieu { lech: true, ..b(Mt::LoDo, Mi::Nhech) },
        "yeu" => Bieu { may: 0.4, ..b(Mt::Tim, Mi::Cuoi) },
        "ngu" => b(Mt::Nham, Mi::ONho),
        "boi_roi" => Bieu { ba: 0.22, may: 0.3, nhin: Some((-0.5, 0.2)), ..b(Mt::Thuong, Mi::Song) },
        "dau" => Bieu { ba: -0.2, ..b(Mt::Nhan, Mi::Rang) },
        "choang" => b(Mt::Xoay, Mi::O),
        "xiu" => b(Mt::X, Mi::ONho),
        "phe" => b(Mt::Nham, Mi::Cuoi),
        "tham" => Bieu { may: 0.5, ..b(Mt::Sao, Mi::Toe) },
        _ => b(Mt::Thuong, Mi::Cuoi),
    }
}
/// Một lần vẽ nhân vật; (x, y) là chỗ đứng, `s` là cỡ (người cao chừng 0.96 s)
#[derive(Clone, Copy)]
pub struct Nv<'a> {
    pub vai: &'a Vai,
    pub x: f32,
    pub y: f32,
    pub s: f32,
    pub t: f32,
    pub lech: f32,
    pub dang: &'a str,
    pub mat: &'a str,
    pub noi: f32,
    pub lat: bool,
    pub a: f32,
    pub nghieng: f32,
    pub ep: f32,
    pub nhin: Option<(f32, f32)>,
    pub cam: Option<&'a Tam>,
    pub khong_bong: bool,
    pub hat: u32,
}
const HW: f32 = 0.19;
const HY: f32 = -0.765;
const TW: f32 = 0.25;
const DV: f32 = HW / 100.0;
type P2 = (f32, f32);
fn chi(o: P2, d: f32, a1: f32, a2: f32, l1: f32, l2: f32) -> [P2; 3] {
    let e = (o.0 + d * a1.sin() * l1, o.1 + a1.cos() * l1);
    let b = a1 + a2;
    [o, e, (e.0 + d * b.sin() * l2, e.1 + b.cos() * l2)]
}
fn ik(d: f32, s: P2, t: P2, l1: f32, l2: f32) -> (f32, f32) {
    let (vx, vy) = (t.0 - s.0, t.1 - s.1);
    let k = vx.hypot(vy).min((l1 + l2) * 0.999).max((l1 - l2).abs() + 1e-4);
    let at = (d * vx).atan2(vy);
    let al = ((l1 * l1 + k * k - l2 * l2) / (2.0 * l1 * k)).clamp(-1.0, 1.0).acos();
    let be = ((l1 * l1 + l2 * l2 - k * k) / (2.0 * l1 * l2)).clamp(-1.0, 1.0).acos();
    (at + al, -(PI - be))
}
/// Vành khuyết: phần của hình tròn nằm ngoài hình tròn cùng cỡ dời đi (dx, dy)
pub fn khuyet(cx: f32, cy: f32, r: f32, dx: f32, dy: f32) -> D {
    let l = dx.hypot(dy);
    if l < 1e-4 {
        return None;
    }
    let b = dy.atan2(dx);
    let g = (l / (2.0 * r)).clamp(-1.0, 1.0).acos();
    But::moi()
        .cung(cx, cy, r, r, b + g, b + TAU - g, 0.0)
        .cung(cx + dx, cy + dy, r, r, b + PI + g, b + PI - g, 0.0)
        .z()
        .xong()
}
struct N<'a> {
    t: &'a mut Tam,
    k: &'a KN,
    m: Transform,
    sil: Option<(Mau, f32)>,
    bx: u32,
    hat: u32,
}
fn dich(x: f32, y: f32) -> Transform {
    Transform::from_translate(x, y)
}
fn quay(a: f32) -> Transform {
    Transform::from_rotate(a.to_degrees())
}
impl N<'_> {
    fn trong(&mut self, t: Transform, f: impl FnOnce(&mut Self)) {
        let m = self.m;
        self.m = m.pre_concat(t);
        f(self);
        self.m = m;
    }
    fn mk(&mut self, d: &D, w: f32, c: Mau) {
        if self.k.run > 0.0 {
            self.hat += 1;
            let r = d.as_ref().and_then(|p| run(p, self.k.run, 0.05, self.hat));
            self.t.net(&r, self.m, w, c)
        } else {
            self.t.net(d, self.m, w, c)
        }
    }
    fn mau(&mut self, d: &D, c: Mau) {
        let m = self.m;
        let bx = self.bx;
        match self.k.phu {
            Phu::Phang => self.t.to(d, m, c),
            Phu::Gach => {
                let y = c.sang();
                self.t.to(d, m, if y > 0.5 { self.k.trang } else { self.k.trang.tron(c, 0.12) });
                let q = if y > 0.86 {
                    return;
                } else if y > 0.62 {
                    TenVan::Gach1
                } else if y > 0.36 {
                    TenVan::Gach2
                } else {
                    TenVan::Gach3
                };
                let v = van(q);
                let i = self.k.muc;
                let cc: Vec<u32> = (0..256).map(|a| mu(i.mo(a as f32 / 255.0 * 0.92))).collect();
                self.t.phu(d, m, false, |x, y| cc[dv(v, x, y, bx, 0, 0) as usize])
            }
            Phu::Chi => {
                self.t.to(d, m, c.nhat(0.45));
                let v = van(TenVan::Chi);
                let cc: Vec<u32> = (0..256).map(|a| mu(c.toi(0.08).mo(a as f32 / 255.0 * 0.85))).collect();
                self.t.phu(d, m, false, |x, y| cc[dv(v, x, y, bx, 0, 0) as usize])
            }
            Phu::Nuoc => {
                self.t.to(d, m, c.mo(0.88));
                let v = van(TenVan::Loang);
                let (a, b) = (c.toi(0.22), c.nhat(0.35));
                let cc: Vec<u32> = (0..256)
                    .map(|i| {
                        let q = i as f32 / 255.0;
                        mu(if q > 0.5 { b.mo((q - 0.5) * 1.1) } else { a.mo((0.5 - q) * 1.1) })
                    })
                    .collect();
                self.t.phu(d, m, false, |x, y| cc[dv(v, x, y, bx, 90, 30) as usize])
            }
            Phu::Phan => {
                let v = van(TenVan::Phan);
                let cc: Vec<u32> = (0..256).map(|i| mu(c.mo(0.55 + 0.45 * (1.0 - i as f32 / 255.0)))).collect();
                self.t.phu(d, m, false, |x, y| cc[dv(v, x, y, bx, 0, 0) as usize])
            }
            Phu::Cham => self.t.to(d, m, c),
        }
    }
    /// Tô rồi viền mực
    fn to(&mut self, d: &D, f: Option<Mau>, w: f32) {
        if let Some((c, e)) = self.sil {
            self.t.to(d, self.m, c);
            if w + 2.0 * e > 0.0 {
                self.t.net(d, self.m, w + 2.0 * e, c)
            }
            return;
        }
        if let Some(f) = f {
            self.mau(d, f)
        }
        if w > 0.0 {
            self.mk(d, w, self.k.muc)
        }
    }
    fn vien(&mut self, d: &D, w: f32) {
        if let Some((c, e)) = self.sil {
            self.t.net(d, self.m, w + 2.0 * e, c)
        } else {
            self.mk(d, w, self.k.muc)
        }
    }
    fn cay(&mut self, d: &D, w: f32, c: Mau) {
        if let Some((s, e)) = self.sil {
            self.t.net(d, self.m, w + 2.0 * e, s)
        } else {
            self.t.net(d, self.m, w, c)
        }
    }
    fn cham(&mut self, d: &D, c: Mau) {
        if let Some((s, e)) = self.sil {
            self.t.to(d, self.m, s);
            if e > 0.0 {
                self.t.net(d, self.m, 2.0 * e, s)
            }
        } else {
            self.t.to(d, self.m, c)
        }
    }
    fn rieng(&mut self, v: &[Manh]) {
        let k = self.k;
        self.trong(Transform::from_scale(DV, DV), |n| {
            for p in v {
                let d = Some(p.d.clone());
                let c = (k.to)(p.mau);
                if p.net > 0.0 {
                    if n.sil.is_some() {
                        let (s, e) = n.sil.unwrap();
                        n.t.net(&d, n.m, p.net + 2.0 * e / DV, s)
                    } else {
                        n.t.net(&d, n.m, p.net, c)
                    }
                } else if let Some((s, e)) = n.sil {
                    n.t.to_l(&d, n.m, s, p.le);
                    n.t.net(&d, n.m, (k.lw + 2.0 * e) / DV, s)
                } else {
                    n.mau(&d, c);
                    if k.lw > 0.0 {
                        let w = k.lw / DV * 0.8;
                        let m = k.muc;
                        n.t.net(&d, n.m, w, m)
                    }
                }
            }
        })
    }
}
fn thut(y: f32, a0: f32, b0: f32) -> f32 {
    let f = |r: f32, d: f32| if d < r { r - (r * r - (r - d) * (r - d)).max(0.0).sqrt() } else { 0.0 };
    f(0.1, (y - a0).max(0.0)).max(f(0.12, (b0 - y).max(0.0)))
}
/// Dải nằm trong thân áo, tự cắt theo góc bo
fn dai_than(a0: f32, b0: f32, x0: f32, x1: f32, y0: f32, y1: f32) -> D {
    let (y0, y1) = (y0.max(a0), y1.min(b0));
    if y1 <= y0 {
        return None;
    }
    let n = 8;
    let g = |y: f32| TW / 2.0 - thut(y, a0, b0);
    let mut p = vec![];
    for i in 0..=n {
        let y = lerp(y0, y1, i as f32 / n as f32);
        p.push((x1.min(g(y)).max(-g(y)), y));
    }
    for i in (0..=n).rev() {
        let y = lerp(y0, y1, i as f32 / n as f32);
        p.push((x0.max(-g(y)).min(g(y)), y));
    }
    pdg(&p)
}
/// Vẽ nhân vật, tự lo viền giấy, viền sáng và bóng
pub fn ve(t: &mut Tam, k: &KN, o: &Nv) {
    if o.a <= 0.01 || o.s < 4.0 {
        return;
    }
    if let Some((c, no)) = k.vien {
        let s = o.s;
        let (w, h) = ((s * 1.5) as i32, (s * 1.55) as i32);
        let (ox, oy) = ((o.x - w as f32 / 2.0).round(), (o.y - s * 1.36).round());
        let mut l = Tam::moi(w, h);
        let q = Nv { x: o.x - ox, y: o.y - oy, khong_bong: true, ..*o };
        mot(&mut l, k, &q, Some((c, no)));
        if let Some(b) = k.bong {
            t.bong(&l, ox + s * 0.004, oy + s * 0.016, s * 0.022, b.mo(o.a));
        }
        t.dan(&l, ox as i32, oy as i32, o.a);
        mot(t, k, &Nv { khong_bong: true, ..*o }, None);
        return;
    }
    if o.a < 0.99 {
        let s = o.s;
        let (w, h) = ((s * 1.5) as i32, (s * 1.55) as i32);
        let (ox, oy) = ((o.x - w as f32 / 2.0).round(), (o.y - s * 1.36).round());
        let mut l = Tam::moi(w, h);
        l.aa = t.aa;
        ve(&mut l, k, &Nv { x: o.x - ox, y: o.y - oy, a: 1.0, ..*o });
        t.dan(&l, ox as i32, oy as i32, o.a);
        return;
    }
    if let Some(r) = k.ria {
        mot(t, k, o, Some((r, 0.0)));
        let d = if o.lat { 1.0 } else { -1.0 };
        mot(t, k, &Nv { x: o.x + d * o.s * 0.008, y: o.y - o.s * 0.004, khong_bong: true, ..*o }, Some((r, 0.002)));
        mot(t, k, &Nv { khong_bong: true, ..*o }, None);
        return;
    }
    mot(t, k, o, None)
}
fn mot(t: &mut Tam, k: &KN, o: &Nv, sil: Option<(Mau, f32)>) {
    let v = o.vai;
    let s = o.s * v.co;
    let g = dang(o.dang, o.t + o.lech);
    let mt = o.t;
    let lw = k.lw;
    let bx = (65536.0 / (o.s / 620.0).clamp(0.35, 2.5)) as u32;
    let mut n = N { t, k, m: dich(o.x, o.y), sil, bx, hat: o.hat.wrapping_mul(977) };
    let muc = v.chi.map(|c| (k.to)(c)).unwrap_or(k.muc);
    if let (Some(b), false, None) = (k.bong, o.khong_bong, sil) {
        let q = 1.0 - g.bay * 0.45;
        let d = pbau(0.0, 0.0, 0.21 * s * q, 0.036 * s * q);
        let m = n.m;
        n.t.to(&d, m, b);
    }
    let ep = if o.ep > 0.0 { o.ep } else { 1.0 };
    n.m = n.m.pre_scale(s * if o.lat { -1.0 } else { 1.0 } / ep.sqrt(), s * ep).pre_concat(quay(g.nghieng + o.nghieng));
    if g.xoay != 0.0 {
        n.m = n.m.pre_translate(0.0, -0.45).pre_concat(quay(g.xoay)).pre_translate(0.0, 0.45);
    }
    n.m = n.m.pre_translate(g.lac, g.nhun + g.ha);
    let (hip, vai) = (-0.3, -0.535 + g.vai);
    let ao = (k.ao)(v.ao);
    let toc = (k.toc)(v.mau_toc);
    if g.ghe {
        let c = (k.to)(h(0xc98a52));
        n.to(&pcn(-0.2, -0.3, 0.4, 0.06, 0.02), Some(c), lw);
        for d in [-1.0, 1.0] {
            n.to(&pcn(d * 0.15 - 0.02, -0.24, 0.04, 0.24 - g.ha, 0.01), Some(c), lw);
        }
    }
    for p in v.manh.iter().filter(|p| p.gan == G::SauLung) {
        n.trong(dich(0.0, -0.445 + g.vai), |n| n.rieng(&p.manh));
    }
    let qd = dich(0.0, HY + 0.19).pre_concat(quay(g.dau)).pre_scale(k.dau, k.dau).pre_translate(0.0, -HY - 0.19);
    let r = HW;
    n.trong(qd, |n| {
        for p in v.manh.iter().filter(|p| p.gan == G::SauDau) {
            n.trong(dich(0.0, HY), |n| n.rieng(&p.manh));
        }
        if v.toc == "dai" {
            n.to(
                &But::moi()
                    .m(-r * 1.02, HY - 0.02)
                    .c(-r * 1.25, HY + 0.14, -r * 1.2, HY + 0.28, -r * 0.95, HY + 0.33)
                    .l(r * 0.95, HY + 0.33)
                    .c(r * 1.2, HY + 0.28, r * 1.25, HY + 0.14, r * 1.02, HY - 0.02)
                    .z()
                    .xong(),
                Some(toc),
                lw,
            );
        }
        if v.toc == "duoi_ga" {
            n.to(
                &But::moi()
                    .m(r * 0.6, HY - 0.14)
                    .c(r * 1.9, HY - 0.2, r * 1.9, HY + 0.1, r * 1.45, HY + 0.24)
                    .c(r * 1.4, HY + 0.06, r * 1.1, HY - 0.02, r * 0.7, HY - 0.02)
                    .z()
                    .xong(),
                Some(toc),
                lw,
            );
        }
    });
    let cong = |p: &[P2; 3]| {
        if k.cao_su {
            But::moi()
                .m(p[0].0, p[0].1)
                .q(p[1].0 * 1.5 - (p[0].0 + p[2].0) * 0.25, p[1].1 * 1.5 - (p[0].1 + p[2].1) * 0.25, p[2].0, p[2].1)
                .xong()
        } else {
            pgap(p)
        }
    };
    // chân
    for (i, d) in [-1.0f32, 1.0].into_iter().enumerate() {
        let p = chi((d * 0.055, hip), d, g.chan[i].0, g.chan[i].1, 0.155, if g.ghe { 0.135 } else { 0.155 });
        n.cay(&cong(&p), k.chi, muc);
        let q = pbau(
            p[2].0 + d * 0.02,
            p[2].1 + 0.004,
            if k.dep.is_some() { 0.052 } else { 0.042 },
            if k.dep.is_some() { 0.028 } else { 0.022 },
        );
        if let Some(c) = k.dep {
            n.to(&q, Some(c), lw * 0.8)
        } else {
            n.cham(&q, muc)
        }
        for m in v.manh.iter().filter(|m| m.gan == G::Chan) {
            n.trong(dich(p[2].0 + d * 0.01, p[2].1), |n| {
                if d < 0.0 {
                    n.m = n.m.pre_scale(-1.0, 1.0)
                }
                n.rieng(&m.manh)
            });
        }
    }
    // thân
    let (a0, b0) = (-0.62 + g.vai, -0.27);
    if k.than == Than::Que {
        n.cay(&pgap(&[(0.0, a0 + 0.03), (0.0, hip)]), k.chi * 1.05, muc);
        if v.kieu_ao == "vay" {
            n.to(&pdg(&[(0.0, -0.44), (-0.13, -0.2), (0.13, -0.2)]), Some(ao), lw);
        }
    } else {
        if v.kieu_ao == "vay" {
            n.to(
                &But::moi().m(-0.1, -0.4).l(-0.2, -0.18).q(0.0, -0.14, 0.2, -0.18).l(0.1, -0.4).z().xong(),
                Some(ao),
                lw,
            );
        }
        let than = pcn4(-TW / 2.0, a0, TW, b0 - a0, [0.1, 0.1, 0.12, 0.12]);
        let mau_than = if k.than == Than::Mot { muc } else { ao };
        n.to(&than, Some(mau_than), 0.0);
        if sil.is_none() && k.than == Than::Ao {
            let tr = (k.to)(TRANG);
            let mut f = |c: Mau, x: f32, y: f32, w: f32, h: f32| {
                let d = dai_than(a0, b0, x, x + w, y, y + h);
                n.mau(&d, c)
            };
            match v.kieu_ao.as_str() {
                "soc" => {
                    for i in 0..6 {
                        f(tr, -TW, a0 + 0.035 + i as f32 * 0.07, TW * 2.0, 0.035)
                    }
                }
                "blouse" => {
                    f(tr, -TW, a0, TW - 0.03, 1.0);
                    f(tr, 0.03, a0, TW, 1.0);
                    let x = (k.to)(h(0xc9d6e4));
                    f(x, -0.033, a0, 0.008, 1.0);
                    f(x, 0.026, a0, 0.008, 1.0);
                    f(x, 0.05, a0 + 0.17, 0.05, 0.008)
                }
                "yem" => {
                    let c = (k.to)(h(0x3f6fb5));
                    f(c, -0.09, a0 + 0.13, 0.18, 1.0);
                    f(c, -0.09, a0, 0.03, 0.2);
                    f(c, 0.06, a0, 0.03, 0.2)
                }
                "ao_so" => f((k.to)(h(0xffd23a)), -TW, a0 + 0.13, TW * 2.0, 0.05),
                "vest" => {
                    f(tr, -0.045, a0, 0.09, 0.22);
                    let c = (k.to)(h(0xd8312b));
                    n.mau(
                        &pdg(&[
                            (-0.016, a0 + 0.01),
                            (0.016, a0 + 0.01),
                            (0.022, a0 + 0.17),
                            (0.0, a0 + 0.2),
                            (-0.022, a0 + 0.17),
                        ]),
                        c,
                    );
                }
                "hoodie" => {
                    let c = k.muc.mo(0.55);
                    let m = n.m;
                    n.t.net(
                        &gop(&[
                            pgap(&[(-0.025, a0 + 0.04), (-0.03, a0 + 0.14)]),
                            pgap(&[(0.025, a0 + 0.04), (0.03, a0 + 0.13)]),
                            pcn(-0.07, a0 + 0.2, 0.14, 0.09, 0.02),
                        ]),
                        m,
                        0.012,
                        c,
                    );
                }
                _ => {}
            }
            if k.toi > 0.0 {
                let d = dai_than(a0, b0, TW * 0.12, TW, a0, 1.0);
                let m = n.m;
                n.t.to(&d, m, ha(0x1e0a28, k.toi));
            }
        }
        for p in v.manh.iter().filter(|p| p.gan == G::Than) {
            n.trong(dich(0.0, -0.445 + g.vai), |n| n.rieng(&p.manh));
        }
        if lw > 0.0 && sil.is_none() {
            n.vien(&than, lw);
        }
    }
    // tay
    let mut ban = [(0.0, 0.0); 2];
    let mut tay = [[(0.0f32, 0.0f32); 3]; 2];
    for (i, d) in [-1.0f32, 1.0].into_iter().enumerate() {
        let o = (d * if k.than == Than::Que { 0.0 } else { 0.1 }, vai);
        let (a, b) = match g.tay[i] {
            K::G(a, b) => (a, b),
            K::I(x, y) => ik(d, o, (x, y), 0.14, 0.135),
        };
        tay[i] = chi(o, d, a, b, 0.14, 0.135);
        ban[i] = tay[i][2];
    }
    let ve_tay = |n: &mut N, i: usize| {
        n.cay(&cong(&tay[i]), k.chi, muc);
        let (x, y) = ban[i];
        if let Some(c) = k.gang {
            n.to(&pvong(x, y, 0.046), Some(c), lw * 0.85);
            if sil.is_none() && lw > 0.0 {
                let q = (x - tay[i][1].0).atan2(y - tay[i][1].1);
                for j in [-1.0f32, 0.0, 1.0] {
                    let a = q + j * 0.42;
                    let d =
                        pgap(&[(x + a.sin() * 0.012, y + a.cos() * 0.012), (x + a.sin() * 0.034, y + a.cos() * 0.034)]);
                    n.mk(&d, lw * 0.55, k.muc);
                }
            }
        } else {
            n.cham(&pvong(x, y, 0.03), muc)
        }
        let gg = if i == 0 { G::TayTrai } else { G::TayPhai };
        for m in v.manh.iter().filter(|m| m.gan == gg) {
            n.trong(dich(x, y), |n| n.rieng(&m.manh));
        }
    };
    let vat = |n: &mut N| {
        if let (Some(c), None) = (o.cam, sil) {
            let q = match g.vat {
                Vat::O(x, y) => (x, y),
                _ => ban[1],
            };
            let z = 0.21 / c.w as f32;
            let m =
                n.m.pre_translate(q.0, q.1)
                    .pre_scale(if o.lat { -z } else { z }, z)
                    .pre_translate(-c.w as f32 / 2.0, -c.h as f32 * 0.55);
            n.t.dat(c, m, 1.0)
        }
    };
    if !g.sau {
        if matches!(g.vat, Vat::O(..)) {
            vat(&mut n);
            ve_tay(&mut n, 0);
            ve_tay(&mut n, 1);
        } else {
            ve_tay(&mut n, 0);
            if o.dang != "chi" {
                vat(&mut n);
            }
            ve_tay(&mut n, 1);
        }
    } else {
        ve_tay(&mut n, 0)
    }
    // đầu
    n.trong(qd, |n| {
        if v.toc == "bui" {
            n.to(&pvong(0.0, HY - r * 1.12, 0.075), Some(toc), lw);
        }
        let dau = match v.dau.as_str() {
            "vuong" => pcn(-r * 0.92, HY - r * 0.92, r * 1.84, r * 1.84, r * 0.3),
            "oval" => pbau(0.0, HY, r * 0.86, r * 1.06),
            "nhon" => But::moi()
                .m(-r, HY - 0.03)
                .c(-r, HY - r * 1.35, r, HY - r * 1.35, r, HY - 0.03)
                .c(r, HY + r * 0.55, r * 0.3, HY + r * 1.05, 0.0, HY + r * 1.05)
                .c(-r * 0.3, HY + r * 1.05, -r, HY + r * 0.55, -r, HY - 0.03)
                .z()
                .xong(),
            _ => pvong(0.0, HY, r),
        };
        let da = v.da.map(|c| (k.to)(c)).unwrap_or(k.da);
        n.to(&dau, Some(da), 0.0);
        if sil.is_none() {
            if let Some(c) = k.da_toi.filter(|_| v.dau.is_empty()) {
                let c = if v.da.is_some() { da.toi(0.14) } else { c };
                let d = khuyet(0.0, HY, r, -0.045, -0.04);
                let m = n.m;
                n.t.to(&d, m, c);
            }
            if let (Some(c), true) = (k.ma, matches!(o.mat, "vui" | "cuoi" | "yeu" | "phe" | "tham")) {
                let m = n.m;
                n.t.to(&gop(&[pbau(-0.115, HY + 0.06, 0.034, 0.02), pbau(0.115, HY + 0.06, 0.034, 0.02)]), m, c);
            }
        }
        for p in v.manh.iter().filter(|p| p.gan == G::Dau) {
            n.trong(dich(0.0, HY), |n| n.rieng(&p.manh));
        }
        if lw > 0.0 || sil.is_some() {
            n.vien(&dau, lw);
        }
        toc_dau(n, v, toc);
        if !v.an_mat {
            net_mat(n, o, k, sil.is_some(), da);
        }
        if v.rau {
            let c = (k.toc)(v.mau_rau);
            n.to(
                &But::moi()
                    .m(-r * 0.8, HY + 0.07)
                    .q(-r * 0.7, HY + 0.27, 0.0, HY + 0.29)
                    .q(r * 0.7, HY + 0.27, r * 0.8, HY + 0.07)
                    .q(r * 0.4, HY + 0.13, 0.06, HY + 0.05)
                    .q(0.0, HY + 0.035, -0.06, HY + 0.05)
                    .q(-r * 0.4, HY + 0.13, -r * 0.8, HY + 0.07)
                    .z()
                    .xong(),
                Some(c),
                lw,
            );
            if sil.is_none() {
                let d = But::moi().cung(0.0, HY + 0.085, 0.03, 0.03, 0.3, PI - 0.3, 0.0).xong();
                let m = n.m;
                n.t.net(&d, m, 0.013, k.muc);
            }
        }
        if !v.kinh.is_empty() {
            kinh(n, v, k, sil.is_some())
        }
        mu_dau(n, v, k, sil);
        for p in v.manh.iter().filter(|p| p.gan == G::TruocDau) {
            n.trong(dich(0.0, HY), |n| n.rieng(&p.manh));
        }
    });
    if g.sau {
        ve_tay(&mut n, 1);
        vat(&mut n);
        if matches!(o.dang, "khoc" | "om_dau") {
            ve_tay(&mut n, 0)
        }
    }
    if sil.is_none() {
        if g.zzz {
            for i in 0..3 {
                let p = (mt * 0.55 + i as f32 / 3.0).fract();
                let d = crate::chu::net(crate::chu::P::Baloo, 0.09 + p * 0.07, "z", 0.0, 0.0);
                let x = if o.lat { -1.0 } else { 1.0 };
                let m = n.m.pre_translate(0.2 + p * 0.2, -0.95 - p * 0.28).pre_scale(x, 1.0);
                n.t.to(&d, m, k.muc.mo((p * PI).sin()));
            }
        }
        if g.tim || o.mat == "yeu" {
            for i in 0..3 {
                let p = (mt * 0.6 + i as f32 / 3.0).fract();
                let d = ptim(
                    0.23 * (i as f32 * 2.4 + 1.0).sin() + 0.03 * (mt * 3.0 + i as f32).sin(),
                    -0.8 - p * 0.4,
                    0.045,
                );
                let m = n.m;
                let c = (k.to)(h(0xff4d6d));
                n.t.to(&d, m, c.mo((p * PI).sin()));
            }
        }
        if (g.mo_hoi || matches!(o.mat, "so" | "met" | "boi_roi")) && k.mat != MatK::Khong {
            for i in 0..2 {
                let p = (mt * 0.9 + i as f32 / 2.0).fract();
                let (x, y) = (-0.16 + i as f32 * 0.035, -0.9 + p * 0.16);
                let d = But::moi()
                    .m(x, y - 0.03)
                    .q(x + 0.022, y + 0.004, x, y + 0.017)
                    .q(x - 0.022, y + 0.004, x, y - 0.03)
                    .z()
                    .xong();
                let m = n.m;
                let c = (k.to)(h(0x8fd8ff));
                n.t.to(&d, m, c.mo(1.0 - p));
                if lw > 0.0 {
                    n.t.net(&d, m, lw * 0.5, k.muc.mo(1.0 - p));
                }
            }
        }
    }
}
fn toc_dau(n: &mut N, v: &Vai, c: Mau) {
    let (y, r, lw) = (HY, HW, n.k.lw);
    match v.toc.as_str() {
        "ngan" | "dai" | "bui" | "duoi_ga" => n.to(
            &But::moi()
                .cung(0.0, y, r + 0.008, r + 0.008, PI + 0.12, TAU - 0.12, 0.0)
                .q(r * 0.75, y - r * 0.42, r * 0.3, y - r * 0.5)
                .q(-r * 0.25, y - r * 0.3, -r * 0.55, y - r * 0.28)
                .q(-r * 0.9, y - r * 0.2, -r, y - 0.02)
                .z()
                .xong(),
            Some(c),
            lw,
        ),
        "dung" => {
            let mut b = But::moi().m(-r * 0.98, y - 0.02);
            let k = 7;
            let q = (PI - 0.2) / k as f32;
            for i in 0..k {
                let a = PI + 0.1 + i as f32 * q;
                let (s, e) = ((a + q / 2.0).sin_cos(), (a + q).sin_cos());
                b = b.l(s.1 * r * 1.42, y + s.0 * r * 1.42).l(e.1 * r * 1.02, y + e.0 * r * 1.02);
            }
            n.to(
                &b.q(r * 0.5, y - r * 0.5, 0.0, y - r * 0.42).q(-r * 0.6, y - r * 0.4, -r * 0.98, y - 0.02).z().xong(),
                Some(c),
                lw,
            )
        }
        "xoan" => {
            let p: Vec<D> = (0..9)
                .map(|i| {
                    let a = PI * 1.02 + i as f32 * PI * 0.96 / 8.0;
                    pvong(a.cos() * r * 0.98, y + a.sin() * r * 0.98, 0.062)
                })
                .collect();
            let g = gop(&p);
            if n.sil.is_none() && lw > 0.0 {
                n.vien(&g, lw * 2.0);
            }
            n.to(&g, Some(c), 0.0)
        }
        "hoi" => {
            for d in [-1.0, 1.0] {
                n.to(&pbau(d * r * 0.98, y, 0.035, 0.07), Some(c), lw)
            }
        }
        "mot_soi" => {
            let d = But::moi()
                .m(-0.01, y - r)
                .q(-0.05, y - r * 1.5, 0.03, y - r * 1.55)
                .m(0.012, y - r)
                .q(0.03, y - r * 1.35, 0.09, y - r * 1.3)
                .xong();
            n.cay(&d, 0.013, n.k.muc)
        }
        _ => {}
    }
}
fn kinh(n: &mut N, v: &Vai, k: &KN, sil: bool) {
    if sil {
        return;
    }
    let y = HY - 0.005;
    let ram = v.kinh == "ram";
    for d in [-1.0, 1.0] {
        if ram {
            n.to(
                &pcn4(d * 0.075 - 0.06, y - 0.04, 0.12, 0.08, [0.015, 0.015, 0.04, 0.04]),
                Some((k.to)(h(0x1b1a22))),
                k.lw,
            );
        } else {
            n.vien(&pvong(d * 0.075, y, 0.06), 0.014);
        }
    }
    let m = n.m;
    n.t.net(&But::moi().m(-0.017, y - 0.008).q(0.0, y - 0.022, 0.017, y - 0.008).xong(), m, 0.014, k.muc);
    if ram {
        n.t.net(
            &gop(&[pgap(&[(-0.11, y - 0.02), (-0.085, y - 0.02)]), pgap(&[(0.04, y - 0.02), (0.065, y - 0.02)])]),
            m,
            0.01,
            TRANG.mo(0.5),
        );
    }
}
fn net_mat(n: &mut N, o: &Nv, k: &KN, sil: bool, da: Mau) {
    if k.mat == MatK::Khong || (sil && k.mat != MatK::Sang) || sil {
        return;
    }
    let t = o.t;
    let f = bieu(o.mat);
    let kin = k.muc_mat;
    let nh = o.nhin.or(f.nhin).unwrap_or((0.12 * (t * 0.7).sin(), 0.05 * (t * 0.9).sin()));
    let chop = f.mat != Mt::Nham && (t + o.lech).rem_euclid(3.3) < 0.12;
    let ey = HY - 0.005;
    let ex = if k.mat == MatK::Banh { 0.062 } else { 0.072 };
    let m = n.m;
    let nn = |n: &mut N, d: &D, w: f32| n.t.net(d, m, w, kin);
    let to = k.to;
    for d in [-1.0f32, 1.0] {
        let (x, y) = (d * ex, ey);
        if f.mat == Mt::Tit {
            nn(n, &But::moi().cung(x, y + 0.015, 0.032, 0.032, PI * 1.1, PI * 1.9, 0.0).xong(), 0.015);
            continue;
        }
        if f.mat == Mt::Nham || chop {
            nn(n, &But::moi().cung(x, y - 0.012, 0.032, 0.032, PI * 0.1, PI * 0.9, 0.0).xong(), 0.015);
            if f.le {
                let p = (t * 1.3 + if d > 0.0 { 0.5 } else { 0.0 }).fract();
                n.t.to(&pbau(x + d * 0.012, y + 0.03 + p * 0.11, 0.013, 0.02), m, to(h(0x6cc8ff)).mo(0.9));
            }
            continue;
        }
        match f.mat {
            Mt::Nhan => {
                nn(n, &pgap(&[(x - d * 0.035, y - 0.03), (x + d * 0.03, y), (x - d * 0.035, y + 0.03)]), 0.015);
                continue;
            }
            Mt::X => {
                nn(
                    n,
                    &gop(&[
                        pgap(&[(x - 0.03, y - 0.03), (x + 0.03, y + 0.03)]),
                        pgap(&[(x + 0.03, y - 0.03), (x - 0.03, y + 0.03)]),
                    ]),
                    0.015,
                );
                continue;
            }
            Mt::Xoay => {
                let p: Vec<P2> = (0..46)
                    .map(|i| {
                        let a = i as f32 * 0.3;
                        let r = 0.004 + a * 0.0032;
                        let q = a + t * 9.0 * d;
                        (x + q.cos() * r, y + q.sin() * r)
                    })
                    .collect();
                nn(n, &pgap(&p), 0.011);
                continue;
            }
            Mt::Tim => {
                n.t.to(&ptim(x, y, 0.04 * (1.0 + 0.1 * (t * 8.0).sin())), m, to(h(0xff3b5c)));
                continue;
            }
            Mt::Sao => {
                let p = psao(x, y, 0.045, 0.02, 5, 0.15 * (t * 5.0).sin());
                n.t.to(&p, m, to(h(0xffcf33)));
                nn(n, &p, 0.008);
                continue;
            }
            _ => {}
        }
        let tron = f.mat == Mt::Tron;
        let lo = f.mat == Mt::LoDo;
        if k.mat == MatK::Cham {
            let (a, b) = if tron { (0.022, 0.034) } else { (0.017, 0.027) };
            let (cx, cy) = (x + nh.0 * 0.016, y + nh.1 * 0.014);
            if lo {
                n.t.to(&But::moi().cung(cx, cy, a * 1.15, b * 0.9, 0.0, PI, 0.0).z().xong(), m, kin);
                nn(n, &pgap(&[(cx - 0.03, cy), (cx + 0.03, cy)]), 0.012);
            } else {
                n.t.to(&pbau(cx, cy, a, b), m, kin);
                if b * o.s > 9.0 {
                    n.t.to(&pvong(cx - a * 0.3, cy - b * 0.4, a * 0.34), m, k.trang.mo(0.9));
                }
            }
            continue;
        }
        if k.mat == MatK::Banh {
            let (a, b) = if tron { (0.056, 0.076) } else { (0.046, 0.064) };
            let e = pbau(x, y - 0.01, a, b);
            n.t.to(&e, m, k.trang);
            nn(n, &e, 0.012);
            let (px, py) = (x + nh.0 * a * 0.4, y - 0.01 + nh.1 * b * 0.3 + b * 0.12);
            let r = a * if tron { 0.42 } else { 0.6 };
            n.t.to(&But::moi().m(px, py).cung(px, py, r, r * 1.25, -0.35, TAU - 0.95, 0.0).z().xong(), m, kin);
            if lo {
                n.t.to(&But::moi().cung(x, y - 0.01, a, b, PI, TAU, 0.0).z().xong(), m, da);
                nn(n, &But::moi().cung(x, y - 0.01, a, b, PI, TAU, 0.0).z().xong(), 0.012);
            }
            continue;
        }
        let r = if tron { 0.055 } else { 0.042 };
        let pr = if tron { r * 0.3 } else { r * 0.46 };
        let e = pvong(x, y, r);
        n.t.to(&e, m, k.trang);
        if k.mat != MatK::Sang {
            nn(n, &e, 0.013);
        }
        let (px, py) = (x + nh.0 * r * 0.45, y + nh.1 * r * 0.45);
        n.t.to(&pvong(px, py, pr), m, if k.mat == MatK::Sang { da } else { kin });
        if pr > 0.012 && k.mat != MatK::Sang {
            n.t.to(&pvong(px - pr * 0.35, py - pr * 0.35, pr * 0.3), m, k.trang);
        }
        if lo {
            n.t.to(&But::moi().cung(x, y - 0.001, r + 0.006, r + 0.006, PI, TAU, 0.0).z().xong(), m, da);
            nn(n, &pgap(&[(x - r, y - 0.003), (x + r, y - 0.003)]), 0.014);
        }
    }
    if o.vai.kinh != "ram" {
        let by = ey - 0.07 - f.may * 0.03 - if k.mat == MatK::Banh { 0.03 } else { 0.0 };
        for d in [-1.0f32, 1.0] {
            let q = m.pre_translate(d * ex, by - if f.lech && d > 0.0 { 0.03 } else { 0.0 }).pre_concat(quay(d * f.ba));
            n.t.net(&But::moi().m(-0.03, 0.006).q(0.0, -0.01, 0.03, 0.006).xong(), q, 0.014, kin);
        }
    }
    if k.mat == MatK::Banh {
        nn(n, &But::moi().m(-0.014, HY + 0.045).q(0.002, HY + 0.066, 0.018, HY + 0.042).xong(), 0.011);
    }
    if o.vai.rau {
        return;
    }
    let my = HY + 0.085 + if k.mat == MatK::Banh { 0.012 } else { 0.0 };
    let nn2 = |n: &mut N, d: &D, w: f32| n.t.net(d, m, w, kin);
    if o.noi > 0.06 {
        let q = o.noi.min(1.0);
        let (w, hh) = (0.034 + 0.012 * (1.0 - q), 0.01 + 0.042 * q);
        let e = pbau(0.0, my + 0.004, w, hh);
        n.t.to(&e, m, to(k.mieng));
        if hh > 0.022 {
            n.t.to(&pbau(0.0, my + 0.004 + hh * 0.52, w * 0.6, hh * 0.4), m, to(k.luoi));
        }
        nn2(n, &e, 0.012);
        return;
    }
    match f.mi {
        Mi::Cuoi => nn2(n, &But::moi().cung(0.0, my - 0.04, 0.045, 0.045, 0.5, PI - 0.5, 0.0).xong(), 0.014),
        Mi::Phang => nn2(n, &pgap(&[(-0.03, my), (0.03, my)]), 0.014),
        Mi::Meu => nn2(n, &But::moi().cung(0.0, my + 0.04, 0.04, 0.04, PI + 0.6, TAU - 0.6, 0.0).xong(), 0.014),
        Mi::Nhech => nn2(n, &But::moi().m(-0.035, my + 0.005).q(0.01, my + 0.02, 0.045, my - 0.02).xong(), 0.014),
        Mi::Song => nn2(
            n,
            &But::moi()
                .m(-0.045, my)
                .c(-0.025, my - 0.025, -0.01, my + 0.02, 0.005, my)
                .c(0.02, my - 0.02, 0.03, my + 0.012, 0.045, my - 0.004)
                .xong(),
            0.014,
        ),
        Mi::O | Mi::ONho => {
            let q = if f.mi == Mi::O { 1.35 } else { 0.7 };
            let e = pbau(0.0, my + 0.008, 0.02 * q, 0.027 * q);
            n.t.to(&e, m, to(k.mieng));
            nn2(n, &e, 0.012)
        }
        Mi::Toe => {
            let (w, hh) = (0.058, 0.044);
            let d = But::moi()
                .m(-w, my - 0.015)
                .q(0.0, my - 0.005, w, my - 0.015)
                .q(w * 0.8, my + hh * 1.5, 0.0, my + hh * 1.3)
                .q(-w * 0.8, my + hh * 1.5, -w, my - 0.015)
                .z()
                .xong();
            n.t.to(&d, m, to(k.mieng));
            n.t.to(
                &But::moi()
                    .m(-w, my - 0.015)
                    .q(0.0, my - 0.005, w, my - 0.015)
                    .l(w * 0.92, my + 0.006)
                    .q(0.0, my + 0.016, -w * 0.92, my + 0.006)
                    .z()
                    .xong(),
                m,
                k.trang,
            );
            nn2(n, &d, 0.013)
        }
        Mi::Rang => {
            let (w, hh) = (0.042, 0.044);
            let d = pcn(-w, my - hh / 2.0, w * 2.0, hh, 0.012);
            n.t.to(&d, m, k.trang);
            let mut p = vec![pgap(&[(-w, my), (w, my)])];
            for i in -2..=2 {
                let x = i as f32 * 0.017;
                p.push(pgap(&[(x, my - hh / 2.0), (x, my + hh / 2.0)]));
            }
            nn2(n, &gop(&p), 0.007);
            nn2(n, &d, 0.013)
        }
    }
}
fn mu_dau(n: &mut N, v: &Vai, k: &KN, sil: Option<(Mau, f32)>) {
    let r = HW;
    let d = HY - r * 0.72;
    let lw = k.lw;
    let c = |x: u32| Some((k.to)(h(x)));
    let mm = |x: u32| Some((k.to)(v.mau_mu.unwrap_or(h(x))));
    let nhat = |x: u32, t: f32| Some((k.to)(v.mau_mu.unwrap_or(h(x)).nhat(t)));
    match v.mu.as_str() {
        "non_la" => {
            n.to(
                &But::moi()
                    .m(-r * 1.75, d + 0.09)
                    .q(-r * 0.6, d - 0.02, 0.0, d - 0.19)
                    .q(r * 0.6, d - 0.02, r * 1.75, d + 0.09)
                    .q(0.0, d + 0.15, -r * 1.75, d + 0.09)
                    .z()
                    .xong(),
                c(0xeed9a0),
                lw,
            );
            if sil.is_none() {
                let m = n.m;
                for i in 1..4 {
                    let q = i as f32 / 4.0;
                    n.t.net(
                        &But::moi()
                            .m(-r * 1.6 * q, d - 0.19 + 0.27 * q)
                            .q(0.0, d - 0.15 + 0.31 * q, r * 1.6 * q, d - 0.19 + 0.27 * q)
                            .xong(),
                        m,
                        0.008,
                        k.muc.mo(0.4),
                    );
                }
            }
        }
        "bao_ho" => {
            n.to(&But::moi().cung(0.0, d + 0.05, r * 0.92, r * 0.92, PI, TAU, 0.0).z().xong(), mm(0xf6b52a), lw);
            n.to(&pcn(-r * 1.12, d + 0.035, r * 2.24, 0.035, 0.017), mm(0xf6b52a), lw);
            n.to(&pcn(-0.03, d - 0.135, 0.06, 0.15, 0.02), nhat(0xf6b52a, 0.25), lw)
        }
        "dau_bep" => {
            for (a, b, q) in [(-0.1, -0.11, 0.085), (0.1, -0.11, 0.085), (0.0, -0.15, 0.1)] {
                n.to(&pvong(a, d + b, q), c(0xfbfaf6), lw);
            }
            n.to(&pcn(-r * 0.78, d - 0.1, r * 1.56, 0.13, 0.02), c(0xfbfaf6), lw)
        }
        "vuong_mien" => {
            n.to(
                &pdg(&[
                    (-r * 0.8, d + 0.03),
                    (-r * 0.92, d - 0.13),
                    (-r * 0.42, d - 0.05),
                    (0.0, d - 0.17),
                    (r * 0.42, d - 0.05),
                    (r * 0.92, d - 0.13),
                    (r * 0.8, d + 0.03),
                ]),
                c(0xffcc33),
                lw,
            );
            for a in [-0.5, 0.0, 0.5] {
                n.to(&pvong(a * r, d - 0.012, 0.016), c(0xe5374c), lw * 0.6);
            }
        }
        "tot_nghiep" => {
            n.to(&pcn(-r * 0.72, d - 0.03, r * 1.44, 0.08, 0.02), c(0x2b2b3a), lw);
            n.to(
                &pdg(&[(-r * 1.35, d - 0.05), (0.0, d - 0.12), (r * 1.35, d - 0.05), (0.0, d + 0.02)]),
                c(0x34344a),
                lw,
            );
            if sil.is_none() {
                let m = n.m;
                n.t.net(&pgap(&[(0.0, d - 0.05), (r, d - 0.03), (r * 1.02, d + 0.09)]), m, 0.014, (k.to)(h(0xffcc33)));
            }
        }
        "len" => {
            n.to(&But::moi().cung(0.0, d + 0.05, r * 0.96, r * 0.96, PI, TAU, 0.0).z().xong(), mm(0xd8483b), lw);
            n.to(
                &pcn(-r * 1.02, d + 0.025, r * 2.04, 0.06, 0.03),
                if v.mau_mu.is_some() { nhat(0xd8483b, 0.2) } else { c(0xe4685a) },
                lw,
            );
            if sil.is_none() && lw > 0.0 {
                let m = n.m;
                for i in -3..=3 {
                    let x = i as f32 * r * 0.27;
                    n.t.net(&pgap(&[(x, d + 0.032), (x, d + 0.078)]), m, lw * 0.45, k.muc);
                }
            }
        }
        "luoi_trai" => {
            n.to(&But::moi().cung(0.0, d + 0.05, r * 0.94, r * 0.94, PI, TAU, 0.0).z().xong(), mm(0x2f63c9), lw);
            n.to(
                &But::moi()
                    .m(r * 0.1, d + 0.035)
                    .q(r * 1.5, d - 0.01, r * 1.7, d + 0.075)
                    .q(r * 0.9, d + 0.055, r * 0.1, d + 0.07)
                    .z()
                    .xong(),
                Some((k.to)(v.mau_mu.unwrap_or(h(0x2f63c9)).toi(0.2))),
                lw,
            )
        }
        "phi_hanh" => {
            let m = n.m;
            if let Some((s, e)) = sil {
                n.t.net(&pvong(0.0, HY, r * 1.3), m, 0.035 + 2.0 * e, s);
                return;
            }
            n.t.to(&pvong(0.0, HY, r * 1.3), m, ha(0xbee1ff, 0.22));
            n.t.net(&pvong(0.0, HY, r * 1.3), m, 0.035, (k.to)(h(0xeef2f7)));
            if lw > 0.0 {
                n.t.net(&gop(&[pvong(0.0, HY, r * 1.4), pvong(0.0, HY, r * 1.2)]), m, lw * 0.8, k.muc);
            }
            n.t.net(&But::moi().cung(0.0, HY, r * 1.08, r * 1.08, -1.2, -0.5, 0.0).xong(), m, 0.022, TRANG.mo(0.75))
        }
        "cao_boi" => n.to(
            &But::moi()
                .m(-r * 1.6, d + 0.03)
                .q(-r * 0.9, d + 0.09, 0.0, d + 0.07)
                .q(r * 0.9, d + 0.09, r * 1.6, d + 0.03)
                .q(r * 0.9, d, r * 0.72, d)
                .l(r * 0.6, d - 0.15)
                .q(0.0, d - 0.1, -r * 0.6, d - 0.15)
                .l(-r * 0.72, d)
                .q(-r * 0.9, d, -r * 1.6, d + 0.03)
                .z()
                .xong(),
            c(0xa8683a),
            lw,
        ),
        "phu_thuy" => n.to(
            &But::moi()
                .m(-r * 1.5, d + 0.06)
                .q(0.0, d + 0.12, r * 1.5, d + 0.06)
                .l(r * 0.75, d + 0.02)
                .q(r * 0.35, d - 0.16, r * 0.55, d - 0.3)
                .q(-r * 0.25, d - 0.22, -r * 0.75, d + 0.02)
                .z()
                .xong(),
            mm(0x5b3a9e),
            lw,
        ),
        "tai_meo" => {
            for x in [-1.0, 1.0] {
                n.to(
                    &pdg(&[
                        (x * r * 0.92, HY - r * 0.38),
                        (x * r * 0.98, HY - r * 1.35),
                        (x * r * 0.28, HY - r * 0.94),
                    ]),
                    mm(0xf0a45a),
                    lw,
                )
            }
        }
        "bang_do" => {
            n.to(&dai_dau(HY - r * 0.62, HY - r * 0.36), mm(0xe23b2e), lw);
            n.to(
                &pdg(&[
                    (r * 0.9, HY - r * 0.5),
                    (r * 1.5, HY - r * 0.72),
                    (r * 1.36, HY - r * 0.42),
                    (r * 1.56, HY - r * 0.16),
                ]),
                mm(0xe23b2e),
                lw,
            )
        }
        _ => {}
    }
}
fn dai_dau(y0: f32, y1: f32) -> D {
    let g = |y: f32| (HW * HW - (y - HY) * (y - HY)).max(0.0).sqrt();
    pdg(&[(-g(y0), y0), (g(y0), y0), (g(y1), y1), (-g(y1), y1)])
}

/// Góc các khớp của một tư thế, dùng để ráp người 3D: tay = (vai, khuỷu, có đưa ra trước không)
pub struct Khop {
    pub tay: [(f32, f32, bool); 2],
    pub chan: [(f32, f32); 2],
    pub dau: f32,
    pub nhun: f32,
    pub nghieng: f32,
    pub lac: f32,
}
pub fn khop(m: &str, t: f32) -> Khop {
    let g = dang(m, t);
    let vai = -0.535 + g.vai;
    let tay = |i: usize, d: f32| match g.tay[i] {
        K::G(a, b) => (a, b, false),
        K::I(x, y) => {
            let (a, b) = ik(d, (d * 0.1, vai), (x, y), 0.14, 0.135);
            (a, b, true)
        }
    };
    Khop { tay: [tay(0, -1.0), tay(1, 1.0)], chan: g.chan, dau: g.dau, nhun: g.nhun, nghieng: g.nghieng, lac: g.lac }
}
/// Nét mặt vẽ riêng ra một tấm nền trong để dán lên đầu 3D
#[allow(clippy::too_many_arguments)]
pub fn anh_mat(k: &KN, v: &Vai, mat: &str, noi: f32, t: f32, lech: f32, co: i32) -> Tam {
    let mut a = Tam::moi(co, co);
    let s = co as f32 / (2.0 * HW);
    let o = Nv {
        vai: v,
        x: 0.0,
        y: 0.0,
        s,
        t,
        lech,
        dang: "dung",
        mat,
        noi,
        lat: false,
        a: 1.0,
        nghieng: 0.0,
        ep: 1.0,
        nhin: None,
        cam: None,
        khong_bong: true,
        hat: 1,
    };
    let m = Transform::from_translate(co as f32 / 2.0, co as f32 / 2.0).pre_scale(s, s).pre_translate(0.0, -HY);
    let mut n = N { t: &mut a, k, m, sil: None, bx: 65536, hat: 1 };
    if let Some(c) = k.ma {
        for d in [-1.0, 1.0] {
            let q = n.m;
            n.t.to(&pbau(d * 0.115, HY + 0.05, 0.03, 0.02), q, c);
        }
    }
    net_mat(&mut n, &o, k, false, v.da.unwrap_or(k.da));
    a
}
