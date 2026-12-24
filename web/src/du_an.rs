//! Lưu và mở lại dự án. Mở trong claude.ai thì lưu theo tài khoản (máy nào cũng thấy), ngoài ra lưu trong trình duyệt.
use crate::{ai::xin, js::*, kho, may::May};
use leptos::prelude::*;
use loi::canh::*;
use std::{cell::RefCell, collections::HashMap, rc::Rc};
use wasm_bindgen::{JsCast, JsValue};

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Muc {
    pub ma: String,
    pub ten: String,
    pub luc: f64,
    pub kieu: String,
    pub giay: f64,
    pub chuyen_muc: String,
    pub dinh_dang: String,
    pub hinh: String,
}
thread_local! {
    static DB: RefCell<Option<(JsValue, String)>> = const { RefCell::new(None) };
    static DANG: RefCell<(bool, bool)> = const { RefCell::new((false, false)) };
    /// Các khúc đã ghi lên kho lần gần nhất, để lần sau chỉ ghi khúc có đổi
    static KHUC_CU: RefCell<HashMap<String, Vec<String>>> = RefCell::new(HashMap::new());
}
/// Mã mới cho một dự án, xếp theo thời gian
pub fn ma_moi() -> String {
    format!("v{}{:03}", js_sys::Date::now() as u64, (js_sys::Math::random() * 1000.0) as u32)
}
/// Dự án của người dùng (khác với video mẫu của app)
pub fn cua_toi(ma: &str) -> bool {
    ma.starts_with('v')
}
/// Hỏi trang xem có kho theo tài khoản không
pub async fn mo_kho() -> bool {
    let (Some(db), Some(u)) = futures_util::future::join(xin("db"), xin("user")).await else { return false };
    let Some(id) = goi_cho(&u, "id", &[]).await.ok().and_then(|v| v.as_string()).filter(|s| !s.is_empty()) else {
        return false;
    };
    DB.with(|d| *d.borrow_mut() = Some((db, format!("data/users/{id}"))));
    true
}
fn db() -> Option<(JsValue, String)> {
    DB.with(|d| d.borrow().clone())
}
fn muc(ma: String, d: &JsValue) -> Muc {
    Muc {
        ma,
        ten: chuoi(d, "ten"),
        luc: so(d, "luc"),
        kieu: chuoi(d, "kieu"),
        giay: so(d, "giay"),
        chuyen_muc: chuoi(d, "chuyen_muc"),
        dinh_dang: chuoi(d, "dinh_dang"),
        hinh: chuoi(d, "hinh"),
    }
}

