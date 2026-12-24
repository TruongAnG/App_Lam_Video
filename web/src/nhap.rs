//! Những thứ người dùng đưa vào: tệp chữ, ảnh, tệp giọng, thu âm.
use crate::{
    js::*,
    kho,
    may::{m, May},
};
use js_sys::{Array, Float32Array, Uint8Array};
use leptos::prelude::*;
use loi::{canh::*, loi_van};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{Blob, CanvasRenderingContext2d, File, HtmlCanvasElement};

fn ma(d: &str) -> String {
    format!("{d}{}{:03}", js_sys::Date::now() as u64, (js_sys::Math::random() * 1000.0) as u32)
}
/// Các tệp trong một ô chọn tệp hoặc vừa thả vào
pub fn ds_tep(v: &JsValue) -> Vec<File> {
    let n = so(v, "length") as u32;
    (0..n).filter_map(|i| js_sys::Reflect::get_u32(v, i).ok()?.dyn_into::<File>().ok()).collect()
}
async fn mang(f: &Blob) -> Result<Uint8Array, String> {
    doi(f.array_buffer().into()).await.map(|b| Uint8Array::new(&b)).map_err(loi_js)
}

/// Đọc tệp chữ. Tệp phụ đề .srt thì bỏ số thứ tự và mốc giờ.
pub async fn doc_chu(f: &File) -> Result<String, String> {
    if f.size() > 2_000_000.0 {
        return Err(format!("{} lớn quá, app chỉ nhận tệp chữ dưới 2 MB", f.name()));
    }
    let t = doi(f.text().into()).await.map_err(loi_js)?.as_string().unwrap_or_default();
    Ok(if f.name().to_lowercase().ends_with(".srt") || f.name().to_lowercase().ends_with(".vtt") {
        bo_moc_gio(&t)
    } else {
        t
    })
}
fn bo_moc_gio(t: &str) -> String {
    t.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.contains("-->") && !l.chars().all(|c| c.is_ascii_digit()) && *l != "WEBVTT")
        .collect::<Vec<_>>()
        .join("\n")
}

async fn khung_anh(f: &Blob, canh: f64) -> Result<(HtmlCanvasElement, u32, u32), String> {
    let g = goi_cho(&cua_so(), "createImageBitmap", &[f.clone().into()])
        .await
        .map_err(|_| "Không đọc được ảnh này. Bạn thử PNG, JPG hoặc WebP nhé".to_string())?;
    let (w, h) = (so(&g, "width"), so(&g, "height"));
    if w < 1.0 || h < 1.0 {
        return Err("Ảnh trống".into());
    }
    let k = (canh / w.max(h)).min(1.0);
    let (w, h) = (((w * k).round() as u32).max(1), ((h * k).round() as u32).max(1));
    let c: HtmlCanvasElement = giay().create_element("canvas").map_err(loi_js)?.unchecked_into();
    c.set_width(w);
    c.set_height(h);
    let x: CanvasRenderingContext2d = c.get_context("2d").map_err(loi_js)?.ok_or("không vẽ được")?.unchecked_into();
    let _ = js_sys::Reflect::set(&x, &"imageSmoothingQuality".into(), &"high".into());
    goi(&x, "drawImage", &[g.clone(), 0.0.into(), 0.0.into(), w.into(), h.into()]).map_err(loi_js)?;
    let _ = goi(&g, "close", &[]);
    Ok((c, w, h))
}
/// Thu nhỏ ảnh để gửi cho AI xem: (tệp jpeg, ảnh nhỏ dạng data url)
pub async fn anh_cho_ai(f: &Blob) -> Result<(Blob, String), String> {
    let (c, ..) = khung_anh(f, 1200.0).await?;
    let (gui, nhan) = futures_channel::oneshot::channel();
    let mut gui = Some(gui);
    let k = Closure::<dyn FnMut(JsValue)>::new(move |b: JsValue| {
        if let Some(g) = gui.take() {
            let _ = g.send(b);
        }
    });
    c.to_blob_with_type_and_encoder_options(k.as_ref().unchecked_ref(), "image/png", &JsValue::UNDEFINED)
        .map_err(loi_js)?;
    let b: Blob = nhan.await.map_err(|_| "ảnh hỏng".to_string())?.dyn_into().map_err(|_| "ảnh hỏng".to_string())?;
    let (n, ..) = khung_anh(f, 160.0).await?;
    Ok((b, n.to_data_url_with_type_and_encoder_options("image/jpeg", &0.75.into()).unwrap_or_default()))
}

