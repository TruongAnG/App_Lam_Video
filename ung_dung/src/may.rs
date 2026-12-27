//! Máy của xưởng: giữ dự án, giao việc cho các luồng ngầm, phát thử hình và tiếng.
//! Phần sửa dự án, hoàn tác và dòng thời gian nằm ở `chung/sua.rs`, dùng chung với bản trên trang.
pub use crate::sua::{Hop, The, S};
pub use crate::tho::Doan as Clip;
use crate::{
    am_thanh::{Loa, Song},
    nen::*,
    sua::co_han,
    tho::{them_phong, Ban, DoiDoc, DoiVe, Khung, O},
};
use eframe::egui::{ColorImage, TextureHandle, TextureOptions};
use futures_channel::oneshot::Receiver;
use loi::{canh::*, kieu, nhip::bam_chu};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, HashMap, HashSet},
    path::Path,
    rc::Rc,
    sync::{Arc, Mutex},
};
use tieng::{giai_ma::Am, tron, HZ};

/// Hình nhỏ của một cảnh: dấu của nội dung đã vẽ, và hình
type HinhNho = (u32, TextureHandle);
pub struct May {
    pub s: S,
    pub ve: DoiVe,
    pub doi_doc: DoiDoc,
    pub doc: RefCell<crate::doc_giong::Doc>,
    /// những thứ tiếng đã mở bộ giọng ít nhất một lần
    pub da_doc: RefCell<HashSet<&'static str>>,
    pub clip: RefCell<HashMap<String, Rc<Clip>>>,
    /// lần gửi dự án mới nhất cho đội vẽ
    pub phien: Cell<u32>,
    pub hen: Cell<u32>,
    pub hen2: Cell<u32>,
    ban_xem: RefCell<Option<Arc<Ban>>>,
    ban_nho: RefCell<Option<Arc<Ban>>>,
    /// khung hình đang hiện
    pub man: RefCell<Option<TextureHandle>>,
    loa: Loa,
    da_tron: RefCell<Option<(u32, Song)>>,
    nhac: RefCell<HashMap<String, f64>>,
    nhac_ten: RefCell<Vec<(String, String)>>,
    pub tieng_ten: RefCell<Vec<(String, String)>>,
    luot: Cell<u32>,
    dang_ve: Cell<bool>,
    can_ve: Cell<bool>,
    pub thu: RefCell<HashMap<usize, HinhNho>>,
    /// ảnh bìa của dự án đang mở, để lưu cùng
    pub bia: RefCell<Option<(String, Khung)>>,
    phong_trung: Cell<bool>,
    pub lui: RefCell<(Vec<DuAn>, Vec<DuAn>)>,
    pub so_bao: Cell<u32>,
    pub rieng_co: RefCell<HashSet<String>>,
    /// máy vẽ cửa sổ bằng CPU: vẽ lại thưa hơn cho đỡ nặng
    pub it_ve: Cell<bool>,
    /// số khung phim đã đưa lên màn xem
    pub dem_hien: Cell<u32>,
}
thread_local! { static M: RefCell<Option<Rc<May>>> = const { RefCell::new(None) }; }
pub fn m() -> Rc<May> {
    M.with(|m| m.borrow().clone().expect("máy chưa mở"))
}
pub fn anh_mau(k: &Khung) -> ColorImage {
    ColorImage::from_rgba_premultiplied([k.w, k.h], &k.du)
}
/// Bộ nhớ của máy, tính bằng GB; không biết thì coi như 8
pub fn ram_gb() -> f64 {
    crate::trong_may::ram().map_or(8.0, |r| r as f64 / (1u64 << 30) as f64)
}

