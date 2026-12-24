//! Nói chuyện với Claude qua trang claude.ai: hỏi, tìm trên mạng, nhìn ảnh, đọc kết quả JSON.
use crate::js::*;
use js_sys::Array;
use leptos::prelude::*;
use serde_json::Value;
use std::cell::RefCell;
use wasm_bindgen::{prelude::*, JsCast};

#[derive(Clone)]
struct Quyen {
    s: JsValue,
    tim: bool,
    anh: bool,
}
/// Trạng thái phần AI: chưa biết, không có, có (tìm được trên mạng, xem được ảnh)
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CoAi {
    ChuaRo,
    Khong,
    Co { tim: bool, anh: bool },
}
thread_local! {
    static Q: RefCell<Option<Quyen>> = const { RefCell::new(None) };
    static TT: RefCell<Option<RwSignal<CoAi>>> = const { RefCell::new(None) };
    static BAN: RefCell<Option<RwSignal<u32>>> = const { RefCell::new(None) };
}
pub fn dat_tin(t: RwSignal<CoAi>) {
    TT.with(|x| *x.borrow_mut() = Some(t));
    BAN.with(|x| *x.borrow_mut() = Some(RwSignal::new(0)));
}
/// Có câu hỏi nào đang phải chờ Claude rảnh không
pub fn dang_cho() -> bool {
    BAN.with(|b| *b.borrow()).is_some_and(|b| b.get() > 0)
}
/// Chờ `ms` rồi mới hỏi lại; trả về false nếu người dùng bấm dừng
async fn cho_ranh(ms: f64, huy: &Option<JsValue>) -> bool {
    let ban = BAN.with(|b| *b.borrow());
    let dem = |f: fn(&mut u32)| {
        if let Some(b) = ban {
            b.update(f)
        }
    };
    dem(|n| *n += 1);
    let het = js_sys::Date::now() + ms;
    let mut dung = false;
    while js_sys::Date::now() < het && !dung {
        cho(250).await;
        dung = huy.as_ref().is_some_and(|t| lay(t, "aborted").is_truthy());
    }
    dem(|n| *n = n.saturating_sub(1));
    !dung
}
pub fn co_ai() -> CoAi {
    TT.with(|t| t.borrow().map_or(CoAi::Khong, |t| t.get()))
}
fn co_ai_im() -> CoAi {
    TT.with(|t| t.borrow().map_or(CoAi::Khong, |t| t.get_untracked()))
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
    let kq = match xin("sample").await {
        None => CoAi::Khong,
        Some(s) => {
            let g = goi_cho(&s, "limits", &[]).await.unwrap_or(JsValue::UNDEFINED);
            let q = Quyen { tim: lay(&g, "webSearch").is_truthy(), anh: lay(&g, "images").is_truthy(), s };
            let c = CoAi::Co { tim: q.tim, anh: q.anh };
            Q.with(|x| *x.borrow_mut() = Some(q));
            c
        }
    };
    TT.with(|t| {
        if let Some(t) = *t.borrow() {
            t.set(kq)
        }
    });
}

