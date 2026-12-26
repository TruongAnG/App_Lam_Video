//! Nói chuyện với AI: hỏi, tìm trên mạng, nhìn ảnh, đọc kết quả JSON.
//! Mở trong claude.ai thì dùng Claude của trang. Mở bằng bản tải về thì hỏi qua máy chủ nhỏ của app
//! (thư mục `ung_dung`), nơi chọn AI cho từng câu: khoá của người dùng, AI miễn phí tự tìm được, hoặc AI trong máy.
use crate::js::*;
use js_sys::Array;
use leptos::prelude::*;
use serde::Deserialize;
use serde_json::{json, Value};
use std::cell::{Cell, RefCell};
use wasm_bindgen::{prelude::*, JsCast};

#[derive(Clone)]
enum Duong {
    Claude(js_sys::Function),
    May,
}
#[derive(Clone)]
struct Quyen {
    s: Duong,
    tim: bool,
    anh: bool,
}
/// Một AI miễn phí app đã tìm và thử
#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct ConAi {
    pub ten: String,
    pub noi: String,
    pub giay: f64,
    pub dat: bool,
    /// Điểm bài viết thử do các AI chấm chéo, 1 tới 10; 0 là chưa được chấm
    pub diem: f64,
    pub nghi: bool,
}
/// Phần tự tìm AI miễn phí: các con tìm được, đang tìm tới đâu
#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct MienPhi {
    pub ds: Vec<ConAi>,
    pub dang: bool,
    pub da: u32,
    pub tong: u32,
    /// Thử xong rồi, các con đang chấm bài cho nhau
    pub cham: bool,
}
/// AI trong máy: `tt` là chua, tai, kiem, co hoặc loi
#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct TrongMay {
    pub tt: String,
    pub da: f64,
    pub tong: f64,
    pub toc: f64,
    pub loi: String,
    pub ram: f64,
    pub nhan: u32,
    pub duoc: bool,
}
/// Bản tải về đang có những AI nào
#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct Noi {
    app: String,
    pub gemini: bool,
    pub groq: bool,
    pub openrouter: bool,
    pub mau_gemini: String,
    pub mau_groq: String,
    /// hãng vừa báo khoá không dùng được nữa
    pub khoa_hong: Option<String>,
    /// AI sẽ trả lời câu tới; trống là chưa có AI nào
    pub dang: String,
    anh: bool,
    pub mien_phi: MienPhi,
    pub trong_may: TrongMay,
    pub chi_may: bool,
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
    static NOI: RefCell<Option<RwSignal<Option<Noi>>>> = const { RefCell::new(None) };
    static BAN: RefCell<Option<RwSignal<u32>>> = const { RefCell::new(None) };
    /// số câu đang hỏi qua máy chủ của bản tải về
    static DANG: Cell<u32> = const { Cell::new(0) };
    static THEO: Cell<bool> = const { Cell::new(false) };
    /// AI vừa trả lời xong
    static VUA: RefCell<String> = const { RefCell::new(String::new()) };
}
/// Tên AI vừa trả lời; rỗng khi dùng Claude của trang
pub fn vua_tra_loi() -> String {
    VUA.with(|v| v.borrow().clone())
}
pub fn dat_tin(t: RwSignal<CoAi>, n: RwSignal<Option<Noi>>) {
    TT.with(|x| *x.borrow_mut() = Some(t));
    NOI.with(|x| *x.borrow_mut() = Some(n));
    BAN.with(|x| *x.borrow_mut() = Some(RwSignal::new(0)));
}
/// Bản tải về: AI đã nối. Mở ở chỗ khác thì là `None`
pub fn noi() -> Option<Noi> {
    NOI.with(|t| *t.borrow()).and_then(|t| t.get())
}
fn noi_im() -> Option<Noi> {
    NOI.with(|t| *t.borrow()).and_then(|t| t.get_untracked())
}
pub fn ban_tai_ve() -> bool {
    noi_im().is_some()
}
/// Tên AI đang dùng, để nói cho đúng trong lời báo
pub fn ten() -> String {
    match noi_im() {
        None => "Claude".into(),
        Some(n) if n.dang.is_empty() => "AI".into(),
        Some(n) => n.dang,
    }
}
/// Muốn dùng phần AI thì phải làm gì
pub fn can_gi() -> &'static str {
    if ban_tai_ve() {
        "cần có AI trước"
    } else {
        "cần mở app trong claude.ai"
    }
}
/// Có câu hỏi nào đang phải chờ AI rảnh không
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
    if let Some(s) = xin("sample").await {
        let g = goi_cho(&s, "limits", &[]).await.unwrap_or(JsValue::UNDEFINED);
        let co = |k: &str| lay(&g, k).is_truthy();
        let (tim, anh) = (co("webSearch"), co("images"));
        return dat(s.dyn_into().ok().map(|f| Quyen { s: Duong::Claude(f), tim, anh }));
    }
    if lay(&cua_so(), "claude").is_object() {
        return dat(None);
    }
    match tai_chu("may/tinh_trang").await.ok().and_then(|t| serde_json::from_str::<Noi>(&t).ok()) {
        Some(n) if n.app == "xuong-video" => {
            dat_noi(n);
            // còn đường này là máy chủ biết cửa sổ còn mở; đóng cửa sổ thì app tự tắt
            if let Ok(f) = lay(&js_sys::global(), "EventSource").dyn_into::<js_sys::Function>() {
                if let Ok(e) = js_sys::Reflect::construct(&f, &Array::of1(&"may/song".into())) {
                    std::mem::forget(e);
                }
            }
        }
        _ => dat(None),
    }
}
fn dat(q: Option<Quyen>) {
    let c = q.as_ref().map_or(CoAi::Khong, |q| CoAi::Co { tim: q.tim, anh: q.anh });
    Q.with(|x| *x.borrow_mut() = q);
    if let Some(t) = TT.with(|t| *t.borrow()) {
        t.set(c)
    }
}
fn dat_noi(n: Noi) {
    if noi_im().as_ref() == Some(&n) {
        return;
    }
    dat((!n.dang.is_empty()).then_some(Quyen { s: Duong::May, tim: true, anh: n.anh }));
    // lần đầu mở app, đang đi tìm AI thì chưa vội nói là không có
    if let (true, true, Some(t)) = (n.dang.is_empty(), n.mien_phi.dang, TT.with(|t| *t.borrow())) {
        t.set(CoAi::ChuaRo);
    }
    if let Some(t) = NOI.with(|t| *t.borrow()) {
        t.set(Some(n))
    }
    theo_doi();
}
async fn lam_moi() -> bool {
    let n = tai_chu("may/tinh_trang").await.ok().and_then(|t| serde_json::from_str::<Noi>(&t).ok());
    let co = n.is_some();
    if let Some(n) = n {
        dat_noi(n);
    }
    co
}
/// Đang tìm AI hoặc đang tải AI thì cứ một giây xem lại một lần
fn theo_doi() {
    let ban = || noi_im().is_some_and(|n| n.mien_phi.dang || matches!(n.trong_may.tt.as_str(), "tai" | "kiem"));
    if !ban() || THEO.replace(true) {
        return;
    }
    wasm_bindgen_futures::spawn_local(async move {
        while ban() {
            cho(1000).await;
            if !lam_moi().await {
                break;
            }
        }
        THEO.set(false);
    });
}