impl May {
    pub fn mo(s: S) -> Rc<May> {
        let m = Rc::new(May {
            s,
            ve: DoiVe::moi(crate::tho::so_luong_ve()),
            doi_doc: DoiDoc::moi(noi_kho(), ram_gb() < 7.0),
            doc: Default::default(),
            da_doc: Default::default(),
            clip: Default::default(),
            phien: Cell::new(0),
            hen: Cell::new(0),
            hen2: Cell::new(0),
            ban_xem: Default::default(),
            ban_nho: Default::default(),
            man: Default::default(),
            loa: Default::default(),
            da_tron: Default::default(),
            nhac: Default::default(),
            nhac_ten: Default::default(),
            tieng_ten: Default::default(),
            luot: Cell::new(0),
            dang_ve: Cell::new(false),
            can_ve: Cell::new(false),
            thu: Default::default(),
            bia: Default::default(),
            phong_trung: Cell::new(false),
            lui: Default::default(),
            so_bao: Cell::new(0),
            rieng_co: Default::default(),
            it_ve: Cell::new(false),
            dem_hien: Cell::new(0),
        });
        M.with(|o| *o.borrow_mut() = Some(m.clone()));
        m
    }
    // ---------- mở xưởng ----------
    /// Nạp kho hình và danh sách nhạc
    pub async fn khoi_dong(self: &Rc<Self>) -> Result<(), String> {
        let t = noi_kho().join("hinh");
        lam_nen(move || {
            let doc = |n: &str| {
                std::fs::read_to_string(t.join(format!("{n}.json")))
                    .map_err(|e| format!("Thiếu kho hình «{n}» của app ({e}). Cài lại app giúp mình"))
            };
            loi::hinh::nap_muc(&doc("muc_luc")?);
            for g in ["dau", "choi", "di", "an", "thu", "nguoi", "do", "mat", "co"] {
                if !loi::hinh::co_goi(g) {
                    loi::hinh::nap_goi(g, &doc(g)?);
                }
            }
            Ok::<_, String>(())
        })
        .await??;
        let bang = |t: Result<String, String>| -> serde_json::Map<String, serde_json::Value> {
            t.ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
        };
        let ten = |o: &serde_json::Map<String, serde_json::Value>| {
            o.iter().map(|(k, v)| (k.clone(), v["ten"].as_str().unwrap_or(k).to_string())).collect::<Vec<_>>()
        };
        let o = bang(tai_chu("nhac/muc_luc.json").await);
        *self.nhac.borrow_mut() = o.iter().map(|(k, v)| (k.clone(), v["dai"].as_f64().unwrap_or(0.0))).collect();
        *self.nhac_ten.borrow_mut() = ten(&o);
        *self.tieng_ten.borrow_mut() = ten(&bang(tai_chu("tieng/muc_luc.json").await));
        self.s.san.set(true);
        Ok(())
    }
    pub fn ten_nhac(&self) -> Vec<(String, String)> {
        self.nhac_ten.borrow().clone()
    }

    /// Vẽ một khung hình lẻ (xem trước nhân vật, ảnh bìa) mà không đụng tới video đang mở
    pub async fn anh_mot(&self, da: &DuAn, w: i32, h: i32, luc: f32) -> Option<Khung> {
        let moc = vec![Moc { dau: 0.0, dai: 6.0, ..Default::default() }; da.canh.len().max(1)];
        self.ve.khung(O::Mot, &Ban::moi(Arc::new(da.clone()), Arc::new(moc), w, h), luc, false).await.ok()
    }
    // ---------- dựng lại sau khi sửa ----------
    pub async fn dong_bo(self: &Rc<Self>) {
        if !self.s.san.get() || self.s.da.with(|d| d.canh.is_empty()) {
            return;
        }
        let da = self.s.da.get();
        self.nap_rieng(&da).await;
        if !self.phong_trung.get() && (da.ngu == "zh" || co_han(&da)) {
            self.phong_trung.set(true);
            match tai_mang("chu_ve/noto_sc.ttf").await {
                Ok(b) => them_phong(b),
                Err(e) => {
                    self.phong_trung.set(false);
                    self.loi(e);
                }
            }
        }
        let moc = self.tinh_moc(&da);
        if self.s.moc.with(|m| *m != moc) {
            self.giu_canh(&moc);
            self.s.moc.set(moc.clone());
        }
        let (w, h) = da.co(540);
        let (d, moc) = (Arc::new(da), Arc::new(moc));
        *self.ban_xem.borrow_mut() = Some(Ban::moi(d.clone(), moc.clone(), w, h));
        *self.ban_nho.borrow_mut() = Some(Ban::moi(d.clone(), moc, w * 5 / 18 / 2 * 2, h * 5 / 18 / 2 * 2));
        self.phien.set(self.phien.get() + 1);
        if self.s.chay.get() {
            let me = self.clone();
            spawn_local(async move { me.phat().await });
        } else {
            self.ve_ngay();
        }
        self.ve_thu(&d);
    }

