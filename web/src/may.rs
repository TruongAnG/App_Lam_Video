//! Máy của xưởng: giữ dự án, giao việc cho các luồng nền, phát thử hình và tiếng.
pub use crate::sua::{Hop, The, S};
use crate::{doi::Nguoi, js::*, sua::co_han};
use js_sys::{Array, Float32Array, Uint8Array, Uint8ClampedArray};
use leptos::prelude::*;
use loi::{canh::*, kieu};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    rc::Rc,
};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::spawn_local;
use web_sys::{
    AudioBuffer, AudioBufferSourceNode, AudioContext, CanvasRenderingContext2d, HtmlCanvasElement, ImageData,
};

/// Lời đọc của một cảnh đã thành tiếng
pub struct Clip {
    pub du: Float32Array,
    pub dai: f32,
    pub tu: Vec<Tu>,
    pub mieng: Vec<f32>,
}
impl Clip {
    pub fn tu_js(r: &JsValue) -> Clip {
        Clip {
            du: Float32Array::new(&lay(r, "du")),
            dai: so(r, "dai") as f32,
            tu: serde_json::from_str(&chuoi(r, "tu")).unwrap_or_default(),
            mieng: serde_json::from_str(&chuoi(r, "mieng")).unwrap_or_default(),
        }
    }
}

pub struct May {
    pub s: S,
    pub mo_dun: JsValue,
    pub ve: RefCell<Vec<Rc<Nguoi>>>,
    am: RefCell<Option<Rc<Nguoi>>>,
    pub doc: RefCell<crate::doc_giong::Doc>,
    pub clip: RefCell<HashMap<String, Rc<Clip>>>,
    /// lần gửi dự án mới nhất cho thợ vẽ
    pub phien: Cell<u32>,
    pub hen: Cell<u32>,
    pub hen2: Cell<u32>,
    man: RefCell<Option<HtmlCanvasElement>>,
    ctx: RefCell<Option<AudioContext>>,
    nguon: RefCell<Option<AudioBufferSourceNode>>,
    nghe: RefCell<Option<AudioBufferSourceNode>>,
    dem: RefCell<Option<AudioBuffer>>,
    tron_ban: Cell<u32>,
    am_co: RefCell<HashSet<String>>,
    nhac: RefCell<HashMap<String, f64>>,
    nhac_ten: RefCell<Vec<(String, String)>>,
    pub tieng_ten: RefCell<Vec<(String, String)>>,
    luot: Cell<u32>,
    dang_ve: Cell<bool>,
    can_ve: Cell<bool>,
    pub thu: RefCell<HashMap<usize, (u32, ImageData)>>,
    phong_trung: Cell<bool>,
    pub lui: RefCell<(Vec<DuAn>, Vec<DuAn>)>,
    pub so_bao: Cell<u32>,
    pub rieng_co: RefCell<HashSet<String>>,
}
thread_local! { static M: RefCell<Option<Rc<May>>> = const { RefCell::new(None) }; }
pub fn m() -> Rc<May> {
    M.with(|m| m.borrow().clone().expect("máy chưa mở"))
}

/// Gọi `f` khi nguồn tiếng phát hết
fn khi_het(n: &web_sys::AudioBufferSourceNode, f: &js_sys::Function) {
    n.unchecked_ref::<web_sys::AudioScheduledSourceNode>().set_onended(Some(f));
}
fn tat_het(n: &web_sys::AudioBufferSourceNode) {
    n.unchecked_ref::<web_sys::AudioScheduledSourceNode>().set_onended(None);
}
pub fn bam(s: &str) -> u32 {
    loi::nhip::bam_chu(s)
}
/// Vẽ một khung điểm ảnh lên thẻ canvas
pub fn dan(cv: &HtmlCanvasElement, a: &ImageData) {
    if cv.width() != a.width() {
        cv.set_width(a.width());
    }
    if cv.height() != a.height() {
        cv.set_height(a.height());
    }
    if let Ok(Some(c)) = cv.get_context("2d") {
        let c: CanvasRenderingContext2d = c.unchecked_into();
        let _ = c.put_image_data(a, 0.0, 0.0);
    }
}
pub fn anh_tu(r: &JsValue) -> Option<ImageData> {
    let b = Uint8ClampedArray::new(&lay(r, "du"));
    ImageData::new_with_js_u8_clamped_array_and_sh(&b, so(r, "w") as u32, so(r, "h") as u32).ok()
}