impl May {
    /// Cất ảnh của người dùng trong trình duyệt và trả về hình riêng để đặt vào cảnh
    pub async fn them_anh(&self, f: &File) -> Result<HinhRieng, String> {
        let (c, w, h) = khung_anh(f, 1280.0).await?;
        let x: CanvasRenderingContext2d = c.get_context("2d").map_err(loi_js)?.ok_or("không vẽ được")?.unchecked_into();
        let d = x.get_image_data(0.0, 0.0, w as f64, h as f64).map_err(loi_js)?;
        let id = ma("a");
        kho::ghi(
            "anh",
            &id,
            &vat(&[("du", Uint8Array::from(&d.data()[..]).into()), ("w", w.into()), ("h", h.into())]).into(),
        )
        .await?;
        let ten = f.name().rsplit_once('.').map_or(f.name(), |x| x.0.to_string());
        Ok(HinhRieng { ma: id.clone(), ten: ten.chars().take(40).collect(), svg: String::new(), anh: id })
    }

    // ---------- giọng ----------
    /// Giải mã tệp tiếng: thử bộ giải mã Rust trước, tệp lạ (webm, opus) thì nhờ trình duyệt
    async fn song_tu(&self, b: &Uint8Array) -> Result<Float32Array, String> {
        let c = b.slice(0, b.length());
        let bb = c.buffer();
        if let Ok(r) = self.tho_am()?.goi("giai_ma", &[("du", c.into())], &[bb.into()]).await {
            return Ok(Float32Array::new(&lay(&r, "du")));
        }
        let ctx = self.ctx()?;
        let a = goi_cho(&ctx, "decodeAudioData", &[b.slice(0, b.length()).buffer().into()])
            .await
            .map_err(|_| "Không đọc được tệp tiếng này. Bạn thử mp3, wav hoặc m4a nhé".to_string())?;
        let x = Float32Array::new(&goi(&a, "getChannelData", &[0.into()]).map_err(loi_js)?);
        let hz = so(&a, "sampleRate") as u32;
        Ok(if hz == tieng::HZ { x } else { f32_mang(&tieng::giai_ma::doi_hz(&x.to_vec(), hz, tieng::HZ)) })
    }
    async fn cat_giong(&self, ten: &str, x: &Float32Array) -> Result<String, String> {
        let id = ma("g");
        let w = tieng::tron::wav(&[x.to_vec()], tieng::HZ);
        kho::ghi("am", &id, &vat(&[("ten", ten.into()), ("du", Uint8Array::from(&w[..]).into())]).into()).await?;
        Ok(id)
    }
    /// Dùng giọng người dùng đưa vào: một tệp cho cả video thì tự chia cho từng cảnh, nhiều tệp thì mỗi tệp một cảnh
    pub async fn nhap_giong(self: &Rc<Self>, ds: Vec<(String, Uint8Array)>) -> Result<String, String> {
        let da = self.s.da.get_untracked();
        let co: Vec<usize> = (0..da.canh.len()).filter(|i| !da.canh[*i].loi.trim().is_empty()).collect();
        if co.is_empty() {
            return Err("Video chưa có lời. Viết hoặc dán lời trước, app mới biết chia giọng cho cảnh nào".into());
        }
        let hz = tieng::HZ as f32;
        let mut am: Vec<(usize, String)> = vec![];
        if ds.len() > 1 {
            if ds.len() != co.len() {
                return Err(format!(
                    "Có {} tệp mà video có {} cảnh có lời. Đưa đúng {} tệp, hoặc gộp thành một tệp để app tự chia",
                    ds.len(),
                    co.len(),
                    co.len()
                ));
            }
            for (i, (ten, b)) in co.iter().zip(&ds) {
                let x = self.song_tu(b).await?;
                let id = self.cat_giong(ten, &x).await?;
                am.push((*i, format!("kho/{id}@0-{:.2}", x.length() as f32 / hz)));
            }
        } else {
            let (ten, b) = &ds[0];
            let x = self.song_tu(b).await?;
            let dai = x.length() as f32 / hz;
            if dai < 0.5 {
                return Err("Tệp này ngắn quá, không nghe thấy gì".into());
            }
            let nang: Vec<f32> = co
                .iter()
                .map(|i| {
                    loi_van::tach_tu(&da.canh[*i].loi).iter().map(|w| loi_van::nang(w, &da.ngu)).sum::<f32>().max(0.5)
                })
                .collect();
            let id = self.cat_giong(ten, &x).await?;
            let r = self
                .tho_am()?
                .goi(
                    "chia",
                    &[("du", x.into()), ("nang", serde_json::to_string(&nang).unwrap_or_default().into())],
                    &[],
                )
                .await?;
            let k: Vec<(f32, f32)> = serde_json::from_str(&chuoi(&r, "du")).unwrap_or_default();
            if k.len() != co.len() {
                return Err("App chưa chia được tệp này cho các cảnh".into());
            }
            for (i, (a, b)) in co.iter().zip(k) {
                am.push((*i, format!("kho/{id}@{a:.2}-{b:.2}")));
            }
        }
        self.nho();
        self.sua(|d| {
            for (i, a) in am {
                d.canh[i].am = a;
            }
        });
        let n = co.len();
        self.doc_canh(co).await?;
        Ok(format!("Đã đặt giọng của bạn vào {n} cảnh. Nghe thử, cảnh nào lệch thì kéo lại ở ngăn Từng cảnh"))
    }
    /// Một tệp giọng dành riêng cho một cảnh
    pub async fn giong_mot_canh(self: &Rc<Self>, i: usize, ten: &str, b: &Uint8Array) -> Result<(), String> {
        let x = self.song_tu(b).await?;
        let id = self.cat_giong(ten, &x).await?;
        let dai = x.length() as f32 / tieng::HZ as f32;
        self.nho();
        self.sua(|d| {
            if let Some(c) = d.canh.get_mut(i) {
                c.am = format!("kho/{id}@0-{dai:.2}");
            }
        });
        self.doc_canh(vec![i]).await
    }
    /// Bỏ giọng đưa vào, trở về giọng của app
    pub fn bo_giong_rieng(self: &Rc<Self>) {
        self.nho();
        self.sua(|d| {
            for c in &mut d.canh {
                if c.am.starts_with("kho/") {
                    c.am.clear();
                }
            }
        });
    }
}