    /// Ghép ảnh các cảnh thành một tấm để AI nhìn được bản dựng
    pub async fn anh_tong(self: &Rc<Self>, da: &DuAn) -> Option<Anh> {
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
        let ban = self.ban_xem.borrow().clone()?;
        let xin: Vec<_> = ban
            .moc
            .iter()
            .take(n)
            .map(|m| self.ve.khung(O::Mot, &ban, m.dau + m.dai * 0.8, false))
            .collect();
        let mut khung = vec![];
        for x in xin {
            khung.push(x.await.ok()?);
        }
        let du = lam_nen(move || ghep_tong(khung, cot, nw, nh)).await.ok()?;
        Some(Anh { loai: "image/jpeg", du: Arc::new(du) })
    }

    // ---------- hiện hình khi đứng yên ----------
    fn hien(&self, k: &Khung) {
        self.dem_hien.set(self.dem_hien.get().wrapping_add(1));
        let a = anh_mau(k);
        let mut m = self.man.borrow_mut();
        match m.as_mut() {
            Some(t) => t.set(a, TextureOptions::LINEAR),
            None => *m = ctx().map(|c| c.load_texture("man", a, TextureOptions::LINEAR)),
        }
        ve_lai();
    }
    pub fn ve_ngay(self: &Rc<Self>) {
        if self.dang_ve.get() {
            self.can_ve.set(true);
            return;
        }
        if self.phien.get() == 0 {
            return;
        }
        self.dang_ve.set(true);
        let me = self.clone();
        spawn_local(async move {
            loop {
                me.can_ve.set(false);
                let t = me.s.t.get().min((me.s.dai() - 0.04).max(0.0));
                let t =
                    if t == 0.0 { me.s.moc.with(|m| m.first().map_or(0.0, |m| m.dai as f64 * 0.72)) } else { t };
                let Some(ban) = me.ban_xem.borrow().clone() else { break };
                let r = me.ve.khung(O::Xem, &ban, t as f32, false).await;
                if me.s.chay.get() {
                    break;
                }
                if let Ok(k) = r {
                    me.hien(&k);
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
        let chung = bam_chu(&format!("{}{}{:?}{:?}{}", da.kieu, da.khung, da.nhan_vat, da.rieng, da.phu_de));
        let n = da.canh.len();
        self.thu.borrow_mut().retain(|i, _| *i < n);
        let Some(ban) = self.ban_nho.borrow().clone() else { return };
        let xin: Vec<(usize, u32, Receiver<Khung>)> = da
            .canh
            .iter()
            .enumerate()
            .map(|(i, c)| (i, bam_chu(&format!("{chung}{i}{c:?}{}", n == i + 1))))
            .filter(|(i, b)| self.thu.borrow().get(i).is_none_or(|x| x.0 != *b))
            .filter_map(|(i, b)| {
                let m = ban.moc.get(i)?;
                Some((i, b, self.ve.khung(O::Thu, &ban, m.dau + m.dai * 0.78, false)))
            })
            .collect();
        if xin.is_empty() {
            return;
        }
        let (me, phien, ma) = (self.clone(), self.phien.get(), da.ma.clone());
        spawn_local(async move {
            for (i, b, r) in xin {
                let r = r.await;
                // đã sửa tiếp: thả các hình đang xin, đội vẽ sẽ bỏ qua
                if me.phien.get() != phien {
                    return;
                }
                let (Ok(k), Some(c)) = (r, ctx()) else { continue };
                let h = c.load_texture(format!("canh{i}"), anh_mau(&k), TextureOptions::LINEAR);
                me.thu.borrow_mut().insert(i, (b, h));
                if i == 0 {
                    *me.bia.borrow_mut() = Some((ma.clone(), k));
                }
                me.s.thu_ban.update(|x| *x += 1);
            }
        });
    }

    // ---------- tiếng ----------
    /// Trộn giọng, nhạc, tiếng động cho bản hiện tại (bỏ qua nếu chưa có gì đổi)
    pub async fn tron(&self) -> Result<Song, String> {
        let ban = self.phien.get();
        if let Some((b, s)) = &*self.da_tron.borrow() {
            if *b == ban {
                return Ok(s.clone());
            }
        }
        let (da, moc) = (self.s.da.get(), self.s.moc.get());
        let giong: Vec<Arc<Vec<f32>>> =
            (0..da.canh.len()).map(|i| self.clip_canh(&da, i).map(|c| c.du.clone()).unwrap_or_default()).collect();
        let vong = self.nhac.borrow().get(&da.nhac).copied().unwrap_or(0.0);
        let t = noi_kho();
        let s: Song = Arc::new(lam_nen(move || tron_tieng(&t, &da, &moc, &giong, vong as f32)).await?);
        *self.da_tron.borrow_mut() = Some((ban, s.clone()));
        Ok(s)
    }
    pub fn dung(self: &Rc<Self>) {
        self.luot.set(self.luot.get() + 1);
        self.loa.dung();
        if self.s.chay.get() {
            self.s.chay.set(false);
        }
        self.s.doi_phat.set(false);
    }
    pub fn phat_dung(self: &Rc<Self>) {
        if self.s.chay.get() || self.s.doi_phat.get() {
            self.dung();
            self.ve_ngay();
            return;
        }
        self.tat_nghe();
        let me = self.clone();
        spawn_local(async move {
            let luot = me.luot.get() + 1;
            me.luot.set(luot);
            me.s.doi_phat.set(true);
            // vừa mở app hoặc vừa đổi video thì chờ dựng xong bản đầu
            for _ in 0..200 {
                if me.phien.get() > 0 {
                    break;
                }
                cho(50).await;
            }
            // lời thu sẵn (video mẫu, giọng nhập vào) chưa mở xong thì chờ, để phát là có tiếng ngay
            let da = me.s.da.get();
            let cho_am: Vec<usize> = me.chua_doc(&da).into_iter().filter(|i| !da.canh[*i].am.is_empty()).collect();
            if !cho_am.is_empty() {
                if let Err(e) = me.doc_canh(cho_am).await {
                    me.loi(e);
                }
                if me.luot.get() != luot {
                    return;
                }
                me.hen.set(me.hen.get().wrapping_add(1));
                me.dong_bo().await;
            }
            if me.luot.get() == luot {
                me.phat().await
            }
        });
    }
    /// Chờ nhịp vẽ sau. Cửa sổ thu nhỏ hoặc máy vẽ bằng CPU thì thưa hơn.
    async fn nhip(&self) {
        let an = ctx().is_some_and(|c| c.input(|i| i.viewport().minimized == Some(true)));
        if an {
            cho(120).await
        } else if self.it_ve.get() {
            cho(30).await
        } else {
            nhuong().await
        }
    }
    /// Phát từ vị trí hiện tại
    pub async fn phat(self: Rc<Self>) {
        let luot = self.luot.get() + 1;
        self.luot.set(luot);
        if self.s.moc.with(|m| m.is_empty()) {
            return self.s.doi_phat.set(false);
        }
        if !self.s.chay.get() {
            self.s.doi_phat.set(true);
        }
        let r = self.tron().await;
        if self.luot.get() != luot {
            return;
        }
        let song = match r {
            Ok(s) => s,
            Err(e) => {
                self.loi(format!("Chưa phát được tiếng: {e}"));
                Arc::new(vec![vec![0.0; (self.s.dai() * HZ as f64) as usize]])
            }
        };
        let dai = self.s.dai();
        let mut t0 = self.s.t.get();
        if t0 >= dai - 0.06 {
            t0 = 0.0;
        }
        self.loa.phat(song, t0).await;
        if self.luot.get() != luot {
            return;
        }
        self.s.doi_phat.set(false);
        self.s.chay.set(true);
        let Some(ban) = self.ban_xem.borrow().clone() else { return self.dung() };
        let fps = kieu::lay(&ban.da.kieu).fps.min(30.0) as f64;
        let mut san: BTreeMap<i64, Khung> = BTreeMap::new();
        let mut dang: Vec<(i64, f64, Receiver<Khung>)> = vec![];
        let n = self.ve.so_luong();
        let mut tb = 40.0f64;
        let (mut xin, het) = ((t0 * fps) as i64, (dai * fps) as i64);
        loop {
            self.nhip().await;
            if self.luot.get() != luot {
                return;
            }
            let t = self.loa.luc().max(t0);
            if t >= dai {
                self.s.t.set(dai);
                self.dung();
                break;
            }
            self.s.t.set(t);
            dang.retain_mut(|(k, q, r)| match r.try_recv() {
                Ok(None) => true,
                Ok(Some(a)) => {
                    tb = tb * 0.85 + (gio() - *q) * 0.15;
                    san.insert(*k, a);
                    false
                }
                Err(_) => false,
            });
            let i = (t * fps) as i64;
            // vẽ không kịp thì bỏ qua vài khung, nhảy tới chỗ sắp phát
            if xin < i {
                xin = i + (tb * fps / 1000.0 / n as f64).ceil() as i64;
            }
            while dang.len() < n * 2 && xin < i + 12 && xin <= het {
                dang.push((xin, gio(), self.ve.khung(O::Xem, &ban, ((xin as f64 + 0.5) / fps) as f32, false)));
                xin += 1;
            }
            let sau = san.split_off(&(i + 1));
            if let Some((_, k)) = std::mem::replace(&mut san, sau).pop_last() {
                self.hien(&k);
            }
        }
        if self.luot.get() == luot + 1 {
            self.ve_ngay();
        }
    }
    pub fn tat_nghe(&self) {
        if !self.s.nghe.with(|n| n.is_empty()) {
            self.loa.dung();
            self.s.nghe.set(String::new());
        }
    }
    /// Nghe thử một đoạn tiếng; `ma` để nút bấm biết đang phát cái nào
    pub fn nghe_song(self: &Rc<Self>, ma: &str, x: Arc<Vec<f32>>) {
        self.dung();
        self.s.nghe.set(ma.into());
        let (me, ma) = (self.clone(), ma.to_string());
        spawn_local(async move {
            let song: Song = Arc::new(vec![x.to_vec()]);
            me.loa.phat(song, 0.0).await;
            while me.s.nghe.with(|n| *n == ma) {
                if me.loa.het() {
                    me.tat_nghe();
                }
                cho(80).await;
            }
        });
    }
    /// Nghe thử một tệp có sẵn của app, bấm lần nữa thì dừng
    pub fn nghe_tep(self: &Rc<Self>, ma: String, duong: String) {
        if self.s.nghe.with(|n| *n == ma) {
            return self.tat_nghe();
        }
        self.dung();
        self.s.nghe.set(ma.clone());
        let me = self.clone();
        spawn_local(async move {
            let r = match tai_mang(&duong).await {
                Ok(b) => {
                    let f = move || Ok::<_, String>(tieng::giai_ma::giai_ma(b)?.ve_hz(HZ).mono());
                    lam_nen(f).await.and_then(|r| r)
                }
                Err(e) => Err(e),
            };
            if me.s.nghe.with(|n| *n != ma) {
                return;
            }
            match r {
                Ok(x) => me.nghe_song(&ma, Arc::new(x)),
                Err(e) => {
                    me.s.nghe.set(String::new());
                    me.loi(e);
                }
            }
        });
    }
}
/// Trộn trên luồng riêng. Nhạc và tiếng động đã mở thì giữ lại cho lần sau, chỉ giữ những thứ video này dùng.
fn tron_tieng(noi: &Path, da: &DuAn, moc: &[Moc], giong: &[Arc<Vec<f32>>], vong: f32) -> Vec<Vec<f32>> {
    static AM: Mutex<Option<HashMap<String, Arc<Am>>>> = Mutex::new(None);
    let mut can: HashSet<String> = HashSet::new();
    if !da.nhac.is_empty() && da.nhac_to > 0.0 {
        can.insert(format!("nhac/{}", da.nhac));
    }
    if da.tieng_to > 0.0 {
        can.extend(tron::su_kien(da, moc).into_iter().map(|e| format!("tieng/{}", e.khoa)));
    }
    let co = {
        let mut g = AM.lock().unwrap_or_else(|e| e.into_inner());
        let kho = g.get_or_insert_default();
        kho.retain(|k, _| can.contains(k));
        for k in can {
            if !kho.contains_key(&k) {
                let a = std::fs::read(noi.join(format!("{k}.mp3"))).ok().and_then(|b| tieng::giai_ma::giai_ma(b).ok());
                if let Some(a) = a {
                    kho.insert(k, Arc::new(a.ve_hz(HZ)));
                }
            }
        }
        kho.clone()
    };
    let giong: Vec<&[f32]> = giong.iter().map(|g| g.as_slice()).collect();
    let nhac = co.get(&format!("nhac/{}", da.nhac)).cloned();
    let lieu = tron::Lieu { giong: &giong, nhac: nhac.as_deref(), vong };
    tron::tron(da, moc, &lieu, &mut |s| co.get(&format!("tieng/{s}")).cloned()).into()
}
/// Xếp các khung thành một tấm lưới, mỗi ô có số cảnh ở góc
fn ghep_tong(khung: Vec<Khung>, cot: usize, nw: u32, nh: u32) -> Vec<u8> {
    use image::{imageops, Rgba, RgbaImage};
    // chữ số 3×5 ô, đủ to và rõ cho AI đọc
    const SO: [[u8; 5]; 10] = [
        [7, 5, 5, 5, 7],
        [2, 6, 2, 2, 7],
        [7, 1, 7, 4, 7],
        [7, 1, 7, 1, 7],
        [5, 5, 7, 1, 1],
        [7, 4, 7, 1, 7],
        [7, 4, 7, 5, 7],
        [7, 1, 1, 2, 2],
        [7, 5, 7, 5, 7],
        [7, 5, 7, 1, 7],
    ];
    let hang = khung.len().div_ceil(cot.max(1)).max(1) as u32;
    let mut to = RgbaImage::from_pixel(cot as u32 * nw, hang * nh, Rgba([255; 4]));
    let hop = |a: &mut RgbaImage, x: u32, y: u32, w: u32, h: u32, v: u8| {
        for j in y..(y + h).min(a.height()) {
            for i in x..(x + w).min(a.width()) {
                a.put_pixel(i, j, Rgba([v, v, v, 255]));
            }
        }
    };
    for (i, k) in khung.into_iter().enumerate() {
        let (x, y) = ((i % cot) as u32 * nw, (i / cot) as u32 * nh);
        let Some(a) = RgbaImage::from_raw(k.w as u32, k.h as u32, k.du) else { continue };
        let a = imageops::resize(&a, nw, nh, imageops::FilterType::Triangle);
        imageops::replace(&mut to, &a, x as i64, y as i64);
        hop(&mut to, x, y, 44, 30, 0);
        for (n, c) in (i + 1).to_string().bytes().enumerate() {
            for (d, b) in SO[(c - b'0') as usize].iter().enumerate() {
                for q in 0..3u32 {
                    if b >> (2 - q) & 1 == 1 {
                        hop(&mut to, x + 7 + n as u32 * 16 + q * 4, y + 5 + d as u32 * 4, 4, 4, 255);
                    }
                }
            }
        }
    }
    crate::nhap::jpeg(&to, 82)
}
