//! Xuất phim: thợ vẽ từng khung, trình duyệt nén H.264, tiếng nén AAC và đóng gói MP4 bằng Rust.
use crate::{doi::nhan, js::*, may::May};
use js_sys::{Array, Function, Reflect, Uint32Array, Uint8Array};
use leptos::prelude::*;
use loi::{canh::*, kieu};
use std::{cell::RefCell, collections::VecDeque, rc::Rc};
use tieng::mp4::{dong_goi, HinhNen, KhungNen, TiengNen};
use wasm_bindgen::{prelude::*, JsCast};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Buoc {
    Giong,
    Tieng,
    Hinh,
    Goi,
    Xong,
}
#[derive(Clone, PartialEq, Debug)]
pub struct TienDo {
    pub buoc: Buoc,
    pub xong: f64,
    pub con: Option<f64>,
    pub loi: Option<String>,
    pub url: Option<String>,
    pub ten: String,
    pub mb: f64,
}
impl TienDo {
    fn moi() -> TienDo {
        TienDo { buoc: Buoc::Giong, xong: 0.0, con: None, loi: None, url: None, ten: String::new(), mb: 0.0 }
    }
}
thread_local! { static HUY: std::cell::Cell<u32> = const { std::cell::Cell::new(0) }; static PHIM: RefCell<Option<web_sys::Blob>> = const { RefCell::new(None) };
/// Dự án lúc xuất tệp gần nhất
static CUA: RefCell<Option<DuAn>> = const { RefCell::new(None) }; }
pub fn huy() {
    HUY.with(|h| h.set(h.get() + 1));
}
pub fn phim() -> Option<web_sys::Blob> {
    PHIM.with(|p| p.borrow().clone())
}

/// Bỏ tệp đã xuất nếu dự án từ lúc đó tới giờ đã khác
pub fn bo_neu_cu(da: &DuAn, td: RwSignal<Option<TienDo>>) {
    let xong = td.with_untracked(|t| t.as_ref().is_some_and(|t| t.buoc == Buoc::Xong || t.loi.is_some()));
    if !xong || CUA.with(|c| c.borrow().as_ref() == Some(da)) {
        return;
    }
    if let Some(u) = td.with_untracked(|t| t.as_ref().and_then(|t| t.url.clone())) {
        let _ = web_sys::Url::revoke_object_url(&u);
    }
    PHIM.with(|p| *p.borrow_mut() = None);
    td.set(None);
}
/// Tên tệp không dấu, gọn
pub fn ten_tep(ten: &str) -> String {
    let t: String = loi::chu::bo_dau(ten).chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect();
    let t = t.split('-').filter(|x| !x.is_empty()).take(8).collect::<Vec<_>>().join("-");
    if t.is_empty() {
        "video".into()
    } else {
        t
    }
}
fn moi_js(ten: &str, vao: &[JsValue]) -> Result<JsValue, String> {
    let f: Function = lay(&js_sys::global(), ten).dyn_into().map_err(|_| {
        "Trình duyệt này chưa nén được video. Hãy mở bằng Chrome, Edge, Cốc Cốc hoặc Safari bản mới".to_string()
    })?;
    let a = Array::new();
    for v in vao {
        a.push(v);
    }
    Reflect::construct(&f, &a).map_err(loi_js)
}
/// Tìm cấu hình H.264 mà máy này nén được. `mem` là chỉ nhận bộ nén chạy bằng phần mềm.
async fn cau_hinh(w: i32, h: i32, nhip: f64, mem: bool) -> Result<js_sys::Object, String> {
    let ve: JsValue = lay(&js_sys::global(), "VideoEncoder");
    if ve.is_undefined() {
        return Err("Trình duyệt này chưa nén được video. Hãy mở bằng Chrome, Edge, Cốc Cốc hoặc Safari bản mới".into());
    }
    let px = w as f64 * h as f64;
    let bit = (px * nhip * 0.13).clamp(2_500_000.0, 12_000_000.0).round();
    for ma in ["avc1.640028", "avc1.4d0028", "avc1.420028", "avc1.64002a", "avc1.42002a", "avc1.42e01f"] {
        for hw in ["no-preference", "prefer-software"].into_iter().skip(mem as usize) {
            let c = vat(&[
                ("codec", ma.into()),
                ("width", w.into()),
                ("height", h.into()),
                ("bitrate", bit.into()),
                ("framerate", nhip.into()),
                ("hardwareAcceleration", hw.into()),
                ("latencyMode", "quality".into()),
                ("avc", vat(&[("format", "avc".into())]).into()),
            ]);
            if let Ok(r) = goi_cho(&ve, "isConfigSupported", &[c.clone().into()]).await {
                if lay(&r, "supported").is_truthy() {
                    return Ok(c);
                }
            }
        }
    }
    Err("Máy này không có bộ nén H.264 cho cỡ hình này. Thử chọn bản 720p".into())
}
/// Vì sao phần nén hình không xong
enum Hong {
    /// bộ nén của máy trục trặc, đổi bộ nén khác thì có thể được
    BoNen(String),
    Khac(String),
}
impl From<String> for Hong {
    fn from(e: String) -> Hong {
        Hong::Khac(e)
    }
}
const DA_DUNG: &str = "đã dừng";

