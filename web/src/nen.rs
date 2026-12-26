//! Chỗ dựa của phần dùng chung khi chạy trên trang: tín hiệu của Leptos, đồng hồ và kho của trình duyệt.
pub use crate::js::{cho, ghi_nho, nho, tai_chu};
pub use leptos::prelude::*;
pub use wasm_bindgen_futures::spawn_local;

/// Ảnh gửi cho AI xem
pub type Anh = web_sys::Blob;

/// Mili giây kể từ năm 1970
pub fn bay_gio() -> f64 {
    js_sys::Date::now()
}
/// Số ngẫu nhiên từ 0 tới 1
pub fn ngau_nhien() -> f64 {
    js_sys::Math::random()
}
/// Đọc và ghi một mẩu chữ trong ngăn «khac» của kho
pub async fn kho_chu(khoa: &str) -> Option<String> {
    crate::kho::doc("khac", khoa).await?.as_string()
}
pub async fn ghi_kho_chu(khoa: &str, v: &str) {
    let _ = crate::kho::ghi("khac", khoa, &v.into()).await;
}
