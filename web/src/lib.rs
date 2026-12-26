//! Xưởng video: app làm video chạy trọn trong trình duyệt, viết bằng Rust.
#![allow(non_snake_case)]
mod ai;
mod doc_giong;
mod doi;
mod du_an;
#[path = "../../chung/du_lieu.rs"]
mod du_lieu;
mod gd;
#[path = "../../chung/hoi.rs"]
mod hoi;
mod js;
mod kho;
mod mau;
mod may;
#[path = "../../chung/muc.rs"]
mod muc;
mod nen;
mod nhap;
#[path = "../../chung/nhe.rs"]
mod nhe;
#[path = "../../chung/sua.rs"]
mod sua;
mod tho;
#[path = "../../chung/to_ai.rs"]
mod to_ai;
#[path = "../../chung/tro_ly.rs"]
mod tro_ly;
#[path = "../../chung/viet.rs"]
mod viet;
mod xuat;
use wasm_bindgen::prelude::*;

/// Báo lỗi hoảng của Rust ra bảng điều khiển để dễ tìm
pub(crate) fn bao_loi() {
    use std::sync::Once;
    static MOT: Once = Once::new();
    MOT.call_once(|| {
        std::panic::set_hook(Box::new(|i| {
            let l = i.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
            let m = i
                .payload()
                .downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| i.payload().downcast_ref::<String>().cloned())
                .unwrap_or_default();
            web_sys_console(&format!("Rust dừng ở {l}: {m}"));
        }))
    });
}
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console, js_name = error)]
    fn web_sys_console(s: &str);
}