#[derive(Default)]
pub struct Hoi {
    pub loi: Vec<(bool, String)>,
    pub kho: bool,
    pub tim: bool,
    pub anh: Vec<web_sys::Blob>,
    pub huy: Option<JsValue>,
}
impl Hoi {
    pub fn moi(s: impl Into<String>) -> Hoi {
        Hoi { loi: vec![(true, s.into())], ..Default::default() }
    }
    /// Việc cần suy nghĩ kỹ
    pub fn kho(mut self) -> Hoi {
        self.kho = true;
        self
    }
    pub fn tim(mut self, t: bool) -> Hoi {
        self.tim = t;
        self
    }
    pub fn huy(mut self, h: &Huy) -> Hoi {
        self.huy = Some(h.tin());
        self
    }
}
pub struct Dap {
    pub chu: String,
    pub nguon: Vec<(String, String)>,
    pub cut: bool,
}
#[derive(Clone, Debug)]
pub struct LoiAi {
    pub ma: String,
    pub chu: String,
}
impl LoiAi {
    fn moi(ma: &str, chu: &str) -> LoiAi {
        LoiAi { ma: ma.into(), chu: chu.into() }
    }
    pub fn huy(&self) -> bool {
        self.ma == "aborted"
    }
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
    let ten = chuoi(&e, "name");
    if matches!(ma.as_str(), "cancelled" | "aborted") || ten == "AbortError" {
        return LoiAi::moi("aborted", "Đã dừng");
    }
    match ma.as_str() {
        "not_granted" => LoiAi::moi(&ma, "Bạn chưa cho phép app dùng Claude. Tải lại trang, bấm lại rồi chọn cho phép"),
        "rate_limited" if chuoi(&e, "reason") == "usage_limit" => LoiAi::moi(
            &ma,
            "Bạn đã dùng hết lượt Claude lúc này. Đợi có lượt mới rồi bấm lại, phần đã xong vẫn giữ nguyên",
        ),
        "rate_limited" => {
            LoiAi::moi(&ma, "Claude đang bận vì hỏi dồn dập. Đợi một lát rồi bấm lại, phần đã xong vẫn giữ nguyên")
        }
        "session_expired" => LoiAi::moi(&ma, "Phiên đăng nhập claude.ai đã hết. Đăng nhập lại rồi bấm lại"),
        "sampling_disabled" | "not_declared" | "capability_disabled" | "capability_removed" => {
            LoiAi::moi(&ma, "Tài khoản này chưa dùng được phần AI ở đây. Các phần khác của app vẫn chạy")
        }
        "prompt_too_large" => LoiAi::moi(&ma, "Tư liệu dài quá. Bớt chữ rồi bấm lại"),
        "image_rejected" | "images_unavailable" => {
            LoiAi::moi(&ma, "AI không đọc được ảnh này. Dùng ảnh JPG hoặc PNG khác rồi thử lại")
        }
        "refused" => LoiAi::moi(&ma, "AI không nhận làm nội dung này. Sửa lại lời yêu cầu rồi thử lại"),
        "empty_completion" => LoiAi::moi(&ma, "AI chưa viết được gì. Nói ngắn hoặc rõ hơn rồi bấm lại"),
        "upstream_error" => {
            LoiAi::moi(&ma, "Đường tới AI bị ngắt giữa chừng. Bấm lại giúp mình, phần đã xong vẫn giữ nguyên")
        }
        _ => {
            let m = loi_js(e);
            LoiAi::moi(&ma, &format!("AI chưa trả lời được ({})", m.chars().take(140).collect::<String>()))
        }
    }
}
/// Hỏi một lần. `dan` nhận toàn bộ phần chữ đã có mỗi khi có thêm.
pub async fn hoi(h: Hoi, dan: Option<Box<dyn FnMut(String)>>) -> Result<Dap, LoiAi> {
    let q =
        Q.with(|q| q.borrow().clone()).ok_or(LoiAi::moi("khong_co", "Phần AI chỉ chạy khi mở app trong claude.ai"))?;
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
        dat("signal", t.clone());
    }
    let nghe = dan.map(|mut d| {
        Closure::<dyn FnMut(JsValue)>::new(move |e: JsValue| {
            let t = chuoi(&e, "text");
            if !t.starts_with("Thinking") {
                d(t)
            }
        })
    });
    if let Some(n) = &nghe {
        dat("onText", n.as_ref().clone());
    }
    let f: js_sys::Function = q.s.clone().dyn_into().map_err(|_| LoiAi::moi("khong_co", "Phần AI chưa sẵn sàng"))?;
    // Claude bận hoặc đường truyền chập chờn thì chờ một lát rồi hỏi lại, tối đa hai lần
    let mut lan = 0;
    let r = loop {
        let p = f.call2(&JsValue::NULL, &vao, &tc).map_err(doi_loi)?;
        let e = match doi(p).await {
            Ok(r) => break r,
            Err(e) => e,
        };
        let het_luot = chuoi(&e, "reason") == "usage_limit";
        let nghi = match (chuoi(&e, "code").as_str(), lan) {
            ("rate_limited", 0) if !het_luot => 6_000.0,
            ("rate_limited", 1) if !het_luot => 20_000.0,
            ("upstream_error", 0) => 1_500.0,
            _ => return Err(doi_loi(e)),
        };
        lan += 1;
        // cộng thêm chút ngẫu nhiên để các câu hỏi chạy cùng lúc không dồn lại một chỗ
        if !cho_ranh(nghi * (1.0 + js_sys::Math::random() * 0.5), &h.huy).await {
            return Err(LoiAi::moi("aborted", "Đã dừng"));
        }
    };
    let nguon = lay(&r, "sources")
        .dyn_into::<Array>()
        .map(|a| {
            a.iter()
                .map(|x| (chuoi(&x, "title"), chuoi(&x, "url")))
                .filter(|x| x.1.starts_with("https://") || x.1.starts_with("http://"))
                .collect()
        })
        .unwrap_or_default();
    Ok(Dap { chu: chuoi(&r, "text"), nguon, cut: lay(&r, "truncated").is_truthy() })
}
/// Hỏi và đọc câu trả lời dạng JSON; hỏng thì nhờ sửa lại đúng một lần
pub async fn hoi_json<T: serde::de::DeserializeOwned>(
    h: Hoi,
    dan: Option<Box<dyn FnMut(String)>>,
) -> Result<(T, Vec<(String, String)>), LoiAi> {
    let (loi, huy) = (h.loi.clone(), h.huy.clone());
    let d = hoi(h, dan).await?;
    let e = match doc_json::<T>(&d.chu) {
        Ok(v) => return Ok((v, d.nguon)),
        Err(e) => e,
    };
    let mut l = loi;
    l.push((false, d.chu.chars().take(60_000).collect()));
    l.push((
        true,
        format!(
            "JSON vừa rồi chưa đọc được ({e}). Trả lại toàn bộ, đúng một khối JSON hợp lệ, không thêm chữ nào khác."
        ),
    ));
    let d2 = hoi(Hoi { loi: l, kho: false, tim: false, anh: vec![], huy }, None).await?;
    doc_json(&d2.chu)
        .map(|v| (v, d.nguon))
        .map_err(|_| LoiAi::moi("json", "AI trả lời sai khuôn nên app chưa đọc được. Bấm lại để hỏi lần nữa"))
}
/// Tìm khối JSON trong câu trả lời; chịu được chữ thừa, dấu phẩy thừa và phần cuối bị cụt.
/// Có nhiều khối (ví dụ số chú thích [1] trong lời dẫn) thì lấy khối dài nhất.
pub fn doc_json<T: serde::de::DeserializeOwned>(s: &str) -> Result<T, String> {
    let s = &bo_trich(s);
    let mut tot: Option<(usize, Value)> = None;
    let mut i = 0;
    while let Some(k) = s[i..].find(['{', '[']) {
        let a = i + k;
        let mut de = serde_json::Deserializer::from_str(&s[a..]).into_iter::<Value>();
        let kq = match de.next() {
            Some(Ok(v)) => Some((de.byte_offset(), v)),
            _ => {
                let (t, dai) = va_json(&s[a..]);
                serde_json::from_str(&t).ok().map(|v| (dai, v))
            }
        };
        match kq {
            Some((dai, v)) => {
                i = a + dai.max(1);
                if tot.as_ref().is_none_or(|t| dai > t.0) {
                    tot = Some((dai, v));
                }
            }
            None => i = a + 1,
        }
    }
    let mut v = tot.ok_or("không thấy JSON")?.1;
    // khối bị bọc thừa một lớp ngoặc vuông
    if let Value::Array(a) = &mut v {
        if a.len() != 1 || !a[0].is_object() {
            return Err("cần một object {…}, không phải danh sách".into());
        }
        v = a.remove(0);
    }
    // bọc thừa một lớp tên, kiểu {"nhan_vat": {…}}
    if let Value::Object(o) = &mut v {
        if o.len() == 1 && o.values().all(|x| x.as_object().is_some_and(|x| x.len() > 1)) {
            v = o.values_mut().next().map(Value::take).unwrap_or_default();
        }
    }
    loi::mem::bo_null(&mut v);
    serde_json::from_value(v).map_err(|e| e.to_string())
}
/// Bỏ thẻ trích dẫn <cite …> mà AI hay chèn khi có tìm trên mạng
fn bo_trich(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut t = s;
    while let Some(i) = [t.find("<cite"), t.find("</cite")].into_iter().flatten().min() {
        o.push_str(&t[..i]);
        let Some(j) = t[i..].find('>') else { return o };
        t = &t[i + j + 1..];
    }
    o + t
}
/// Vá JSON: bỏ dấu phẩy thừa, đóng nốt ngoặc và chuỗi còn mở. Trả về cả số byte đã dùng
fn va_json(s: &str) -> (String, usize) {
    let mut o = String::with_capacity(s.len() + 16);
    let mut mo: Vec<char> = vec![];
    let (mut trong, mut thoat) = (false, false);
    for (vi, c) in s.char_indices() {
        if trong {
            if thoat {
                thoat = false;
            } else if c == '\\' {
                thoat = true;
            } else if c == '"' {
                trong = false;
            } else if c == '\n' {
                o.push_str("\\n");
                continue;
            }
            o.push(c);
            continue;
        }
        match c {
            '"' => {
                trong = true;
                o.push(c);
            }
            '{' => {
                mo.push('}');
                o.push(c);
            }
            '[' => {
                mo.push(']');
                o.push(c);
            }
            '}' | ']' => {
                while o.trim_end().ends_with(',') {
                    let n = o.trim_end().len() - 1;
                    o.truncate(n);
                }
                if mo.last() == Some(&c) {
                    mo.pop();
                    o.push(c);
                    if mo.is_empty() {
                        return (o, vi + 1);
                    }
                }
            }
            _ => o.push(c),
        }
    }
    if trong {
        o.push('"');
    }
    let t = o.trim_end();
    if t.ends_with(':') {
        o.push_str("null");
    }
    while o.trim_end().ends_with(',') {
        let n = o.trim_end().len() - 1;
        o.truncate(n);
    }
    while let Some(c) = mo.pop() {
        o.push(c);
    }
    (o, s.len())
}
/// Có AI mà còn tìm được trên mạng không
pub fn tim_duoc() -> bool {
    matches!(co_ai_im(), CoAi::Co { tim: true, .. })
}
pub fn xem_duoc() -> bool {
    matches!(co_ai_im(), CoAi::Co { anh: true, .. })
}
pub fn san() -> bool {
    matches!(co_ai_im(), CoAi::Co { .. })
}
/// Hôm nay, dạng 23/12/2026
pub fn hom_nay() -> String {
    let d = js_sys::Date::new_0();
    format!("{:02}/{:02}/{}", d.get_date(), d.get_month() + 1, d.get_full_year())
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn json() {
        let v: Value = doc_json("Đây nhé:\n```json\n{\"a\": [1, 2,], \"b\": \"x\",}\n``` xong").unwrap();
        assert_eq!(v["a"][1], 2);
        assert_eq!(v["b"], "x");
        let v: Value = doc_json("{\"cau\": [{\"loi\": \"một\"}, {\"loi\": \"hai").unwrap();
        assert_eq!(v["cau"][1]["loi"], "hai");
        assert!(doc_json::<Value>("không có gì").is_err());
        // có chú thích và thẻ trích dẫn trước khối thật
        let v: Value = doc_json("Mình đọc hai trang [1] và [2].\n{\"y\": [{\"noi\": \"<cite index=\"1-2\">Mèo ngủ</cite> nhiều\", \"nguon\": null}]}\nHết {nhé}").unwrap();
        assert_eq!(v["y"][0]["noi"], "Mèo ngủ nhiều");
        assert!(v["y"][0].get("nguon").is_none());
        // xuống dòng thật nằm trong chuỗi, thừa một lớp ngoặc vuông
        #[derive(serde::Deserialize, Default)]
        #[serde(default)]
        struct K {
            #[serde(deserialize_with = "loi::mem::ds_chu")]
            cau: Vec<String>,
        }
        let k: K = doc_json("[{\"cau\": [\"một\nhai\", 3, {\"loi\": \"bốn\"}]}]").unwrap();
        assert_eq!(k.cau, ["một\nhai", "3", "bốn"]);
        let k: K = doc_json("{\"kich_ban\": {\"ten\": \"A\", \"cau\": \"một\\nhai\"}}").unwrap();
        assert_eq!(k.cau, ["một", "hai"]);
    }
}