/// Nhịp khung của phim: kiểu vẽ chậm nhịp vẫn xuất 24 hoặc 30 hình một giây cho dễ đăng
pub fn nhip_phim(fps: f32) -> (u32, u32) {
    let f = fps.min(30.0).round().max(1.0) as u32;
    if 30 % f == 0 {
        (30, 30 / f)
    } else if 24 % f == 0 {
        (24, 24 / f)
    } else {
        (30, 1)
    }
}

impl May {
    /// Làm trọn một tệp MP4. `canh` là cạnh ngắn: 1080 hoặc 720.
    pub async fn xuat(self: &Rc<Self>, canh: i32, td: RwSignal<Option<TienDo>>) {
        let ma = HUY.with(|h| {
            h.set(h.get() + 1);
            h.get()
        });
        let song = move || HUY.with(|h| h.get()) == ma;
        let mut t = TienDo::moi();
        td.set(Some(t.clone()));
        self.dung();
        let r = self.xuat_(canh, td, &mut t, &song).await;
        if !song() {
            td.set(None);
            return;
        }
        match r {
            Ok(b) => {
                let url = web_sys::Url::create_object_url_with_blob(&b).ok();
                t.mb = b.size() / 1e6;
                PHIM.with(|p| *p.borrow_mut() = Some(b));
                CUA.with(|c| *c.borrow_mut() = Some(self.s.da.get_untracked()));
                t.url = url;
                t.buoc = Buoc::Xong;
                t.xong = 1.0;
            }
            Err(e) => t.loi = Some(e),
        }
        td.set(Some(t));
        for w in self.ve.borrow().iter() {
            drop(w.gui("bo", &[("o", "xuat".into())], &[]));
        }
    }
    async fn xuat_(
        self: &Rc<Self>,
        canh: i32,
        td: RwSignal<Option<TienDo>>,
        t: &mut TienDo,
        song: &dyn Fn() -> bool,
    ) -> Result<web_sys::Blob, String> {
        // 1. giọng
        let da = self.s.da.get_untracked();
        if da.canh.is_empty() {
            return Err("Chưa có cảnh nào".into());
        }
        t.ten = format!("{}.mp4", ten_tep(if da.ten.is_empty() { &da.canh[0].loi } else { &da.ten }));
        let thieu = self.chua_doc(&da);
        if !thieu.is_empty() {
            let n = thieu.len() as f64;
            let me = self.clone();
            let v = self.doc_canh(thieu);
            let mut v = Box::pin(v);
            loop {
                let c = Box::pin(cho(300));
                match futures_util::future::select(v, c).await {
                    futures_util::future::Either::Left((r, _)) => {
                        r?;
                        break;
                    }
                    futures_util::future::Either::Right((_, l)) => {
                        v = l;
                        if !song() {
                            return Err(DA_DUNG.into());
                        }
                        let da = me.s.da.get_untracked();
                        t.xong = 1.0 - me.chua_doc(&da).len() as f64 / n;
                        td.set(Some(t.clone()));
                    }
                }
            }
        }
        self.hen_dong_bo(0);
        let p = self.phien.get();
        for _ in 0..60 {
            cho(50).await;
            if self.phien.get() != p {
                break;
            }
        }
        if !song() {
            return Err(DA_DUNG.into());
        }
        // 2. tiếng
        t.buoc = Buoc::Tieng;
        t.xong = 0.0;
        td.set(Some(t.clone()));
        self.tron().await?;
        let a = self.tho_am()?.goi("aac", &[], &[]).await?;
        let goi_aac: Vec<Vec<u8>> = {
            let du = Uint8Array::new(&lay(&a, "du")).to_vec();
            let mut o = 0;
            Uint32Array::new(&lay(&a, "co"))
                .to_vec()
                .into_iter()
                .map(|n| {
                    let g = du[o..o + n as usize].to_vec();
                    o += n as usize;
                    g
                })
                .collect()
        };
        let so_mau = so(&a, "so_mau") as u64;
        // 3. hình
        let (da, moc) = (self.s.da.get_untracked(), self.s.moc.get_untracked());
        let (w, h) = da.co(canh);
        let (nhip, _) = nhip_phim(kieu::lay(&da.kieu).fps);
        let (avcc, mut kh) = match self.nen_hinh(&da, &moc, w, h, false, td, t, song).await {
            // bộ nén của card màn hình có khi nhận việc rồi hỏng giữa chừng: làm lại bằng bộ nén phần mềm
            Err(Hong::BoNen(_)) => self.nen_hinh(&da, &moc, w, h, true, td, t, song).await,
            r => r,
        }
        .map_err(|e| match e {
            Hong::BoNen(e) => format!("Bộ nén của máy dừng giữa chừng ({e}). Chọn bản HD rồi thử lại"),
            Hong::Khac(e) => e,
        })?;
        // 4. đóng gói
        t.buoc = Buoc::Goi;
        t.con = None;
        td.set(Some(t.clone()));
        kh.sort_by_key(|k| k.luc);
        let b = dong_goi(
            &HinhNen { w: w as u32, h: h as u32, nhip: nhip as f64, cau_hinh: &avcc, khung: &kh },
            Some(&TiengNen { hz: tieng::HZ, kenh: 2, so_mau, goi: &goi_aac }),
        );
        let p = web_sys::BlobPropertyBag::new();
        p.set_type("video/mp4");
        let v = Array::of1(&Uint8Array::from(&b[..]));
        web_sys::Blob::new_with_u8_array_sequence_and_options(&v, &p).map_err(loi_js)
    }
    /// Vẽ từng khung rồi nén H.264. Trả về phần mở đầu của bộ nén và các khung đã nén.
    #[allow(clippy::too_many_arguments)]
    async fn nen_hinh(
        self: &Rc<Self>,
        da: &DuAn,
        moc: &[Moc],
        w: i32,
        h: i32,
        mem: bool,
        td: RwSignal<Option<TienDo>>,
        t: &mut TienDo,
        song: &dyn Fn() -> bool,
    ) -> Result<(Vec<u8>, Vec<KhungNen>), Hong> {
        let (nhip, lap) = nhip_phim(kieu::lay(&da.kieu).fps);
        let dai = self.s.dai();
        let n = (dai * nhip as f64 / lap as f64).ceil() as usize;
        let ch = cau_hinh(w, h, nhip as f64, mem).await?;
        let khung: Rc<RefCell<Vec<KhungNen>>> = Default::default();
        let avcc: Rc<RefCell<Vec<u8>>> = Default::default();
        let hong: Rc<RefCell<Option<String>>> = Default::default();
        let (k2, a2) = (khung.clone(), avcc.clone());
        let nhan_goi = Closure::<dyn FnMut(JsValue, JsValue)>::new(move |c: JsValue, m: JsValue| {
            let b = Uint8Array::new_with_length(so(&c, "byteLength") as u32);
            let _ = goi(&c, "copyTo", &[b.clone().into()]);
            k2.borrow_mut().push(KhungNen {
                du_lieu: b.to_vec(),
                luc: so(&c, "timestamp") as i64,
                khoa: chuoi(&c, "type") == "key",
            });
            let d = lay(&lay(&m, "decoderConfig"), "description");
            if d.is_object() {
                let v = if d.is_instance_of::<js_sys::ArrayBuffer>() {
                    Uint8Array::new(&d)
                } else {
                    Uint8Array::new_with_byte_offset_and_length(
                        &lay(&d, "buffer"),
                        so(&d, "byteOffset") as u32,
                        so(&d, "byteLength") as u32,
                    )
                };
                *a2.borrow_mut() = v.to_vec();
            }
        });
        let h2 = hong.clone();
        let bao_hong = Closure::<dyn FnMut(JsValue)>::new(move |e: JsValue| {
            *h2.borrow_mut() = Some(loi_js(e));
        });
        let hong = || hong.borrow().clone();
        let enc = moi_js(
            "VideoEncoder",
            &[vat(&[("output", nhan_goi.as_ref().clone()), ("error", bao_hong.as_ref().clone())]).into()],
        )?;
        goi(&enc, "configure", &[ch.into()]).map_err(|e| Hong::BoNen(loi_js(e)))?;
        let (dj, mj) =
            (serde_json::to_string(da).unwrap_or_default(), serde_json::to_string(moc).unwrap_or_default());
        let tho: Vec<_> = self.ve.borrow().iter().filter(|w| !w.hong.get()).cloned().collect();
        if tho.is_empty() {
            return Err(Hong::Khac("Luồng vẽ đã dừng, hãy mở lại trang".into()));
        }
        for v in &tho {
            v.goi(
                "du_an",
                &[
                    ("du", dj.as_str().into()),
                    ("moc", mj.as_str().into()),
                    ("w", w.into()),
                    ("h", h.into()),
                    ("o", "xuat".into()),
                ],
                &[],
            )
            .await?;
        }
        let mau = vat(&[
            ("primaries", "bt709".into()),
            ("transfer", "bt709".into()),
            ("matrix", "bt709".into()),
            ("fullRange", false.into()),
        ]);
        t.buoc = Buoc::Hinh;
        t.xong = 0.0;
        td.set(Some(t.clone()));
        let q0 = gio();
        let mut cho_: VecDeque<_> = VecDeque::new();
        let mut xin = 0usize;
        let mut so_khung = 0u32;
        let us = |i: u32| (i as f64 * 1e6 / nhip as f64).round();
        for i in 0..n {
            while cho_.len() < tho.len() * 2 && xin < n {
                let g = (xin as f64 + 0.5) * lap as f64 / nhip as f64;
                cho_.push_back(tho[xin % tho.len()].gui(
                    "khung",
                    &[("o", "xuat".into()), ("t", g.min(dai - 0.001).into()), ("yuv", true.into())],
                    &[],
                ));
                xin += 1;
            }
            let r = nhan(cho_.pop_front().unwrap()).await?;
            if !song() {
                let _ = goi(&enc, "close", &[]);
                return Err(Hong::Khac(DA_DUNG.into()));
            }
            let du = lay(&r, "du");
            for _ in 0..lap {
                let vf = moi_js(
                    "VideoFrame",
                    &[
                        du.clone(),
                        vat(&[
                            ("format", "I420".into()),
                            ("codedWidth", w.into()),
                            ("codedHeight", h.into()),
                            ("timestamp", us(so_khung).into()),
                            ("duration", us(1).into()),
                            ("colorSpace", mau.clone().into()),
                        ])
                        .into(),
                    ],
                )?;
                let r = goi(
                    &enc,
                    "encode",
                    &[vf.clone(), vat(&[("keyFrame", (so_khung % (nhip * 2) == 0).into())]).into()],
                );
                let _ = goi(&vf, "close", &[]);
                if let Some(e) = hong() {
                    return Err(Hong::BoNen(e));
                }
                r.map_err(|e| Hong::BoNen(loi_js(e)))?;
                so_khung += 1;
            }
            let (cu, luc) = (khung.borrow().len(), gio());
            while so(&enc, "encodeQueueSize") > 10.0 {
                cho(4).await;
                if let Some(e) = hong() {
                    return Err(Hong::BoNen(e));
                }
                if khung.borrow().len() == cu && gio() - luc > 20_000.0 {
                    let _ = goi(&enc, "close", &[]);
                    return Err(Hong::BoNen("không thấy trả hình về".into()));
                }
                if !song() {
                    let _ = goi(&enc, "close", &[]);
                    return Err(Hong::Khac(DA_DUNG.into()));
                }
            }
            if i % 6 == 5 {
                t.xong = (i + 1) as f64 / n as f64;
                if i > 20 {
                    t.con = Some((gio() - q0) / 1000.0 / (i + 1) as f64 * (n - i - 1) as f64);
                }
                td.set(Some(t.clone()));
            }
        }
        goi_cho(&enc, "flush", &[]).await.map_err(|e| Hong::BoNen(hong().unwrap_or_else(|| loi_js(e))))?;
        let _ = goi(&enc, "close", &[]);
        let (avcc, khung) = (avcc.take(), khung.take());
        if avcc.is_empty() || khung.is_empty() {
            return Err(Hong::BoNen("không trả hình về".into()));
        }
        Ok((avcc, khung))
    }
}