// ---------- máy chủ nhỏ của bản tải về ----------
async fn goi_may(viec: &str, than: &Value, huy: Option<&JsValue>) -> Result<Value, LoiAi> {
    let tc = vat(&[
        ("method", "POST".into()),
        ("headers", vat(&[("content-type", "application/json".into())]).into()),
        ("body", than.to_string().into()),
    ]);
    if let Some(t) = huy {
        let _ = js_sys::Reflect::set(&tc, &"signal".into(), t);
    }
    let tat = |e: JsValue| {
        if chuoi(&e, "name") == "AbortError" {
            LoiAi::moi("aborted", "Đã dừng")
        } else {
            LoiAi::moi("tat", "Phần chạy nền của app đã tắt. Đóng cửa sổ này rồi mở lại app giúp mình")
        }
    };
    let r = goi_cho(&cua_so(), "fetch", &[format!("may/{viec}").into(), tc.into()]).await.map_err(tat)?;
    let t = goi_cho(&r, "text", &[]).await.map_err(tat)?.as_string().unwrap_or_default();
    let v: Value = serde_json::from_str(&t).map_err(|_| LoiAi::moi("khac", "App trả lời không đúng khuôn"))?;
    match v.get("loi") {
        None => Ok(v),
        Some(l) => {
            let c = |k: &str| l[k].as_str().unwrap_or("");
            Err(loi_tu(c("ma"), l["het_luot"] == true, l["cho"].as_f64().unwrap_or(0.0), c("chu")))
        }
    }
}
/// Nối một hãng AI bằng khoá của người dùng; khoá rỗng là bỏ nối
pub async fn noi_khoa(hang: &str, khoa: &str) -> Result<(), String> {
    sai("noi", json!({ "hang": hang, "khoa": khoa })).await
}
/// Sai máy chủ làm một việc về AI rồi cập nhật lại tình trạng
async fn sai(viec: &str, v: Value) -> Result<(), String> {
    let v = goi_may(viec, &v, None).await.map_err(|e| e.chu)?;
    dat_noi(serde_json::from_value(v).map_err(|e| e.to_string())?);
    Ok(())
}
/// Đi tìm lại các AI miễn phí
pub async fn tim_ai() -> Result<(), String> {
    sai("tim_ai", json!({})).await
}
/// Tìm lại rồi chờ tới khi thử xong hết. `nghe` nhận số con đã thử và tổng số.
pub async fn tim_ai_xong(nghe: impl Fn(&MienPhi)) -> Result<MienPhi, String> {
    tim_ai().await?;
    loop {
        let m = noi_im().map(|n| n.mien_phi).unwrap_or_default();
        if !m.dang {
            return Ok(m);
        }
        nghe(&m);
        cho(500).await;
    }
}
/// AI trong máy: `lam` là tai, dung hoặc xoa
pub async fn ai_trong_may(lam: &str) -> Result<(), String> {
    sai("ai_trong_may", json!({ "lam": lam })).await
}
pub async fn chi_may(co: bool) -> Result<(), String> {
    sai("chi_may", json!({ "co": co })).await
}
/// Mở link bằng trình duyệt quen dùng, nơi người dùng đã đăng nhập sẵn
pub async fn mo_link(link: &str) {
    if !goi_may("mo_link", &json!({ "link": link }), None).await.is_ok_and(|v| v["xong"] == true) {
        let _ = goi(&cua_so(), "open", &[link.into(), "_blank".into(), "noopener".into()]);
    }
}
/// Một trang đọc được từ link người dùng đưa
#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct Trang {
    pub ten: String,
    pub link: String,
    pub chu: String,
}
/// Các link nằm trong một đoạn chữ, bỏ dấu câu dính ở cuối
fn link_trong(s: &str) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    for t in s.split(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '"' | '«' | '»' | '“' | '”')) {
        let Some(i) = t.find("https://").or_else(|| t.find("http://")) else { continue };
        let mut l = t[i..].trim_end_matches(['.', ',', ';', ':', '!', '?', '\'', '…', ']', '}']);
        // chỉ bỏ dấu đóng ngoặc khi nó không thuộc về link
        while l.ends_with(')') && l.matches(')').count() > l.matches('(').count() {
            l = &l[..l.len() - 1];
        }
        if l.len() > 10 && !v.iter().any(|x| x == l) {
            v.push(l.into());
        }
    }
    v.truncate(5);
    v
}
/// Bản tải về đọc được các link trong lời của người dùng. Trả về các trang, và các link không đọc được kèm lý do.
pub async fn doc_link(s: &str, huy: &Huy) -> (Vec<Trang>, Vec<String>) {
    let ds = if ban_tai_ve() { link_trong(s) } else { vec![] };
    let tin = &huy.tin();
    let kq = futures_util::future::join_all(ds.iter().map(|l| async move {
        let v = goi_may("doc_link", &json!({ "link": l }), Some(tin)).await.map_err(|e| format!("{l}: {}", e.chu))?;
        serde_json::from_value::<Trang>(v).map_err(|e| e.to_string())
    }))
    .await;
    let (mut trang, mut hong) = (vec![], vec![]);
    for r in kq {
        match r {
            Ok(t) => trang.push(t),
            Err(e) => hong.push(e),
        }
    }
    (trang, hong)
}
/// Ghép các trang thành một khối tư liệu, chia đều chỗ cho từng trang
pub fn ghep_trang(ds: &[Trang]) -> String {
    let n = 16_000 / ds.len().max(1);
    ds.iter()
        .map(|t| format!("\n\nNội dung trang «{}» ({}):\n{}", t.ten, t.link, t.chu.chars().take(n).collect::<String>()))
        .collect()
}
fn b64(b: &[u8]) -> String {
    const C: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::with_capacity(b.len().div_ceil(3) * 4);
    for k in b.chunks(3) {
        let n = (k[0] as u32) << 16 | (*k.get(1).unwrap_or(&0) as u32) << 8 | *k.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            o.push(if i <= k.len() { C[(n >> (18 - 6 * i)) as usize & 63] as char } else { '=' });
        }
    }
    o
}
async fn hoi_may(h: &Hoi, lan: u32, nghe: Option<&JsValue>) -> Result<Dap, LoiAi> {
    struct Bot;
    impl Drop for Bot {
        fn drop(&mut self) {
            DANG.with(|d| d.set(d.get() - 1));
        }
    }
    // trình duyệt chỉ mở vài đường nối một lúc, và gói miễn phí cũng không cho hỏi dồn
    while DANG.with(|d| d.get()) >= 3 {
        cho(120).await;
        if h.dung() {
            return Err(LoiAi::moi("aborted", "Đã dừng"));
        }
    }
    DANG.with(|d| d.set(d.get() + 1));
    let _bot = Bot;
    let mut anh = vec![];
    for a in &h.anh {
        let m = doi(a.array_buffer().into()).await.map_err(|e| LoiAi::moi("khac", &loi_js(e)))?;
        anh.push(json!([a.type_(), b64(&js_sys::Uint8Array::new(&m).to_vec())]));
    }
    let so = (js_sys::Math::random() * 9e15) as u64;
    let v = json!({ "loi": h.loi, "anh": anh, "kho": h.kho, "tim": h.tim, "moi": h.moi, "soat": h.soat, "nhe": h.nhe, "so": so, "lan": lan });
    let goi_ = goi_may("hoi", &v, h.huy.as_ref());
    // AI trong máy viết chậm hơn, nên vừa chờ vừa xem nó viết tới đâu
    let theo = async {
        let f = nghe.and_then(|n| n.dyn_ref::<js_sys::Function>()).filter(|_| !h.nhe.is_empty());
        loop {
            cho(800).await;
            let Some(f) = f else { continue };
            if let Ok(v) = goi_may("viet", &json!({ "so": so }), None).await {
                if let Some(t) = v["chu"].as_str().filter(|t| !t.is_empty()) {
                    let _ = f.call1(&JsValue::NULL, &vat(&[("text", t.into())]));
                }
            }
        }
    };
    futures_util::pin_mut!(goi_, theo);
    let v = match futures_util::future::select(goi_, theo).await {
        futures_util::future::Either::Left((v, _)) => v,
        futures_util::future::Either::Right((dung, _)) => dung,
    };
    // con nào vừa hết lượt thì nút AI ở góc trên phải đổi tên theo
    wasm_bindgen_futures::spawn_local(async {
        lam_moi().await;
    });
    let v = v?;
    let nguon: Vec<(String, String)> = serde_json::from_value(v["nguon"].clone()).unwrap_or_default();
    VUA.with(|x| *x.borrow_mut() = v["ai"].as_str().unwrap_or("").into());
    Ok(Dap { chu: v["chu"].as_str().unwrap_or("").into(), nguon, cut: v["cut"] == true, may: v["may"] == true })
}

