//! Phần nói chuyện với AI dùng chung cho bản trên trang và bản cài trên máy: một câu hỏi, hỏi lại khi bận,
//! đọc câu trả lời dạng JSON, nhặt link trong lời của người dùng.
use crate::{
    ai::{ban_tai_ve, hoi_mot, ten, Huy},
    nen::*,
};
use futures_util::future::{select, Either};
use serde::Deserialize;
use serde_json::Value;
use std::{cell::RefCell, future::Future, rc::Rc};

/// Nơi nhận phần chữ AI đang viết dở
pub type Nghe = Rc<RefCell<dyn FnMut(String)>>;

/// Một AI miễn phí app đã tìm và thử
#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct ConAi {
    /// Mã để chọn con này, dạng «nơi/mã»
    pub ma: String,
    pub ten: String,
    pub noi: String,
    pub giay: f64,
    pub dat: bool,
    /// Lúc đi tìm nó đang đông khách nên chưa thử được
    pub chua_thu: bool,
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
/// Trạng thái phần AI: chưa biết, không có, có (tìm được trên mạng, xem được ảnh)
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CoAi {
    ChuaRo,
    Khong,
    Co { tim: bool, anh: bool },
}
thread_local! {
    static TT: RefCell<Option<RwSignal<CoAi>>> = const { RefCell::new(None) };
    /// số câu đang phải chờ AI rảnh
    static BAN: RefCell<Option<RwSignal<u32>>> = const { RefCell::new(None) };
}
/// Chỗ giao diện nhìn vào để biết phần AI có dùng được không
pub fn dat_tin(t: RwSignal<CoAi>) {
    TT.with(|x| *x.borrow_mut() = Some(t));
    BAN.with(|x| *x.borrow_mut() = Some(RwSignal::new(0)));
}
pub fn dat_co_ai(c: CoAi) {
    if let Some(t) = TT.with(|t| *t.borrow()) {
        t.set(c)
    }
}
pub fn co_ai() -> CoAi {
    TT.with(|t| t.borrow().map_or(CoAi::Khong, |t| t.get()))
}
fn co_ai_im() -> CoAi {
    TT.with(|t| t.borrow().map_or(CoAi::Khong, |t| t.get_untracked()))
}
/// Có câu hỏi nào đang phải chờ AI rảnh không
pub fn dang_cho() -> bool {
    BAN.with(|b| *b.borrow()).is_some_and(|b| b.get() > 0)
}
/// Chờ `ms` rồi mới hỏi lại; trả về false nếu người dùng bấm dừng
async fn cho_ranh(ms: f64, huy: &Option<Huy>) -> bool {
    let ban = BAN.with(|b| *b.borrow());
    let dem = |f: fn(&mut u32)| {
        if let Some(b) = ban {
            b.update(f)
        }
    };
    dem(|n| *n += 1);
    let het = bay_gio() + ms;
    let mut dung = false;
    while bay_gio() < het && !dung {
        cho(250).await;
        dung = huy.as_ref().is_some_and(Huy::da_dung);
    }
    dem(|n| *n = n.saturating_sub(1));
    !dung
}
/// Làm một việc hỏi AI nhưng chỉ chờ chừng đó giây. Quá giờ thì bỏ câu hỏi và trả về None; người dùng bấm dừng
/// thì câu hỏi cũng dừng theo.
pub async fn trong_han<T, F: Future<Output = T>>(ca: &Huy, giay: f64, viec: impl FnOnce(Huy) -> F) -> Option<T> {
    let rieng = Huy::moi();
    let mut viec = Box::pin(viec(rieng.clone()));
    let het = bay_gio() + giay * 1000.0;
    loop {
        match select(viec, Box::pin(cho(250))).await {
            Either::Left((r, _)) => return Some(r),
            Either::Right((_, con)) => viec = con,
        }
        if ca.da_dung() {
            rieng.dung();
        } else if bay_gio() > het {
            rieng.dung();
            return None;
        }
    }
}
/// Hai câu hỏi chạy cùng lúc, lấy câu trả lời dùng được đầu tiên
pub async fn ai_truoc<T, A, B>(a: A, b: B) -> Option<Result<T, LoiAi>>
where
    A: Future<Output = Option<Result<T, LoiAi>>>,
    B: Future<Output = Option<Result<T, LoiAi>>>,
{
    let (r, con) = match select(Box::pin(a), Box::pin(b)).await {
        Either::Left((r, con)) => (r, Either::Right(con)),
        Either::Right((r, con)) => (r, Either::Left(con)),
    };
    match r {
        Some(Ok(_)) => r,
        _ => con.await.or(r),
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
pub fn link_trong(s: &str) -> Vec<String> {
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
/// Ghép các trang thành một khối tư liệu, chia đều chỗ cho từng trang
pub fn ghep_trang(ds: &[Trang]) -> String {
    let n = 16_000 / ds.len().max(1);
    ds.iter()
        .map(|t| format!("\n\nNội dung trang «{}» ({}):\n{}", t.ten, t.link, t.chu.chars().take(n).collect::<String>()))
        .collect()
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
    pub anh: Vec<Anh>,
    /// bản ngắn cho AI trong máy: (dan, nguoi hoặc ai; lời). Trống là việc này nó làm không nổi
    pub nhe: Vec<(&'static str, String)>,
    pub huy: Option<Huy>,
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
    pub fn dung(&self) -> bool {
        self.huy.as_ref().is_some_and(Huy::da_dung)
    }
    pub fn huy(mut self, h: &Huy) -> Hoi {
        self.huy = Some(h.clone());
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
    pub het_luot: bool,
    /// hãng bảo chờ bao nhiêu giây
    pub cho: f64,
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

/// Đổi mã lỗi thành một câu dễ hiểu. `goc` là lời báo gốc, hoặc tên hãng AI vừa báo lỗi.
pub fn loi_tu(ma: &str, het_luot: bool, cho: f64, goc: &str) -> LoiAi {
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
/// Hỏi một lần. `dan` nhận toàn bộ phần chữ đã có mỗi khi có thêm.
pub async fn hoi(h: Hoi, dan: Option<Box<dyn FnMut(String)>>) -> Result<Dap, LoiAi> {
    let dan = dan.map(|mut d| -> Nghe { Rc::new(RefCell::new(move |t| d(t))) });
    // AI bận hoặc đường truyền chập chờn thì chờ một lát rồi hỏi lại
    let mut lan = 0;
    loop {
        let e = match hoi_mot(&h, lan, dan.clone()).await {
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
        let them = (nghi * 0.5).min(5_000.0) * ngau_nhien();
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
    let s = &nhay_svg(&bo_trich(s));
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
/// AI hay để nguyên dấu nháy kép trong các thẻ SVG nằm giữa một chuỗi JSON, làm hỏng cả khối. Đổi chúng thành nháy đơn.
fn nhay_svg(s: &str) -> String {
    const THE: [&str; 9] = ["svg", "g", "path", "circle", "ellipse", "rect", "polygon", "polyline", "line"];
    let mut o = String::with_capacity(s.len());
    let mut t = s;
    while let Some(i) = t.find('<') {
        o.push_str(&t[..i]);
        t = &t[i..];
        let ten = t[1..].split(|c: char| !c.is_ascii_alphabetic()).next().unwrap_or("");
        match t.find('>') {
            Some(j) if THE.contains(&ten) && !t[..j].contains(['{', '}', '[', ']']) => {
                o.push_str(&t[..=j].replace("\\\"", "'").replace('"', "'"));
                t = &t[j + 1..];
            }
            _ => {
                o.push('<');
                t = &t[1..];
            }
        }
    }
    o + t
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
#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn hai_cau_mot_luc() {
        use futures_util::{
            future::{pending, ready},
            FutureExt,
        };
        let loi = |m: &str| Err::<i32, _>(LoiAi::moi(m, ""));
        // cái nào xong trước mà dùng được thì lấy, không đợi cái kia
        assert!(matches!(ai_truoc(ready(Some(Ok(1))), pending()).now_or_never(), Some(Some(Ok(1)))));
        assert!(matches!(ai_truoc(pending(), ready(Some(Ok(2)))).now_or_never(), Some(Some(Ok(2)))));
        // cái xong trước bị hỏng hoặc quá giờ thì đợi cái còn lại
        assert!(matches!(ai_truoc(ready(Some(loi("a"))), ready(Some(Ok(3)))).now_or_never(), Some(Some(Ok(3)))));
        assert!(matches!(ai_truoc(ready(None), ready(Some(Ok(4)))).now_or_never(), Some(Some(Ok(4)))));
        assert!(ai_truoc(ready(Some(loi("a"))), pending()).now_or_never().is_none());
        // cả hai cùng hỏng thì giữ lại lời báo lỗi
        assert!(matches!(ai_truoc(ready(Some(loi("a"))), ready(None)).now_or_never(), Some(Some(Err(e))) if e.ma == "a"));
    }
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
        // nháy kép để nguyên trong SVG
        let v: Value = doc_json("{\"ve1\":\"<svg viewBox=\"0 0 100 100\"><g fill=\"#aabbcc\"><circle cx=\\\"5\\\" cy='6' r=\"4\"/></g></svg>\", \"b\":\"1 < 2\"}").unwrap();
        assert_eq!(v["ve1"], "<svg viewBox='0 0 100 100'><g fill='#aabbcc'><circle cx='5' cy='6' r='4'/></g></svg>");
        assert_eq!(v["b"], "1 < 2");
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
}