impl May {
    pub fn mo(s: S) -> Rc<May> {
        let mo_dun = lay(&cua_so(), "mo_dun");
        let m = Rc::new(May {
            s,
            mo_dun,
            ve: Default::default(),
            am: Default::default(),
            doc: Default::default(),
            clip: Default::default(),
            phien: Cell::new(0),
            hen: Cell::new(0),
            hen2: Cell::new(0),
            man: Default::default(),
            ctx: Default::default(),
            nguon: Default::default(),
            nghe: Default::default(),
            dem: Default::default(),
            tron_ban: Cell::new(0),
            am_co: Default::default(),
            nhac: Default::default(),
            nhac_ten: Default::default(),
            tieng_ten: Default::default(),
            luot: Cell::new(0),
            dang_ve: Cell::new(false),
            can_ve: Cell::new(false),
            thu: Default::default(),
            phong_trung: Cell::new(false),
            lui: Default::default(),
            so_bao: Cell::new(0),
            rieng_co: Default::default(),
        });
        M.with(|o| *o.borrow_mut() = Some(m.clone()));
        m
    }
    // ---------- mở xưởng ----------
    /// Mở các luồng vẽ và nạp hình
    pub async fn khoi_dong(self: &Rc<Self>) -> Result<(), String> {
        let loi_cpu = cua_so().navigator().hardware_concurrency() as usize;
        let n = if loi_cpu <= 2 {
            1
        } else if loi_cpu <= 4 {
            2
        } else {
            3
        };
        for _ in 0..n {
            self.ve.borrow_mut().push(Nguoi::moi(&self.mo_dun)?);
        }
        let muc = tai_chu("hinh/muc_luc.json").await?;
        loi::hinh::nap_muc(&muc);
        for w in self.ve.borrow().iter() {
            drop(w.gui("muc", &[("du", muc.as_str().into())], &[]));
        }
        let ds = ["dau", "choi", "di", "an", "thu", "nguoi", "do", "mat", "co"];
        let tai: Vec<_> = ds
            .iter()
            .map(|g| {
                let g = g.to_string();
                async move { (g.clone(), tai_chu(&format!("hinh/{g}.json")).await) }
            })
            .collect();
        for (g, t) in futures_util::future::join_all(tai).await {
            let t = t?;
            loi::hinh::nap_goi(&g, &t);
            for w in self.ve.borrow().iter() {
                drop(w.gui("hinh", &[("goi", g.as_str().into()), ("du", t.as_str().into())], &[]));
            }
        }
        if let Ok(t) = tai_chu("nhac/muc_luc.json").await {
            if let Ok(serde_json::Value::Object(o)) = serde_json::from_str(&t) {
                *self.nhac.borrow_mut() =
                    o.iter().map(|(k, v)| (k.clone(), v["dai"].as_f64().unwrap_or(0.0))).collect();
                *self.nhac_ten.borrow_mut() =
                    o.iter().map(|(k, v)| (k.clone(), v["ten"].as_str().unwrap_or(k).to_string())).collect();
            }
        }
        if let Ok(t) = tai_chu("tieng/muc_luc.json").await {
            if let Ok(serde_json::Value::Object(o)) = serde_json::from_str(&t) {
                *self.tieng_ten.borrow_mut() =
                    o.iter().map(|(k, v)| (k.clone(), v["ten"].as_str().unwrap_or(k).to_string())).collect();
            }
        }
        self.s.san.set(true);
        Ok(())
    }
    pub fn ten_nhac(&self) -> Vec<(String, String)> {
        self.nhac_ten.borrow().clone()
    }
    /// Người vẽ đang rảnh nhất
    fn ranh(&self) -> Option<Rc<Nguoi>> {
        self.ve.borrow().iter().filter(|w| !w.hong.get()).min_by_key(|w| w.ban()).cloned()
    }

