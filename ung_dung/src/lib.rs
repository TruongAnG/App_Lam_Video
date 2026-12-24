//! Xưởng video chạy trên máy của bạn: máy chủ nhỏ chỉ nghe trong máy, cửa sổ app, và phần nối AI.
pub mod ai;
pub mod cua_so;
pub mod khoa;
pub mod may_chu;
pub mod tim;
pub mod tim_ai;
pub mod trong_may;

/// Bản của app, lấy từ Cargo.toml
pub const BAN: &str = env!("CARGO_PKG_VERSION");
/// Tên để hai lần mở app nhận ra nhau
pub const TEN_MAY: &str = "xuong-video";
/// Giữ một cổng cố định, vì video đã lưu gắn với địa chỉ này
pub const CONG: u16 = 47813;
