//! Công cụ của Xưởng video. Chạy ở thư mục gốc của repo:
//!
//!   cargo giong [viet|trung]     tải bộ giọng đọc về máy (chỉ cần một lần)
//!   cargo mo                     mở app ngay từ mã nguồn
//!   cargo dong_goi <exe> <thư mục>   làm bộ cài cho Windows và các gói để app tự cập nhật
//!   cargo xay [nhanh]            dựng bản xem thử trên trang claude.ai ra thư mục trang/
//!
//! Phần làm lại video mẫu (cần thêm ffmpeg): `cargo run --release -p cong_cu -- mau`
//! Vẽ lại biểu tượng app: `cargo run --release -p cong_cu -- bieu_tuong`
mod bieu_tuong;
mod dong_goi;
#[path = "../../chung/du_lieu.rs"]
#[allow(dead_code)]
mod du_lieu;
mod goi;
mod mau;
mod noi;
mod tai;
#[cfg(feature = "trang")]
mod xay;

use loi::{canh::*, hinh, loi_van, tam::Tam};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Thư mục gốc của repo
pub fn goc() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("thư mục gốc").to_path_buf()
}
/// Dừng lại với một câu báo dễ hiểu
pub fn dung(s: impl std::fmt::Display) -> ! {
    eprintln!("{s}");
    std::process::exit(1)
}

fn nap_hinh() {
    let g = goc().join("app/hinh");
    hinh::nap_muc(&fs::read_to_string(g.join("muc_luc.json")).expect("app/hinh/muc_luc.json"));
    for t in fs::read_dir(g).expect("app/hinh").flatten().map(|t| t.path()) {
        let ten = t.file_stem().unwrap_or_default().to_string_lossy().to_string();
        if ten != "muc_luc" {
            hinh::nap_goi(&ten, &fs::read_to_string(&t).expect("gói hình"));
        }
    }
}
/// Phông chữ Hán nằm riêng, chỉ nạp khi cần
pub fn nap_phong_trung() {
    let b = fs::read(goc().join("app/chu_ve/noto_sc.ttf")).expect("app/chu_ve/noto_sc.ttf");
    assert!(loi::chu::them_phong(b));
}
pub fn ghi_png(f: &Path, t: &Tam) {
    let tep = std::io::BufWriter::new(fs::File::create(f).expect("ghi ảnh"));
    let mut e = png::Encoder::new(tep, t.w as u32, t.h as u32);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(t.pm.data()).unwrap();
}
/// Mốc thời gian đoán theo số âm tiết, dùng khi chưa có giọng
pub fn moc(d: &DuAn) -> Vec<Moc> {
    let v: Vec<_> = d
        .canh
        .iter()
        .map(|c| {
            let dai = loi_van::doan_dai(&c.loi, &d.ngu, 1.2);
            (dai, loi_van::moc_tu(&c.loi, &d.ngu, None, dai), vec![])
        })
        .collect();
    dong(d, &v)
}

/// Thử phần tự khớp hình: mỗi dòng trong tệp là một câu
fn khop(tep: &str) {
    let t = loi_van::Tra::moi();
    for l in fs::read_to_string(tep).unwrap_or_else(|e| dung(e)).lines().filter(|l| !l.trim().is_empty()) {
        let hinh: Vec<String> = t.hop(l, 6).iter().map(|(e, _)| e.to_string()).collect();
        println!("{l} => {}", hinh.join(" "));
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let l = |i: usize| a.get(i).map(|s| s.as_str());
    match l(0).unwrap_or("") {
        #[cfg(feature = "trang")]
        "xay" => xay::xay(l(1) == Some("nhanh")),
        "giong" => tai::giong(l(1)),
        "dong_goi" => match (l(1), l(2)) {
            // số bản chỉ đổi khi thử phần tự cập nhật, bình thường lấy theo ung_dung/Cargo.toml
            (Some(exe), Some(ra)) => dong_goi::goi(Path::new(exe), Path::new(ra), l(3).unwrap_or(ung_dung::BAN)),
            _ => dung("Dùng: cargo dong_goi <tệp exe> <thư mục ra> [số bản]"),
        },
        "bieu_tuong" => bieu_tuong::ve(),
        "mau" => {
            nap_hinh();
            mau::chay(&a[1..]);
        }
        "khop" => {
            nap_hinh();
            khop(l(1).unwrap_or_else(|| dung("Dùng: khop <tệp chữ>")));
        }
        _ => dung(
            "Các việc làm được:\n  cargo giong [viet|trung]          tải bộ giọng đọc (một lần)\n  cargo mo                          mở app từ mã nguồn\n  cargo dong_goi <exe> <thư mục>    làm bộ cài cho Windows\n  cargo xay [nhanh]                 dựng bản trên trang claude.ai\nLàm lại video mẫu: cargo run --release -p cong_cu -- mau",
        ),
    }
}