    /// Vẽ một khung hình lẻ (xem trước nhân vật, ảnh bìa) mà không đụng tới video đang mở
    pub async fn anh_mot(&self, da: &DuAn, w: i32, h: i32, luc: f32) -> Option<ImageData> {
        let tho = self.ranh()?;
        let moc = vec![Moc { dau: 0.0, dai: 6.0, ..Default::default() }; da.canh.len().max(1)];
        drop(tho.gui(
            "du_an",
            &[
                ("du", serde_json::to_string(da).ok()?.into()),
                ("moc", serde_json::to_string(&moc).ok()?.into()),
                ("w", w.into()),
                ("h", h.into()),
                ("o", "mot".into()),
            ],
            &[],
        ));
        let r = tho.gui("khung", &[("o", "mot".into()), ("t", (luc as f64).into())], &[]);
        drop(tho.gui("bo", &[("o", "mot".into())], &[]));
        anh_tu(&crate::doi::nhan(r).await.ok()?)
    }
    // ---------- gửi dự án cho thợ vẽ ----------
    pub async fn dong_bo(self: &Rc<Self>) {
        if !self.s.san.get_untracked() || self.s.da.with_untracked(|d| d.canh.is_empty()) {
            return;
        }
        let da = self.s.da.get_untracked();
        self.nap_rieng(&da).await;
        if !self.phong_trung.get() && (da.ngu == "zh" || co_han(&da)) {
            self.phong_trung.set(true);
            match tai_mang("chu_ve/noto_sc.ttf").await {
                Ok(b) => {
                    for w in self.ve.borrow().iter() {
                        drop(w.gui("phong", &[("du", b.clone().into())], &[]));
                    }
                }
                Err(e) => {
                    self.phong_trung.set(false);
                    self.loi(e);
                }
            }
        }
        let moc = self.tinh_moc(&da);
        if self.s.moc.with_untracked(|m| *m != moc) {
            self.giu_canh(&moc);
            self.s.moc.set(moc.clone());
        }
        let (w, h) = da.co(540);
        let (dj, mj) =
            (serde_json::to_string(&da).unwrap_or_default(), serde_json::to_string(&moc).unwrap_or_default());
        for t in self.ve.borrow().iter() {
            for (o, w, h) in [("xem", w, h), ("thu", w * 5 / 18 / 2 * 2, h * 5 / 18 / 2 * 2)] {
                drop(t.gui(
                    "du_an",
                    &[
                        ("du", dj.as_str().into()),
                        ("moc", mj.as_str().into()),
                        ("w", w.into()),
                        ("h", h.into()),
                        ("o", o.into()),
                    ],
                    &[],
                ));
            }
        }
        self.phien.set(self.phien.get() + 1);
        if self.s.chay.get_untracked() {
            let me = self.clone();
            spawn_local(async move { me.phat().await });
        } else {
            self.ve_ngay();
        }
        self.ve_thu(&da);
    }
    /// Nạp hình riêng của dự án (SVG do AI vẽ, ảnh người dùng) vào các luồng vẽ
    pub async fn nap_rieng(self: &Rc<Self>, da: &DuAn) {
        for r in &da.rieng {
            let khoa = format!("{}|{}|{}", r.ma, r.anh, bam(&r.svg));
            if self.rieng_co.borrow().contains(&khoa) {
                continue;
            }
            let mut ds: Vec<(&str, JsValue)> = vec![("ma", r.ma.as_str().into()), ("ten", r.ten.as_str().into())];
            if !r.anh.is_empty() {
                let Some(a) = crate::kho::doc("anh", &r.anh).await else {
                    self.rieng_co.borrow_mut().insert(khoa);
                    self.loi(format!(
                        "Ảnh «{}» nằm ở máy bạn đã đưa nó vào, máy này chưa có. Mở cảnh đó rồi chọn lại ảnh nhé",
                        r.ten
                    ));
                    continue;
                };
                ds.push(("anh", Uint8Array::new(&lay(&a, "du")).into()));
                ds.push(("w", lay(&a, "w")));
                ds.push(("h", lay(&a, "h")));
            } else {
                ds.push(("svg", r.svg.as_str().into()));
            }
            for w in self.ve.borrow().iter() {
                drop(w.gui("hinh_rieng", &ds, &[]));
            }
            crate::tho::nap_hinh_rieng(&vat(&ds).into());
            self.rieng_co.borrow_mut().insert(khoa);
            self.s.hinh_ban.update(|x| *x += 1);
        }
    }

