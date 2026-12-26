//! Cách viết số và giờ cho người Việt đọc.

/// Phút:giây
pub fn phut(t: f64) -> String {
    let t = t.max(0.0).floor() as u32;
    format!("{}:{:02}", t / 60, t % 60)
}
/// Số kiểu Việt, dấu phẩy thập phân
pub fn so_viet(v: f64, le: usize) -> String {
    format!("{v:.le$}").replace('.', ",")
}
/// Điểm 1 tới 10: «9 điểm», «7,5 điểm»
pub fn diem_viet(d: f64) -> String {
    format!("{} điểm", so_viet(d, if d.fract() < 0.05 || d.fract() > 0.95 { 0 } else { 1 }))
}
