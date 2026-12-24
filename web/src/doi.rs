//! Đội thợ: mở luồng nền, giao việc và chờ kết quả.
use crate::js::{chuoi, lay, vat};
use futures_channel::oneshot;
use js_sys::Array;
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{MessageEvent, Worker};

type Cho = Rc<RefCell<HashMap<u32, oneshot::Sender<JsValue>>>>;
pub struct Nguoi {
    w: Worker,
    cho: Cho,
    so: Cell<u32>,
    pub hong: Rc<Cell<bool>>,
    _nghe: Closure<dyn FnMut(MessageEvent)>,
    _loi: Closure<dyn FnMut(JsValue)>,
}
impl Nguoi {
    pub fn moi(mo_dun: &JsValue) -> Result<Rc<Nguoi>, String> {
        let w = Worker::new("tho.js").map_err(crate::js::loi_js)?;
        let cho: Cho = Default::default();
        let hong = Rc::new(Cell::new(false));
        let (c, h) = (cho.clone(), hong.clone());
        let nghe = Closure::<dyn FnMut(MessageEvent)>::new(move |e: MessageEvent| {
            let d = e.data();
            if lay(&d, "chet").is_truthy() {
                h.set(true);
            }
            if let Some(s) = lay(&d, "so").as_f64() {
                let o = c.borrow_mut().remove(&(s as u32));
                if let Some(o) = o {
                    let _ = o.send(d);
                }
            }
        });
        w.set_onmessage(Some(nghe.as_ref().unchecked_ref()));
        // thợ hỏng: trả lời mọi việc đang chờ để không ai đợi mãi
        let (c, h) = (cho.clone(), hong.clone());
        let loi = Closure::<dyn FnMut(JsValue)>::new(move |e: JsValue| {
            h.set(true);
            let m = chuoi(&e, "message");
            for (_, o) in c.borrow_mut().drain() {
                let _ = o.send(vat(&[("loi", m.clone().into())]).into());
            }
        });
        w.set_onerror(Some(loi.as_ref().unchecked_ref()));
        w.post_message(&vat(&[("mo_dun", mo_dun.clone())])).map_err(crate::js::loi_js)?;
        Ok(Rc::new(Nguoi { w, cho, so: Cell::new(1), hong, _nghe: nghe, _loi: loi }))
    }
    /// Số việc đang chờ
    pub fn ban(&self) -> usize {
        self.cho.borrow().len()
    }
    pub fn gui(&self, viec: &str, ds: &[(&str, JsValue)], chuyen: &[JsValue]) -> oneshot::Receiver<JsValue> {
        let (g, n) = oneshot::channel();
        let so = self.so.get();
        self.so.set(so.wrapping_add(1));
        let o = vat(ds);
        let _ = js_sys::Reflect::set(&o, &"viec".into(), &viec.into());
        let _ = js_sys::Reflect::set(&o, &"so".into(), &(so as f64).into());
        let a = Array::new();
        for c in chuyen {
            a.push(c);
        }
        self.cho.borrow_mut().insert(so, g);
        if self.w.post_message_with_transfer(&o, &a).is_err() {
            self.cho.borrow_mut().remove(&so);
        }
        n
    }
    pub async fn goi(&self, viec: &str, ds: &[(&str, JsValue)], chuyen: &[JsValue]) -> Result<JsValue, String> {
        nhan(self.gui(viec, ds, chuyen)).await
    }
}
impl Drop for Nguoi {
    fn drop(&mut self) {
        self.w.terminate();
    }
}
pub async fn nhan(r: oneshot::Receiver<JsValue>) -> Result<JsValue, String> {
    let d = r.await.map_err(|_| "Luồng nền đã dừng".to_string())?;
    let l = chuoi(&d, "loi");
    if l.is_empty() {
        Ok(d)
    } else {
        Err(l)
    }
}