/// Kho của trang chỉ nhận 256 KB một mục. Mục chính giữ tên, giờ và ảnh bìa để mở danh sách cho nhanh;
/// ruột dự án cắt thành từng khúc nằm dưới `<mã>/phan/<số>`.
const KHUC: usize = 120_000;
/// Cắt chuỗi thành từng khúc không quá `n` byte, không chẻ đôi một chữ
fn cat(s: &str, n: usize) -> Vec<&str> {
    let mut v = vec![];
    let mut con = s;
    while con.len() > n {
        let mut i = n;
        while !con.is_char_boundary(i) {
            i -= 1;
        }
        let (a, b) = con.split_at(i);
        v.push(a);
        con = b;
    }
    v.push(con);
    v
}
fn tai_lieu(db: &JsValue, duong: String) -> Result<JsValue, JsValue> {
    goi(db, "doc", &[duong.into()])
}
/// Lời báo dễ hiểu cho lỗi của kho
fn loi_kho(e: JsValue) -> String {
    match chuoi(&e, "code").as_str() {
        "quota_exceeded" => "kho đã đầy, xoá bớt video cũ trong Video của tôi".into(),
        "revoked" | "not_granted" | "capability_disabled" | "capability_removed" => {
            "trang mất kết nối với kho, tải lại trang giúp mình".into()
        }
        "unavailable" | "resource_exhausted" => "kho đang bận, app sẽ lưu lại ở lần sửa sau".into(),
        _ => loi_js(e),
    }
}
/// Đọc một mục trong kho; kho bận thì thử lại đúng một lần
async fn lay_muc(db: &JsValue, duong: String) -> Result<Option<JsValue>, String> {
    let r = tai_lieu(db, duong).map_err(loi_js)?;
    let s = match goi_cho(&r, "get", &[]).await {
        Ok(s) => s,
        Err(e) if chuoi(&e, "code") == "unavailable" => {
            cho(900).await;
            goi_cho(&r, "get", &[]).await.map_err(loi_kho)?
        }
        Err(e) => return Err(loi_kho(e)),
    };
    if lay(&s, "exists").is_truthy() {
        return goi(&s, "data", &[]).map(Some).map_err(loi_js);
    }
    if lay(&lay(&s, "metadata"), "fromCache").is_truthy() {
        return Err("Kho video chưa trả lời, thử lại sau".into());
    }
    Ok(None)
}
async fn ghi_muc(db: &JsValue, duong: String, v: &JsValue) -> Result<(), JsValue> {
    let r = tai_lieu(db, duong)?;
    match goi_cho(&r, "set", std::slice::from_ref(v)).await {
        Err(e) if chuoi(&e, "code") == "unavailable" => {
            cho(900).await;
            goi_cho(&r, "set", std::slice::from_ref(v)).await.map(|_| ())
        }
        r => r.map(|_| ()),
    }
}
/// Ghi ruột trước, mục chính sau cùng: đứt giữa chừng thì danh sách vẫn trỏ vào bản cũ
async fn ghi_db(db: &JsValue, goc: &str, ma: &str, chinh: &js_sys::Object, du: &str) -> Result<(), JsValue> {
    let khuc = cat(du, KHUC);
    let cu = KHUC_CU.with(|k| k.borrow().get(ma).cloned()).unwrap_or_default();
    for (i, k) in khuc.iter().enumerate() {
        if cu.get(i).is_some_and(|c| c == k) {
            continue;
        }
        ghi_muc(db, format!("{goc}/{ma}/phan/{i}"), &vat(&[("chu", (*k).into())]).into()).await?;
    }
    let _ = js_sys::Reflect::set(chinh, &"phan".into(), &(khuc.len() as f64).into());
    ghi_muc(db, format!("{goc}/{ma}"), chinh.as_ref()).await?;
    for i in khuc.len()..cu.len() {
        if let Ok(r) = tai_lieu(db, format!("{goc}/{ma}/phan/{i}")) {
            let _ = goi_cho(&r, "delete", &[]).await;
        }
    }
    KHUC_CU.with(|k| k.borrow_mut().insert(ma.to_string(), khuc.iter().map(|k| k.to_string()).collect()));
    Ok(())
}
/// Mọi dự án đã lưu, mới nhất trước. Bản nháp còn nằm riêng trong trình duyệt này cũng hiện ra.
pub async fn ds() -> Result<Vec<Muc>, String> {
    let mut v: Vec<Muc> = vec![];
    if let Some((db, goc)) = db() {
        let c = goi(&db, "collection", &[goc.into()]).map_err(loi_js)?;
        let han = Box::pin(cho(10_000));
        let lay_ = Box::pin(goi_cho(&c, "get", &[]));
        let s = match futures_util::future::select(lay_, han).await {
            futures_util::future::Either::Left((r, _)) => r.map_err(loi_kho)?,
            _ => return Err("Kho video trả lời chậm, thử lại sau".into()),
        };
        if let Ok(a) = lay(&s, "docs").dyn_into::<js_sys::Array>() {
            for d in a.iter() {
                let ma = chuoi(&d, "id");
                if let Ok(x) = goi(&d, "data", &[]) {
                    if x.is_object() && cua_toi(&ma) {
                        v.push(muc(ma, &x));
                    }
                }
            }
        }
    }
    for k in kho::khoa("du_an").await {
        if v.iter().any(|m| m.ma == k) {
            continue;
        }
        if let Some(d) = kho::doc("du_an", &k).await {
            v.push(muc(k, &d));
        }
    }
    v.sort_by(|a, b| b.luc.total_cmp(&a.luc));
    Ok(v)
}
/// Video gần đây của một chuyên mục: (tên, định dạng)
pub async fn gan_day(chuyen_muc: &str) -> Vec<(String, String)> {
    let c = chuyen_muc.trim().to_lowercase();
    if c.is_empty() {
        return vec![];
    }
    let ten_dd = |m: &str| crate::du_lieu::dinh_dang(m).map_or("tự do", |d| d.ten).to_string();
    ds().await
        .unwrap_or_default()
        .into_iter()
        .filter(|m| m.chuyen_muc.trim().to_lowercase() == c)
        .map(|m| (m.ten, ten_dd(&m.dinh_dang)))
        .collect()
}
pub async fn doc(ma: &str) -> Result<DuAn, String> {
    let mut du = None;
    if let Some((db, goc)) = db() {
        if let Some(d) = lay_muc(&db, format!("{goc}/{ma}")).await? {
            let mut khuc = vec![];
            for i in 0..so(&d, "phan") as usize {
                let k = lay_muc(&db, format!("{goc}/{ma}/phan/{i}"))
                    .await?
                    .ok_or("Video này lưu chưa trọn, không mở được")?;
                khuc.push(chuoi(&k, "chu"));
            }
            du = Some(khuc.concat());
            KHUC_CU.with(|k| k.borrow_mut().insert(ma.to_string(), khuc));
        }
    }
    let du = match du {
        Some(d) => d,
        None => chuoi(&kho::doc("du_an", ma).await.ok_or("Không thấy video này nữa")?, "du"),
    };
    let mut da: DuAn = serde_json::from_str(&du).map_err(|e| format!("Tệp dự án hỏng: {e}"))?;
    da.ma = ma.into();
    Ok(da)
}
pub async fn xoa(ma: &str) -> Result<(), String> {
    if let Some((db, goc)) = db() {
        let n = lay_muc(&db, format!("{goc}/{ma}")).await?.map_or(0, |d| so(&d, "phan") as usize);
        let r = tai_lieu(&db, format!("{goc}/{ma}")).map_err(loi_js)?;
        goi_cho(&r, "delete", &[]).await.map_err(loi_kho)?;
        for i in 0..n {
            if let Ok(r) = tai_lieu(&db, format!("{goc}/{ma}/phan/{i}")) {
                let _ = goi_cho(&r, "delete", &[]).await;
            }
        }
        KHUC_CU.with(|k| k.borrow_mut().remove(ma));
    }
    kho::xoa("du_an", ma).await;
    Ok(())
}
/// Dự án mới lấy vẻ ngoài của video đang mở (kiểu hình, giọng, nhạc, khung) và đề bài vừa gõ.
/// Làm từ đầu thì ra một video mới, video cũ của người dùng vẫn nằm trong kho; làm lại từ giữa chừng thì ghi tiếp lên video đang làm.
pub fn moi_tu(goc: &DuAn, de: &De, tu_dau: bool) -> DuAn {
    let ngu = if de.ngu.is_empty() { goc.ngu.clone() } else { de.ngu.clone() };
    let giu = !tu_dau && cua_toi(&goc.ma);
    let doi_bo = (ngu == "zh") != (goc.ngu == "zh");
    DuAn {
        ma: if giu { goc.ma.clone() } else { ma_moi() },
        kieu: goc.kieu.clone(),
        khung: goc.khung.clone(),
        giong: if doi_bo { String::new() } else { goc.giong.clone() },
        toc_do: goc.toc_do,
        cao_do: goc.cao_do,
        nhac_to: goc.nhac_to,
        tieng_to: goc.tieng_to,
        phu_de: goc.phu_de,
        // chỉ mang theo nhân vật người dùng đã chọn cho video này; còn lại để người chọn hình tự đặt
        nhan_vat: de.nv.clone(),
        rieng: {
            let mut v = if giu {
                goc.rieng.clone()
            } else {
                goc.rieng.iter().filter(|r| cua_toi(&goc.ma) && r.anh.is_empty()).cloned().collect()
            };
            for a in &de.anh {
                if !v.iter().any(|x: &HinhRieng| x.ma == a.ma) {
                    v.push(a.clone());
                }
            }
            v
        },
        ngu,
        de: de.clone(),
        ..Default::default()
    }
}
impl May {
    /// Lưu dự án đang mở. Mỗi lúc chỉ một lần ghi; có sửa thêm thì ghi tiếp sau.
    pub async fn luu_du_an(self: &Rc<Self>) {
        if DANG.with(|d| {
            let mut d = d.borrow_mut();
            if d.0 {
                d.1 = true;
                true
            } else {
                d.0 = true;
                false
            }
        }) {
            return;
        }
        loop {
            DANG.with(|d| d.borrow_mut().1 = false);
            let da = self.s.da.get_untracked();
            if !cua_toi(&da.ma) || da.canh.is_empty() {
                break;
            }
            let ten =
                if da.ten.is_empty() { da.canh[0].loi.chars().take(60).collect::<String>() } else { da.ten.clone() };
            let du = serde_json::to_string(&da).unwrap_or_default();
            let o = vat(&[
                ("ten", ten.into()),
                ("luc", js_sys::Date::now().into()),
                ("kieu", da.kieu.as_str().into()),
                ("giay", self.s.dai().round().into()),
                ("chuyen_muc", da.de.chuyen_muc.trim().into()),
                ("dinh_dang", da.dinh_dang.as_str().into()),
                ("hinh", self.bia().unwrap_or_default().into()),
            ]);
            let mut loi = None;
            if let Some((db, goc)) = db() {
                if let Err(e) = ghi_db(&db, &goc, &da.ma, &o, &du).await {
                    loi = Some(loi_kho(e));
                }
            }
            let r = if loi.is_some() || db().is_none() {
                let _ = js_sys::Reflect::set(&o, &"du".into(), &du.into());
                kho::ghi("du_an", &da.ma, &o.into()).await
            } else {
                kho::xoa("du_an", &da.ma).await;
                Ok(())
            };
            match (r, loi) {
                (Ok(()), None) => {
                    if self.s.da.with_untracked(|d| *d == da) {
                        self.s.luu.set(true);
                    }
                }
                (Ok(()), Some(e)) => {
                    self.s.luu.set(true);
                    self.loi(format!("Chưa lưu được lên tài khoản: {e}. Bản này tạm nằm trong trình duyệt"));
                    break;
                }
                (Err(e), _) => {
                    self.loi(format!("Chưa lưu được dự án: {e}"));
                    break;
                }
            }
            if !DANG.with(|d| d.borrow().1) {
                break;
            }
            cho(1500).await;
        }
        DANG.with(|d| *d.borrow_mut() = (false, false));
    }
    /// Ảnh bìa nhỏ lấy từ cảnh đầu
    fn bia(&self) -> Option<String> {
        let t = self.thu.borrow();
        let a = &t.get(&0)?.1;
        let moi = || -> Option<web_sys::HtmlCanvasElement> { giay().create_element("canvas").ok()?.dyn_into().ok() };
        let (c, d) = (moi()?, moi()?);
        crate::may::dan(&c, a);
        let (w, h) = (a.width() as f64, a.height() as f64);
        let k = 150.0 / w.max(h);
        d.set_width((w * k) as u32);
        d.set_height((h * k) as u32);
        let g: web_sys::CanvasRenderingContext2d = d.get_context("2d").ok()??.dyn_into().ok()?;
        g.draw_image_with_html_canvas_element_and_dw_and_dh(&c, 0.0, 0.0, w * k, h * k).ok()?;
        d.to_data_url_with_type_and_encoder_options("image/jpeg", &0.7.into()).ok()
    }
}
/// Cho người dùng tải một tệp về máy. `Ok(false)` là họ bấm không tải.
pub async fn tai_ve(ten: &str, du: &web_sys::Blob) -> Result<bool, String> {
    if let Some(d) = xin("downloads").await {
        let o = vat(&[("filename", ten.into()), ("data", du.clone().into())]);
        let Err(e) = goi_cho(&d, "save", &[o.into()]).await else { return Ok(true) };
        return match chuoi(&e, "code").as_str() {
            "declined" | "cancelled" | "aborted" => Ok(false),
            "rate_limited" => Err("Đang có một hộp hỏi lưu khác. Trả lời hộp đó rồi bấm lại".into()),
            "too_large" => Err("Tệp nặng quá chỗ này không lưu được. Chọn cỡ nhỏ hơn rồi xuất lại".into()),
            "host_unavailable" | "unavailable" | "not_granted" | "capability_disabled" | "capability_removed" => {
                Err("Chỗ này không lưu tệp được. Mở app bằng trình duyệt trên máy tính rồi bấm lại".into())
            }
            _ => Err(loi_js(e)),
        };
    }
    if lay(&cua_so(), "claude").is_object() {
        return Err("Chỗ này không cho tải tệp về. Mở app trong claude.ai rồi thử lại".into());
    }
    let u = web_sys::Url::create_object_url_with_blob(du).map_err(loi_js)?;
    let a: web_sys::HtmlElement = giay().create_element("a").map_err(loi_js)?.unchecked_into();
    let _ = a.set_attribute("href", &u);
    let _ = a.set_attribute("download", ten);
    a.click();
    cho(2000).await;
    let _ = web_sys::Url::revoke_object_url(&u);
    Ok(true)
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn cat_khuc() {
        let s = "Xưởng video ".repeat(5000);
        let v = cat(&s, 1000);
        assert!(v.iter().all(|k| k.len() <= 1000) && v.len() > 50);
        assert_eq!(v.concat(), s);
        assert_eq!(cat("", 10), vec![""]);
    }
}
