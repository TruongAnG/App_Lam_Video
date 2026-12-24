//! Công cụ của Xưởng video. Chạy ở thư mục gốc của repo:
//!
//!   cargo giong [viet|trung]   tải bộ giọng đọc về máy (chỉ cần một lần)
//!   cargo xay [nhanh]          dựng app ra thư mục trang/
//!   cargo mo [cổng]            mở app ngay trên máy
//!   cargo dong_goi <tệp exe>   gói bản tải về cho Windows
//!
//! Phần làm lại video mẫu (cần thêm ffmpeg): `cargo run --release -p cong_cu -- mau`
//! Vẽ lại biểu tượng app: `cargo run --release -p cong_cu -- bieu_tuong`
//! Thử bản tải về từ đầu tới cuối: `cargo run --release -p cong_cu -- thu <tệp chạy>`
mod bieu_tuong;
mod dong_goi;
#[path = "../../web/src/du_lieu.rs"]
#[allow(dead_code)]
mod du_lieu;
mod goi;
mod mau;
mod noi;
mod tai;
mod thu;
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

/// Mở app ngay từ thư mục `trang/` vừa dựng, dùng chung máy chủ với bản tải về
fn mo(cong: u16) {
    use ung_dung::{ai, khoa, may_chu::MayChu};
    let trang = goc().join("trang");
    if !trang.join("index.html").exists() {
        dung("Chưa có thư mục trang/. Chạy `cargo xay` trước.");
    }
    let nghe = std::net::TcpListener::bind(("127.0.0.1", cong))
        .unwrap_or_else(|e| dung(format!("Cổng {cong} đang bận ({e}). Thử: cargo mo {}", cong + 1)));
    println!("Xưởng video: mở http://127.0.0.1:{cong} bằng Chrome hoặc Edge. Bấm Ctrl+C để dừng.");
    MayChu::moi(trang, cong, ai::Ai::moi(khoa::thu_muc(), ai::Noi::default())).chay(nghe);
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let l = |i: usize| a.get(i).map(|s| s.as_str());
    if l(0).is_some_and(|x| x.starts_with("--app=")) {
        thu::thay_trinh_duyet(&a);
    }
    match l(0).unwrap_or("") {
        "xay" => xay::xay(l(1) == Some("nhanh")),
        "giong" => tai::giong(l(1)),
        "mo" => mo(l(1).and_then(|s| s.parse().ok()).unwrap_or(8123)),
        "dong_goi" => dong_goi::goi(Path::new(l(1).unwrap_or_else(|| dung("Dùng: cargo dong_goi <tệp exe> [tệp zip]"))), l(2)),
        "bieu_tuong" => bieu_tuong::ve(),
        "thu" => thu::thu(l(1).unwrap_or_else(|| dung("Dùng: thu <tệp chạy của app>"))),
        "mau" => {
            nap_hinh();
            mau::chay(&a[1..]);
        }
        "khop" => {
            nap_hinh();
            khop(l(1).unwrap_or_else(|| dung("Dùng: khop <tệp chữ>")));
        }
        _ => dung(
            "Các việc làm được:\n  cargo giong [viet|trung]   tải bộ giọng đọc (một lần)\n  cargo xay [nhanh]          dựng app ra thư mục trang/\n  cargo mo [cổng]            mở app trên máy này\n  cargo dong_goi <tệp exe>   gói bản tải về cho Windows\nLàm lại video mẫu: cargo run --release -p cong_cu -- mau",
        ),
    }
}