// ---------- thu âm ----------
struct Thu {
    may: JsValue,
    luong: JsValue,
    phan: Array,
    xong: Option<futures_channel::oneshot::Receiver<()>>,
    _k: Vec<Closure<dyn FnMut(JsValue)>>,
}
thread_local! { static THU: RefCell<Option<Thu>> = const { RefCell::new(None) }; }
/// Bật micro và bắt đầu thu. Lần đầu trình duyệt sẽ hỏi quyền.
pub async fn bat_dau_thu() -> Result<(), String> {
    // lần đầu bấm Cho phép, claude.ai tải lại trang; nhớ lại để mở đúng chỗ này
    ghi_nho("xin_mic", &format!("{}|{}", js_sys::Date::now(), m().s.da.with_untracked(|d| d.ma.clone())));
    let md = cua_so().navigator().media_devices().map_err(|_| "Trình duyệt này không cho thu âm ở đây".to_string())?;
    let l = goi_cho(&md, "getUserMedia", &[vat(&[("audio", true.into())]).into()]).await.map_err(|e| match chuoi(&e, "name").as_str() {
        "NotAllowedError" if crate::ai::ban_tai_ve() => "Chưa dùng được micro. Bấm Bắt đầu thu lần nữa rồi chọn cho phép. Vẫn không được thì vào Cài đặt của Windows, mục Quyền riêng tư, bật micro cho ứng dụng".to_string(),
        "NotAllowedError" => "Chưa dùng được micro. Vừa bấm Cho phép xong thì bấm Bắt đầu thu lần nữa. Vẫn không được, hoặc đang mở trong app Claude trên điện thoại, thì thu bằng app ghi âm rồi bấm «Đưa tệp giọng vào»".to_string(),
        "NotFoundError" => "Máy này không có micro nào đang cắm".to_string(),
        _ => format!("Không bật được micro: {}", loi_js(e)),
    })?;
    let f: js_sys::Function = lay(&js_sys::global(), "MediaRecorder")
        .dyn_into()
        .map_err(|_| "Trình duyệt này không thu âm được".to_string())?;
    let may = js_sys::Reflect::construct(&f, &Array::of1(&l)).map_err(loi_js)?;
    let phan = Array::new();
    let p2 = phan.clone();
    let co = Closure::<dyn FnMut(JsValue)>::new(move |e: JsValue| {
        let d = lay(&e, "data");
        if so(&d, "size") > 0.0 {
            p2.push(&d);
        }
    });
    let (g, n) = futures_channel::oneshot::channel();
    let mut g = Some(g);
    let het = Closure::<dyn FnMut(JsValue)>::new(move |_| {
        if let Some(g) = g.take() {
            let _ = g.send(());
        }
    });
    let _ = js_sys::Reflect::set(&may, &"ondataavailable".into(), co.as_ref());
    let _ = js_sys::Reflect::set(&may, &"onstop".into(), het.as_ref());
    goi(&may, "start", &[250.into()]).map_err(loi_js)?;
    ghi_nho("xin_mic", "");
    THU.with(|t| *t.borrow_mut() = Some(Thu { may, luong: l, phan, xong: Some(n), _k: vec![co, het] }));
    Ok(())
}
/// Dừng thu; `giu` là lấy bản thu, không thì bỏ
pub async fn dung_thu(giu: bool) -> Option<Uint8Array> {
    let mut t = THU.with(|t| t.borrow_mut().take())?;
    let _ = goi(&t.may, "stop", &[]);
    if let Some(x) = t.xong.take() {
        let _ = futures_util::future::select(x, Box::pin(cho(3000))).await;
    }
    if let Ok(a) = goi(&t.luong, "getTracks", &[]) {
        for k in Array::from(&a).iter() {
            let _ = goi(&k, "stop", &[]);
        }
    }
    if !giu {
        return None;
    }
    let b = Blob::new_with_blob_sequence(&t.phan).ok()?;
    mang(&b).await.ok()
}
pub async fn doc_tep(f: &File) -> Result<(String, Uint8Array), String> {
    if f.size() > 200_000_000.0 {
        return Err(format!("{} lớn quá, app nhận tệp dưới 200 MB", f.name()));
    }
    Ok((f.name(), mang(f).await?))
}

#[cfg(test)]
mod thu {
    #[test]
    fn srt() {
        assert_eq!(
            super::bo_moc_gio(
                "1\n00:00:01,000 --> 00:00:03,000\nXin chào\n\n2\n00:00:03,000 --> 00:00:05,000\nTạm biệt\n"
            ),
            "Xin chào\nTạm biệt"
        );
    }
}