    /// Ghép ảnh các cảnh thành một tấm để AI nhìn được bản dựng
    pub async fn anh_tong(self: &Rc<Self>, da: &DuAn) -> Option<web_sys::Blob> {
        let n = da.canh.len().min(24);
        let (w, h) = da.co(540);
        let (nw, nh) = if w > h {
            (384, 216)
        } else if w == h {
            (260, 260)
        } else {
            (216, 384)
        };
        let cot = if w > h { 4 } else { 6 }.min(n.max(1));
        let hang = n.div_ceil(cot);
        let moi = || -> Option<(web_sys::HtmlCanvasElement, web_sys::CanvasRenderingContext2d)> {
            let c: web_sys::HtmlCanvasElement = giay().create_element("canvas").ok()?.dyn_into().ok()?;
            let g = c.get_context("2d").ok()??.dyn_into().ok()?;
            Some((c, g))
        };
        let (to, g) = moi()?;
        to.set_width((cot * nw) as u32);
        to.set_height((hang * nh) as u32);
        let (nho, _) = moi()?;
        let moc = self.s.moc.get_untracked();
        let tho = self.ve.borrow().first().cloned()?;
        for i in 0..n {
            let m = moc.get(i)?;
            let r = tho
                .goi("khung", &[("o", "xem".into()), ("t", ((m.dau + m.dai * 0.8) as f64).into())], &[])
                .await
                .ok()?;
            dan(&nho, &anh_tu(&r)?);
            let (x, y) = ((i % cot * nw) as f64, (i / cot * nh) as f64);
            let _ = g.draw_image_with_html_canvas_element_and_dw_and_dh(&nho, x, y, nw as f64, nh as f64);
            g.set_fill_style_str("#000");
            g.fill_rect(x, y, 44.0, 30.0);
            g.set_fill_style_str("#fff");
            g.set_font("bold 22px sans-serif");
            let _ = g.fill_text(&(i + 1).to_string(), x + 8.0, y + 23.0);
        }
        let (gui, nhan) = futures_channel::oneshot::channel();
        let mut gui = Some(gui);
        let f =
            Closure::<dyn FnMut(JsValue)>::new(move |b: JsValue| {
                if let Some(g) = gui.take() {
                    let _ = g.send(b);
                }
            });
        to.to_blob_with_type_and_encoder_options(f.as_ref().unchecked_ref(), "image/jpeg", &0.82.into()).ok()?;
        nhan.await.ok()?.dyn_into().ok()
    }

    // ---------- hiện hình khi đứng yên ----------
    pub fn dat_man(self: &Rc<Self>, c: HtmlCanvasElement) {
        *self.man.borrow_mut() = Some(c);
        self.ve_ngay();
    }
    pub fn ve_ngay(self: &Rc<Self>) {
        if self.dang_ve.get() {
            self.can_ve.set(true);
            return;
        }
        if self.phien.get() == 0 {
            return;
        }
        let Some(w) = self.ranh() else { return };
        self.dang_ve.set(true);
        let me = self.clone();
        spawn_local(async move {
            loop {
                me.can_ve.set(false);
                let t = me.s.t.get_untracked().min((me.s.dai() - 0.04).max(0.0));
                let t = if t == 0.0 {
                    me.s.moc.with_untracked(|m| m.first().map_or(0.0, |m| m.dai as f64 * 0.72))
                } else {
                    t
                };
                let r = w.goi("khung", &[("o", "xem".into()), ("t", t.into())], &[]).await;
                if me.s.chay.get_untracked() {
                    break;
                }
                if let (Ok(r), Some(c)) = (r, me.man.borrow().as_ref()) {
                    if let Some(a) = anh_tu(&r) {
                        dan(c, &a);
                    }
                }
                if !me.can_ve.get() {
                    break;
                }
            }
            me.dang_ve.set(false);
        });
    }
    /// Hình nhỏ của từng cảnh cho dải phim; cảnh không đổi thì giữ hình cũ
    fn ve_thu(self: &Rc<Self>, da: &DuAn) {
        let chung = bam(&format!("{}{}{:?}{:?}{}", da.kieu, da.khung, da.nhan_vat, da.rieng, da.phu_de));
        let n = da.canh.len();
        self.thu.borrow_mut().retain(|i, _| *i < n);
        let can: Vec<(usize, u32)> = da
            .canh
            .iter()
            .enumerate()
            .map(|(i, c)| (i, bam(&format!("{chung}{i}{c:?}{}", n == i + 1))))
            .filter(|(i, b)| self.thu.borrow().get(i).is_none_or(|x| x.0 != *b))
            .collect();
        let hang = Rc::new(RefCell::new(can));
        hang.borrow_mut().reverse();
        let phien = self.phien.get();
        for w in self.ve.borrow().iter().cloned() {
            let (me, hang) = (self.clone(), hang.clone());
            spawn_local(async move {
                loop {
                    if me.phien.get() != phien {
                        break;
                    }
                    if me.dang_ve.get() || (me.s.chay.get_untracked() && w.ban() > 0) {
                        cho(60).await;
                        continue;
                    }
                    let Some((i, b)) = hang.borrow_mut().pop() else { break };
                    let Some(t) = me.s.moc.with_untracked(|m| m.get(i).map(|m| m.dau + m.dai * 0.78)) else { continue };
                    if let Ok(r) = w.goi("khung", &[("o", "thu".into()), ("t", (t as f64).into())], &[]).await {
                        if me.phien.get() != phien {
                            break;
                        }
                        if let Some(a) = anh_tu(&r) {
                            me.thu.borrow_mut().insert(i, (b, a));
                            me.s.thu_ban.update(|x| *x += 1);
                        }
                    }
                }
            });
        }
    }

