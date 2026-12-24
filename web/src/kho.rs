//! Kho trong trình duyệt (IndexedDB): bộ giọng đã tải, tệp giọng, ảnh và bản nháp của người dùng.
use crate::js::{cua_so, loi_js};
use futures_channel::oneshot;
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{IdbDatabase, IdbRequest, IdbTransactionMode};

const TEN: &str = "xuong_video";
const NGAN: &[&str] = &["giong", "am", "anh", "du_an", "khac"];
async fn cho(r: &IdbRequest) -> Result<JsValue, String> {
    let (g, n) = oneshot::channel::<Result<JsValue, String>>();
    let g = Rc::new(RefCell::new(Some(g)));
    let (g1, g2, r1, r2) = (g.clone(), g, r.clone(), r.clone());
    let xong = Closure::once(move || {
        if let Some(g) = g1.borrow_mut().take() {
            let _ = g.send(r1.result().map_err(loi_js));
        }
    });
    let hong = Closure::once(move || {
        if let Some(g) = g2.borrow_mut().take() {
            let _ = g.send(Err(crate::js::chuoi(&crate::js::lay(&r2, "error"), "message")));
        }
    });
    r.set_onsuccess(Some(xong.as_ref().unchecked_ref()));
    r.set_onerror(Some(hong.as_ref().unchecked_ref()));
    n.await.unwrap_or(Err("kho đóng".into()))
}
async fn mo() -> Result<IdbDatabase, String> {
    let f = cua_so().indexed_db().map_err(loi_js)?.ok_or("không có kho")?;
    let r = f.open_with_u32(TEN, 1).map_err(loi_js)?;
    let r2 = r.clone();
    let nang = Closure::once(move || {
        if let Ok(d) = r2.result() {
            let d: IdbDatabase = d.unchecked_into();
            for n in NGAN {
                let _ = d.create_object_store(n);
            }
        }
    });
    r.set_onupgradeneeded(Some(nang.as_ref().unchecked_ref()));
    cho(&r).await.map(|v| v.unchecked_into())
}
pub async fn doc(ngan: &str, khoa: &str) -> Option<JsValue> {
    let d = mo().await.ok()?;
    let r = d.transaction_with_str(ngan).ok()?.object_store(ngan).ok()?.get(&khoa.into()).ok()?;
    let v = cho(&r).await.ok();
    d.close();
    v.filter(|v| !v.is_undefined())
}
pub async fn ghi(ngan: &str, khoa: &str, v: &JsValue) -> Result<(), String> {
    let d = mo().await?;
    let r = d
        .transaction_with_str_and_mode(ngan, IdbTransactionMode::Readwrite)
        .map_err(loi_js)?
        .object_store(ngan)
        .map_err(loi_js)?
        .put_with_key(v, &khoa.into())
        .map_err(loi_js)?;
    let k = cho(&r).await;
    d.close();
    k.map(|_| ())
}
pub async fn xoa(ngan: &str, khoa: &str) {
    if let Ok(d) = mo().await {
        if let Ok(r) = d
            .transaction_with_str_and_mode(ngan, IdbTransactionMode::Readwrite)
            .and_then(|t| t.object_store(ngan))
            .and_then(|s| s.delete(&khoa.into()))
        {
            let _ = cho(&r).await;
        }
        d.close();
    }
}
/// Mọi khoá trong một ngăn
pub async fn khoa(ngan: &str) -> Vec<String> {
    let Ok(d) = mo().await else { return vec![] };
    let r =
        d.transaction_with_str(ngan).ok().and_then(|t| t.object_store(ngan).ok()).and_then(|s| s.get_all_keys().ok());
    let v = match r {
        Some(r) => cho(&r).await.ok(),
        None => None,
    };
    d.close();
    v.map(|v| js_sys::Array::from(&v).iter().filter_map(|k| k.as_string()).collect()).unwrap_or_default()
}
