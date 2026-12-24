//! Âm thanh của xưởng: giải mã mọi loại tệp thường gặp, trộn giọng với nhạc và tiếng động,
//! nén AAC và đóng gói thành MP4. Tất cả bằng Rust, không nhờ trình duyệt.
pub mod aac;
pub mod giai_ma;
pub mod khop;
pub mod mp4;
pub mod tron;
/// Tần số chung của cả xưởng
pub const HZ: u32 = 44100;
