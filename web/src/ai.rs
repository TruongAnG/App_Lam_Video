//! Nói chuyện với AI khi mở app trong claude.ai: dùng Claude của trang.
//! Phần hỏi lại khi bận và đọc câu trả lời nằm ở `chung/hoi.rs`.
pub use crate::hoi::*;
use crate::js::*;
use js_sys::Array;
use std::cell::RefCell;
use wasm_bindgen::{prelude::*, JsCast};

#[derive(Clone)]
struct Quyen {
    f: js_sys::Function,
    tim: bool,
    anh: bool,
}
thread_local! {
    static Q: RefCell<Option<Quyen>> = const { RefCell::new(None) };
}
/// Bản trên trang thì luôn là Claude
pub fn ban_tai_ve() -> bool {
    false
}
/// Tên AI đang dùng, để nói cho đúng trong lời báo
pub fn ten() -> String {
    "Claude".into()
}
/// Tên AI vừa trả lời; rỗng khi dùng Claude của trang
pub fn vua_tra_loi() -> String {
    String::new()
}
/// Muốn dùng phần AI thì phải làm gì
pub fn can_gi() -> &'static str {
    "cần mở app trong claude.ai"
}
/// Đi tìm AI miễn phí là việc của bản cài trên máy
pub async fn tim_ai_xong(_nghe: impl Fn(&MienPhi)) -> Result<MienPhi, String> {
    Err("Phần này chỉ có ở bản cài trên máy".into())
}
/// Trang không đọc được link của nơi khác, Claude tự tìm lấy
pub async fn doc_link(_s: &str, _huy: &Huy) -> (Vec<Trang>, Vec<String>) {
    (vec![], vec![])
}
/// Xin một khả năng của trang (AI, kho dữ liệu, tải về…); trang mở ngoài claude.ai thì không có
pub async fn xin(ten: &str) -> Option<JsValue> {
    let c = lay(&cua_so(), "claude");
    if !c.is_object() {
        return None;
    }
    let v = goi_cho(&c, "use", &[ten.into()]).await.ok()?;
    if v.is_null() || v.is_undefined() {
        None
    } else {
        Some(v)
    }
}
pub async fn mo() {
    let Some(s) = xin("sample").await else { return dat(None) };
    let g = goi_cho(&s, "limits", &[]).await.unwrap_or(JsValue::UNDEFINED);
    let co = |k: &str| lay(&g, k).is_truthy();
    let (tim, anh) = (co("webSearch"), co("images"));
    dat(s.dyn_into().ok().map(|f| Quyen { f, tim, anh }))
}
fn dat(q: Option<Quyen>) {
    let c = q.as_ref().map_or(CoAi::Khong, |q| CoAi::Co { tim: q.tim, anh: q.anh });
    Q.with(|x| *x.borrow_mut() = q);
    dat_co_ai(c);
}

/// Nút dừng cho một chuỗi lần hỏi
#[derive(Clone)]
pub struct Huy(JsValue);
impl Huy {
    pub fn moi() -> Huy {
        let f: js_sys::Function = lay(&js_sys::global(), "AbortController").unchecked_into();
        Huy(js_sys::Reflect::construct(&f, &Array::new()).unwrap_or(JsValue::NULL))
    }
    fn tin(&self) -> JsValue {
        lay(&self.0, "signal")
    }
    pub fn dung(&self) {
        let _ = goi(&self.0, "abort", &[]);
    }
    pub fn da_dung(&self) -> bool {
        lay(&self.tin(), "aborted").is_truthy()
    }
}

fn doi_loi(e: JsValue) -> LoiAi {
    let ma = chuoi(&e, "code");
    if matches!(ma.as_str(), "cancelled" | "aborted") || chuoi(&e, "name") == "AbortError" {
        return LoiAi::moi("aborted", "Đã dừng");
    }
    loi_tu(&ma, chuoi(&e, "reason") == "usage_limit", 0.0, &loi_js(e))
}
/// Hỏi một lượt; bận hay hỏng thì phần chung lo việc hỏi lại
pub async fn hoi_mot(h: &Hoi, _lan: u32, dan: Option<Nghe>) -> Result<Dap, LoiAi> {
    let q = Q
        .with(|q| q.borrow().clone())
        .ok_or_else(|| LoiAi::moi("khong_co", &format!("Phần AI {}", can_gi())))?;
    let nghe = dan.map(|d| {
        Closure::<dyn FnMut(JsValue)>::new(move |e: JsValue| {
            let t = chuoi(&e, "text");
            if !t.starts_with("Thinking") {
                (d.borrow_mut())(t)
            }
        })
    });
    let vao: JsValue = if h.loi.len() == 1 {
        h.loi[0].1.as_str().into()
    } else {
        let a = Array::new();
        for (n, s) in &h.loi {
            a.push(&vat(&[("role", if *n { "user" } else { "assistant" }.into()), ("content", s.as_str().into())]));
        }
        a.into()
    };
    let tc = vat(&[("modelTier", if h.kho { "complex" } else { "default" }.into()), ("cache", false.into())]);
    let dat = |k: &str, v: JsValue| {
        let _ = js_sys::Reflect::set(&tc, &k.into(), &v);
    };
    if h.tim && q.tim {
        dat("webSearch", true.into());
    }
    if !h.anh.is_empty() && q.anh {
        dat("images", h.anh.iter().collect::<Array>().into());
    }
    if let Some(t) = &h.huy {
        dat("signal", t.tin());
    }
    if let Some(n) = &nghe {
        dat("onText", n.as_ref().clone());
    }
    let r = doi(q.f.call2(&JsValue::NULL, &vao, &tc).map_err(doi_loi)?).await.map_err(doi_loi)?;
    let nguon = lay(&r, "sources")
        .dyn_into::<Array>()
        .map(|a| {
            a.iter()
                .map(|x| (chuoi(&x, "title"), chuoi(&x, "url")))
                .filter(|x| x.1.starts_with("https://") || x.1.starts_with("http://"))
                .collect()
        })
        .unwrap_or_default();
    Ok(Dap { chu: chuoi(&r, "text"), nguon, cut: lay(&r, "truncated").is_truthy(), may: false })
}
/// Hôm nay, dạng 23/12/2026
pub fn hom_nay() -> String {
    let d = js_sys::Date::new_0();
    format!("{:02}/{:02}/{}", d.get_date(), d.get_month() + 1, d.get_full_year())
}
