//! Xưởng video cho Windows. Cửa sổ vẽ bằng egui, hình vẽ bằng lõi của app, không có trình duyệt nào ở trong.
//! Phần nghĩ kịch bản, trợ lý và cách sửa video nằm ở thư mục `chung`, dùng chung với bản trên trang.
#[path = "../../chung/du_lieu.rs"]
pub mod du_lieu;
#[path = "../../chung/hoi.rs"]
mod hoi;
#[path = "../../chung/muc.rs"]
mod muc;
#[path = "../../chung/nhe.rs"]
mod nhe;
#[path = "../../chung/sua.rs"]
mod sua;
#[path = "../../chung/to_ai.rs"]
pub mod to_ai;
#[path = "../../chung/tro_ly.rs"]
pub mod tro_ly;
#[path = "../../chung/viet.rs"]
mod viet;

pub mod ai;
mod am_thanh;
pub mod cai;
pub mod cap_nhat;
mod doc_giong;
pub mod du_an;
pub mod gd;
pub mod goi;
pub mod hang;
pub mod he;
mod kho;
pub mod khoa;
pub mod man_hinh;
pub mod mau;
pub mod may;
pub mod nen;
pub mod nhap;
mod phim;
mod tho;
pub mod tim;
pub mod tim_ai;
pub mod trong_may;
pub mod xuat;

/// Tên app, cũng là tên cửa sổ
pub const TEN: &str = "Xưởng video";
/// Hình, phông chữ, giọng, tiếng động và mã của người khác: lấy ở đâu, theo giấy phép nào
pub const GIAY_PHEP: &str = include_str!("../../NGUON_VA_GIAY_PHEP.txt");
/// Bản của app, lấy từ Cargo.toml
pub const BAN: &str = env!("CARGO_PKG_VERSION");