    // ---------- tiếng ----------
    pub fn ctx(&self) -> Result<AudioContext, String> {
        if self.ctx.borrow().is_none() {
            *self.ctx.borrow_mut() = Some(AudioContext::new().map_err(loi_js)?);
        }
        let c = self.ctx.borrow().clone().unwrap();
        let _ = c.resume();
        Ok(c)
    }
    pub fn tho_am(&self) -> Result<Rc<Nguoi>, String> {
        let cu = self.am.borrow().clone().filter(|w| !w.hong.get());
        if let Some(w) = cu {
            return Ok(w);
        }
        let w = Nguoi::moi(&self.mo_dun)?;
        self.am_co.borrow_mut().clear();
        *self.am.borrow_mut() = Some(w.clone());
        Ok(w)
    }
    fn dem_moi(&self, ctx: &AudioContext, kenh: &[Float32Array]) -> Result<AudioBuffer, String> {
        let b = ctx.create_buffer(kenh.len() as u32, kenh[0].length().max(1), tieng::HZ as f32).map_err(loi_js)?;
        for (i, k) in kenh.iter().enumerate() {
            goi(&b, "copyToChannel", &[k.clone().into(), (i as f64).into()]).map_err(loi_js)?;
        }
        Ok(b)
    }
    /// Trộn giọng, nhạc, tiếng động cho bản hiện tại (bỏ qua nếu chưa có gì đổi)
    pub async fn tron(&self) -> Result<(), String> {
        let ban = self.phien.get();
        if self.tron_ban.get() == ban && self.dem.borrow().is_some() {
            return Ok(());
        }
        let (da, moc) = (self.s.da.get_untracked(), self.s.moc.get_untracked());
        let w = self.tho_am()?;
        let mut can: Vec<String> = vec![];
        if !da.nhac.is_empty() && da.nhac_to > 0.0 {
            can.push(format!("nhac/{}", da.nhac));
        }
        if da.tieng_to > 0.0 {
            for e in tieng::tron::su_kien(&da, &moc) {
                can.push(format!("tieng/{}", e.khoa));
            }
        }
        can.sort();
        can.dedup();
        can.retain(|c| !self.am_co.borrow().contains(c));
        let tai = can.into_iter().map(|c| async move {
            let r = tai_mang(&format!("{c}.mp3")).await;
            (c, r)
        });
        for (c, r) in futures_util::future::join_all(tai).await {
            if let Ok(b) = r {
                let bb = b.buffer();
                if w.goi("am", &[("ten", c.as_str().into()), ("du", b.into())], &[bb.into()]).await.is_ok() {
                    self.am_co.borrow_mut().insert(c);
                }
            }
        }
        let g = Array::new();
        for i in 0..da.canh.len() {
            g.push(&self.clip_canh(&da, i).map_or_else(|| Float32Array::new_with_length(0), |c| c.du.clone()));
        }
        let vong = self.nhac.borrow().get(&da.nhac).copied().unwrap_or(0.0);
        let r = w
            .goi(
                "tron",
                &[
                    ("du", serde_json::to_string(&da).unwrap_or_default().into()),
                    ("moc", serde_json::to_string(&moc).unwrap_or_default().into()),
                    ("giong", g.into()),
                    ("vong", vong.into()),
                ],
                &[],
            )
            .await?;
        let ctx = self.ctx()?;
        let b = self.dem_moi(&ctx, &[Float32Array::new(&lay(&r, "trai")), Float32Array::new(&lay(&r, "phai"))])?;
        *self.dem.borrow_mut() = Some(b);
        self.tron_ban.set(ban);
        Ok(())
    }
    fn tat_nguon(&self) {
        if let Some(n) = self.nguon.borrow_mut().take() {
            tat_het(&n);
            #[allow(deprecated)]
            let _ = n.stop();
        }
    }
    pub fn dung(self: &Rc<Self>) {
        self.luot.set(self.luot.get() + 1);
        self.tat_nguon();
        if self.s.chay.get_untracked() {
            self.s.chay.set(false);
        }
        self.s.doi_phat.set(false);
    }
    pub fn phat_dung(self: &Rc<Self>) {
        if self.s.chay.get_untracked() || self.s.doi_phat.get_untracked() {
            self.dung();
            self.ve_ngay();
        } else {
            self.tat_nghe();
            let _ = self.ctx();
            let me = self.clone();
            spawn_local(async move {
                // lời thu sẵn (video mẫu, giọng nhập vào) chưa mở xong thì chờ, để phát là có tiếng ngay
                let da = me.s.da.get_untracked();
                let cho_am: Vec<usize> = me.chua_doc(&da).into_iter().filter(|i| !da.canh[*i].am.is_empty()).collect();
                if !cho_am.is_empty() {
                    let luot = me.luot.get() + 1;
                    me.luot.set(luot);
                    me.s.doi_phat.set(true);
                    if let Err(e) = me.doc_canh(cho_am).await {
                        me.loi(e);
                    }
                    if me.luot.get() != luot {
                        return;
                    }
                    me.hen.set(me.hen.get().wrapping_add(1));
                    me.dong_bo().await;
                    if me.luot.get() != luot {
                        return;
                    }
                }
                me.phat().await
            });
        }
    }
    /// Phát từ vị trí hiện tại
    pub async fn phat(self: Rc<Self>) {
        let luot = self.luot.get() + 1;
        self.luot.set(luot);
        if self.s.moc.with_untracked(|m| m.is_empty()) {
            return;
        }
        let truoc = self.s.chay.get_untracked();
        if !truoc {
            self.s.doi_phat.set(true);
        }
        let r = self.tron().await;
        if self.luot.get() != luot {
            return;
        }
        self.s.doi_phat.set(false);
        if let Err(e) = r {
            self.loi(format!("Chưa phát được tiếng: {e}"));
        }
        let Ok(ctx) = self.ctx() else { return };
        let dai = self.s.dai();
        let mut t0 = self.s.t.get_untracked();
        if t0 >= dai - 0.06 {
            t0 = 0.0;
        }
        self.tat_nguon();
        if let Some(b) = self.dem.borrow().as_ref() {
            if let Ok(n) = ctx.create_buffer_source() {
                n.set_buffer(Some(b));
                let _ = n.connect_with_audio_node(&ctx.destination());
                let _ = n.start_with_when_and_grain_offset(0.0, t0);
                *self.nguon.borrow_mut() = Some(n);
            }
        }
        let goc = ctx.current_time() - t0;
        self.s.chay.set(true);
        let da_kieu = self.s.da.with_untracked(|d| d.kieu.clone());
        let fps = kieu::lay(&da_kieu).fps.min(30.0) as f64;
        let phien = self.phien.get();
        let san: Rc<RefCell<HashMap<i64, ImageData>>> = Default::default();
        let dang = Rc::new(Cell::new(0usize));
        let tb = Rc::new(Cell::new(40.0f64));
        let n = self.ve.borrow().len().max(1);
        let mut xin = (t0 * fps) as i64;
        let mut cuoi = -1i64;
        let het = (dai * fps) as i64;
        let tre = lay(&ctx, "outputLatency").as_f64().unwrap_or(0.0).min(0.25);
        let mut dem = 0u32;
        loop {
            nhuong().await;
            if self.luot.get() != luot {
                break;
            }
            let t = (ctx.current_time() - goc - tre).max(t0);
            if t >= dai {
                self.s.t.set(dai);
                self.tat_nguon();
                self.s.chay.set(false);
                break;
            }
            dem += 1;
            if dem % 3 == 0 {
                self.s.t.set(t);
            }
            let i = (t * fps) as i64;
            if xin < i {
                xin = i + (tb.get() * fps / 1000.0 / n as f64).ceil() as i64;
            }
            while dang.get() < n * 2 && xin < i + 12 && xin <= het {
                let Some(w) = self.ranh() else { break };
                let (san, dang, tb) = (san.clone(), dang.clone(), tb.clone());
                dang.set(dang.get() + 1);
                let k = xin;
                xin += 1;
                let me = self.clone();
                spawn_local(async move {
                    let q = gio();
                    let r = w.goi("khung", &[("o", "xem".into()), ("t", ((k as f64 + 0.5) / fps).into())], &[]).await;
                    dang.set(dang.get() - 1);
                    if me.phien.get() != phien {
                        return;
                    }
                    tb.set(tb.get() * 0.85 + (gio() - q) * 0.15);
                    if let Some(a) = r.ok().and_then(|r| anh_tu(&r)) {
                        san.borrow_mut().insert(k, a);
                    }
                });
            }
            let tot = san.borrow().keys().copied().filter(|k| *k <= i).max();
            if let Some(k) = tot {
                if k != cuoi {
                    cuoi = k;
                    if let (Some(a), Some(c)) = (san.borrow().get(&k), self.man.borrow().as_ref()) {
                        dan(c, a);
                    }
                }
                san.borrow_mut().retain(|x, _| *x > k);
            }
        }
        if self.luot.get() == luot {
            self.ve_ngay();
        }
    }
    pub fn tat_nghe(&self) {
        if let Some(n) = self.nghe.borrow_mut().take() {
            tat_het(&n);
            #[allow(deprecated)]
            let _ = n.stop();
        }
        if !self.s.nghe.with_untracked(|n| n.is_empty()) {
            self.s.nghe.set(String::new());
        }
    }
    /// Nghe thử một đoạn tiếng; `ma` để nút bấm biết đang phát cái nào
    pub fn nghe_song(self: &Rc<Self>, ma: &str, x: &Float32Array) -> Result<(), String> {
        self.dung();
        self.tat_nghe();
        let ctx = self.ctx()?;
        let b = self.dem_moi(&ctx, &[x.clone()])?;
        let n = ctx.create_buffer_source().map_err(loi_js)?;
        n.set_buffer(Some(&b));
        n.connect_with_audio_node(&ctx.destination()).map_err(loi_js)?;
        let (me, k) = (self.clone(), ma.to_string());
        let het = Closure::once_into_js(move || {
            if me.s.nghe.with_untracked(|n| *n == k) {
                me.s.nghe.set(String::new());
            }
        });
        khi_het(&n, het.unchecked_ref());
        n.start().map_err(loi_js)?;
        *self.nghe.borrow_mut() = Some(n);
        self.s.nghe.set(ma.into());
        Ok(())
    }
    /// Nghe thử một tệp có sẵn của app, bấm lần nữa thì dừng
    pub fn nghe_tep(self: &Rc<Self>, ma: String, url: String) {
        if self.s.nghe.with_untracked(|n| *n == ma) {
            self.tat_nghe();
            return;
        }
        let _ = self.ctx();
        self.s.nghe.set(ma.clone());
        let me = self.clone();
        spawn_local(async move {
            let r = async {
                let b = tai_mang(&url).await?;
                let w = me.tho_am()?;
                let bb = b.buffer();
                let r = w.goi("giai_ma", &[("du", b.into())], &[bb.into()]).await?;
                if me.s.nghe.with_untracked(|n| *n != ma) {
                    return Ok(());
                }
                me.nghe_song(&ma, &Float32Array::new(&lay(&r, "du")))
            }
            .await;
            if let Err(e) = r {
                let e: String = e;
                me.s.nghe.set(String::new());
                me.loi(e);
            }
        });
    }
}
