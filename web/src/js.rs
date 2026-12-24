//! Cầu nối mỏng với trình duyệt.
use js_sys::{Array, Function, Object, Promise, Reflect, Uint8Array};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::JsFuture;

pub fn vat(ds: &[(&str, JsValue)]) -> Object {
    let o = Object::new();
    for (k, v) in ds {
        let _ = Reflect::set(&o, &(*k).into(), v);
    }
    o
}
pub fn lay(o: &JsValue, k: &str) -> JsValue {
    Reflect::get(o, &k.into()).unwrap_or(JsValue::UNDEFINED)
}
pub fn chuoi(o: &JsValue, k: &str) -> String {
    lay(o, k).as_string().unwrap_or_default()
}
pub fn so(o: &JsValue, k: &str) -> f64 {
    lay(o, k).as_f64().unwrap_or(0.0)
}
pub fn cua_so() -> web_sys::Window {
    web_sys::window().expect("cửa sổ")
}
pub fn giay() -> web_sys::Document {
    cua_so().document().expect("trang")
}
/// Mili giây kể từ lúc mở trang
pub fn gio() -> f64 {
    cua_so().performance().map(|p| p.now()).unwrap_or(0.0)
}
pub fn loi_js(e: JsValue) -> String {
    let m = chuoi(&e, "message");
    if !m.is_empty() {
        m
    } else {
        e.as_string().unwrap_or_else(|| "có trục trặc".into())
    }
}
/// Gọi một hàm của đối tượng JS
pub fn goi(o: &JsValue, ten: &str, vao: &[JsValue]) -> Result<JsValue, JsValue> {
    let f: Function = lay(o, ten).dyn_into().map_err(|_| JsValue::from_str(&format!("thiếu {ten}")))?;
    let a = Array::new();
    for v in vao {
        a.push(v);
    }
    f.apply(o, &a)
}
/// Gọi rồi chờ nếu hàm trả về lời hứa
pub async fn goi_cho(o: &JsValue, ten: &str, vao: &[JsValue]) -> Result<JsValue, JsValue> {
    doi(goi(o, ten, vao)?).await
}
pub async fn doi(v: JsValue) -> Result<JsValue, JsValue> {
    JsFuture::from(Promise::resolve(&v)).await
}
pub async fn cho(ms: i32) {
    let p = Promise::new(&mut |xong, _| {
        let _ = cua_so().set_timeout_with_callback_and_timeout_and_arguments_0(&xong, ms);
    });
    let _ = JsFuture::from(p).await;
}
/// Nhường cho trình duyệt vẽ một nhịp
pub async fn nhuong() {
    let p = Promise::new(&mut |xong, _| {
        let _ = cua_so().request_animation_frame(&xong);
    });
    let _ = JsFuture::from(p).await;
}
async fn tai(url: &str) -> Result<web_sys::Response, String> {
    let mut loi = String::new();
    for lan in 0..3 {
        if lan > 0 {
            cho(400 * lan).await;
        }
        match JsFuture::from(cua_so().fetch_with_str(url)).await {
            Ok(r) => {
                let r: web_sys::Response = r.unchecked_into();
                if r.ok() {
                    return Ok(r);
                }
                loi = format!("{url}: {}", r.status());
                if r.status() < 500 && r.status() != 429 {
                    break;
                }
            }
            Err(e) => loi = loi_js(e),
        }
    }
    Err(format!("Không tải được {loi}"))
}
pub async fn tai_chu(url: &str) -> Result<String, String> {
    let p = tai(url).await?.text().map_err(loi_js)?;
    JsFuture::from(p).await.map_err(loi_js).map(|v| v.as_string().unwrap_or_default())
}
pub async fn tai_mang(url: &str) -> Result<Uint8Array, String> {
    let p = tai(url).await?.array_buffer().map_err(loi_js)?;
    JsFuture::from(p).await.map_err(loi_js).map(|v| Uint8Array::new(&v))
}
/// Ghi nhớ nhỏ, chỉ để tiện: mất cũng không sao
pub fn nho(k: &str) -> Option<String> {
    cua_so().local_storage().ok()??.get_item(k).ok()?
}
pub fn ghi_nho(k: &str, v: &str) {
    if let Ok(Some(s)) = cua_so().local_storage() {
        let _ = s.set_item(k, v);
    }
}
pub fn f32_mang(x: &[f32]) -> js_sys::Float32Array {
    js_sys::Float32Array::from(x)
}