#[derive(Default)]
pub struct Hoi {
    pub loi: Vec<(bool, String)>,
    pub kho: bool,
    pub tim: bool,
    /// chỉ tìm chuyện trong 30 ngày qua
    pub moi: bool,
    /// soát lại việc của AI khác, nên hỏi một hãng khác nếu có
    pub soat: bool,
    pub anh: Vec<web_sys::Blob>,
    /// bản ngắn cho AI trong máy: (dan, nguoi hoặc ai; lời). Trống là việc này nó làm không nổi
    pub nhe: Vec<(&'static str, String)>,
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
    pub fn nhe(mut self, s: impl Into<String>) -> Hoi {
        self.nhe = vec![("nguoi", s.into())];
        self
    }
    pub fn tim(mut self, t: bool) -> Hoi {
        self.tim = t;
        self
    }
    fn dung(&self) -> bool {
        self.huy.as_ref().is_some_and(|t| lay(t, "aborted").is_truthy())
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
    /// AI trong máy trả lời, theo khuôn của bản ngắn
    pub may: bool,
}
#[derive(Clone, Default, Debug)]
pub struct LoiAi {
    pub ma: String,
    pub chu: String,
    /// hết lượt hẳn, chờ vài giây cũng không được
    het_luot: bool,
    /// hãng bảo chờ bao nhiêu giây
    cho: f64,
}
impl LoiAi {
    pub fn moi(ma: &str, chu: &str) -> LoiAi {
        LoiAi { ma: ma.into(), chu: chu.into(), ..Default::default() }
    }
    pub fn huy(&self) -> bool {
        self.ma == "aborted"
    }
    /// Lúc này chỉ còn AI trong máy, mà việc này nó làm không nổi
    pub fn chi_may(&self) -> bool {
        self.ma == "chi_co_may"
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
    if matches!(ma.as_str(), "cancelled" | "aborted") || chuoi(&e, "name") == "AbortError" {
        return LoiAi::moi("aborted", "Đã dừng");
    }
    loi_tu(&ma, chuoi(&e, "reason") == "usage_limit", 0.0, &loi_js(e))
}
/// Đổi mã lỗi thành một câu dễ hiểu. `goc` là lời báo gốc, hoặc tên hãng AI vừa báo lỗi.
fn loi_tu(ma: &str, het_luot: bool, cho: f64, goc: &str) -> LoiAi {
    let ten = ten();
    let chu = match ma {
        "not_granted" => "Bạn chưa cho phép app dùng Claude. Tải lại trang, bấm lại rồi chọn cho phép".into(),
        "rate_limited" if het_luot && ban_tai_ve() => "Các AI trên mạng đều đã hết lượt miễn phí. Đợi chừng một tiếng, hoặc bấm nút AI ở góc trên để tải AI về máy, dùng không giới hạn. Phần đã xong vẫn giữ nguyên".into(),
        "rate_limited" if ban_tai_ve() => "Các AI miễn phí đang bận. Đợi một lát rồi bấm lại, phần đã xong vẫn giữ nguyên".into(),
        "rate_limited" if het_luot => format!("Bạn đã dùng hết lượt {ten} lúc này. Đợi có lượt mới rồi bấm lại, phần đã xong vẫn giữ nguyên"),
        "rate_limited" => format!("{ten} đang bận vì hỏi dồn dập. Đợi một lát rồi bấm lại, phần đã xong vẫn giữ nguyên"),
        "session_expired" => "Phiên đăng nhập claude.ai đã hết. Đăng nhập lại rồi bấm lại".into(),
        "sampling_disabled" | "not_declared" | "capability_disabled" | "capability_removed" => {
            "Tài khoản này chưa dùng được phần AI ở đây. Các phần khác của app vẫn chạy".into()
        }
        "noi_ro" => goc.into(),
        "khoa_sai" => format!("Khoá {goc} này không dùng được. Lấy khoá khác, bấm nút AI ở góc trên rồi dán lại"),
        "khoa_chua_dung_duoc" => format!("Google chưa cho khoá này dùng ({})", goc.chars().take(140).collect::<String>()),
        "chua_noi" if goc == "chi_may" => "Bạn đang chọn chỉ dùng AI trong máy, mà AI đó chưa tải về. Bấm nút AI ở góc trên để tải".into(),
        "chua_noi" => "Chưa có AI nào dùng được. Bấm nút AI ở góc trên để tìm lại".into(),
        "chi_co_may" if goc == "anh" => "Lúc này chỉ còn AI trong máy, mà nó không xem được ảnh. Đợi AI trên mạng có lượt rồi thử lại".into(),
        "chi_co_may" => "Lúc này chỉ còn AI trong máy, mà việc này nó làm chưa nổi. Đợi AI trên mạng có lượt rồi thử lại".into(),
        "mat_mang" => "Không ra được mạng. Xem lại mạng rồi bấm lại, phần đã xong vẫn giữ nguyên".into(),
        "prompt_too_large" => "Tư liệu dài quá. Bớt chữ rồi bấm lại".into(),
        "image_rejected" if ban_tai_ve() => "Groq không xem được ảnh. Nối thêm Gemini để gửi ảnh".into(),
        "image_rejected" | "images_unavailable" => "AI không đọc được ảnh này. Dùng ảnh JPG hoặc PNG khác rồi thử lại".into(),
        "refused" => "AI không nhận làm nội dung này. Sửa lại lời yêu cầu rồi thử lại".into(),
        "empty_completion" => "AI chưa viết được gì. Nói ngắn hoặc rõ hơn rồi bấm lại".into(),
        "upstream_error" => "Đường tới AI bị ngắt giữa chừng. Bấm lại giúp mình, phần đã xong vẫn giữ nguyên".into(),
        _ => format!("AI chưa trả lời được ({})", goc.chars().take(140).collect::<String>()),
    };
    LoiAi { ma: ma.into(), chu, het_luot, cho }
}
async fn hoi_claude(f: &js_sys::Function, q: &Quyen, h: &Hoi, nghe: Option<&JsValue>) -> Result<Dap, LoiAi> {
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
    if let Some(n) = nghe {
        dat("onText", n.clone());
    }
    let r = doi(f.call2(&JsValue::NULL, &vao, &tc).map_err(doi_loi)?).await.map_err(doi_loi)?;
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
/// Hỏi một lần. `dan` nhận toàn bộ phần chữ đã có mỗi khi có thêm.
pub async fn hoi(h: Hoi, dan: Option<Box<dyn FnMut(String)>>) -> Result<Dap, LoiAi> {
    let q = Q.with(|q| q.borrow().clone()).ok_or_else(|| LoiAi::moi("khong_co", &format!("Phần AI {}", can_gi())))?;
    let nghe = dan.map(|mut d| {
        Closure::<dyn FnMut(JsValue)>::new(move |e: JsValue| {
            let t = chuoi(&e, "text");
            if !t.starts_with("Thinking") {
                d(t)
            }
        })
    });
    // AI bận hoặc đường truyền chập chờn thì chờ một lát rồi hỏi lại
    let mut lan = 0;
    loop {
        let r = match &q.s {
            Duong::Claude(f) => hoi_claude(f, &q, &h, nghe.as_ref().map(|n| n.as_ref())).await,
            Duong::May => hoi_may(&h, lan, nghe.as_ref().map(|n| n.as_ref())).await,
        };
        let e = match r {
            Ok(d) => return Ok(d),
            Err(e) => e,
        };
        let nghi = match (e.ma.as_str(), lan) {
            ("rate_limited", _) if e.het_luot => return Err(e),
            // hãng nói rõ phải chờ bao lâu thì chờ đúng chừng đó
            ("rate_limited", 0..=3) if e.cho > 0.0 => e.cho.clamp(1.0, 65.0) * 1000.0,
            ("rate_limited", 0) => 6_000.0,
            ("rate_limited", 1) => 20_000.0,
            ("upstream_error", 0) => 1_500.0,
            _ => return Err(e),
        };
        lan += 1;
        // cộng thêm chút ngẫu nhiên để các câu hỏi chạy cùng lúc không dồn lại một chỗ
        let them = (nghi * 0.5).min(5_000.0) * js_sys::Math::random();
        if !cho_ranh(nghi + them, &h.huy).await {
            return Err(LoiAi::moi("aborted", "Đã dừng"));
        }
    }
}
/// Câu trả lời đã đọc xong, kèm các nguồn
type Doc<T> = (T, Vec<(String, String)>);
/// Hỏi và đọc câu trả lời dạng JSON; hỏng thì nhờ sửa lại đúng một lần
pub async fn hoi_json<T: serde::de::DeserializeOwned>(
    h: Hoi,
    dan: Option<Box<dyn FnMut(String)>>,
) -> Result<Doc<T>, LoiAi> {
    hoi_hai(h, |s, _| doc_json(s).ok(), dan).await
}
/// Như trên, nhưng câu trả lời của AI trong máy viết theo khuôn ngắn thì đọc bằng `doc`
pub async fn hoi_hai<T: serde::de::DeserializeOwned>(
    h: Hoi,
    doc: impl Fn(&str, &[(String, String)]) -> Option<T>,
    dan: Option<Box<dyn FnMut(String)>>,
) -> Result<Doc<T>, LoiAi> {
    let (mut loi, nhe, huy) = (h.loi.clone(), h.nhe.clone(), h.huy.clone());
    let doc =
        |d: &Dap| if d.may { doc(&d.chu, &d.nguon).ok_or("sai khuôn".to_string()) } else { doc_json::<T>(&d.chu) };
    let d = hoi(h, dan).await?;
    let e = match doc(&d) {
        Ok(v) => return Ok((v, d.nguon)),
        Err(e) => e,
    };
    if !d.may {
        loi.push((false, d.chu.chars().take(60_000).collect()));
        loi.push((
            true,
            format!("JSON vừa rồi chưa đọc được ({e}). Trả lại toàn bộ, đúng một khối JSON hợp lệ, không thêm chữ nào khác."),
        ));
    }
    let d2 = hoi(Hoi { loi, nhe, huy, ..Default::default() }, None).await?;
    doc(&d2)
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
    #[test]
    fn link() {
        let v = link_trong("Xem https://a.vn/x?y=1, và (https://vi.wikipedia.org/wiki/Mèo_(thú)). «http://b.vn» https://a.vn/x?y=1 https://");
        assert_eq!(v, ["https://a.vn/x?y=1", "https://vi.wikipedia.org/wiki/Mèo_(thú)", "http://b.vn"]);
        assert!(link_trong("không có gì").is_empty());
    }
    #[test]
    fn doi_b64() {
        for (a, b) in [("", ""), ("M", "TQ=="), ("Ma", "TWE="), ("Man", "TWFu"), ("Mèo", "TcOobw==")] {
            assert_eq!(b64(a.as_bytes()), b);
        }
    }
}
