//! Xưởng video: app làm video chạy trọn trong trình duyệt, viết bằng Rust.
#![allow(non_snake_case)]
mod ai;
mod doc_giong;
mod doi;
mod du_an;
mod du_lieu;
mod gd;
mod js;
mod kho;
mod mau;
mod may;
mod nhap;
mod nhe;
mod tho;
mod to_ai;
mod tro_ly;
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
