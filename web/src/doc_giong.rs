//! Đọc giọng: tải bộ giọng một lần rồi cất trong máy, chia câu cho các luồng đọc, lấy lời từ tệp có sẵn.
use crate::{
    doi::Nguoi,
    du_lieu as dl,
    js::*,
    kho,
    may::{Clip, May},
};
use js_sys::{Array, Float32Array, Uint8Array};
use leptos::prelude::*;
use loi::canh::*;
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet, VecDeque},
    rc::Rc,
};
use wasm_bindgen::{JsCast, JsValue};

/// Số vòng làm mịn khi đọc: nhiều hơn thì đẹp hơn nhưng lâu hơn
const VONG: f64 = 5.0;

#[derive(Default)]
pub struct Doc {
    latin: Vec<Rc<Nguoi>>,
    trung: Option<Rc<Nguoi>>,
    /// khoá của những câu đang đọc
    dang: HashSet<String>,
    /// tệp tiếng đã giải mã
    tep: HashMap<String, Float32Array>,
    dang_nap: Option<Rc<Cell<bool>>>,
    luot: u32,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tt {
    Co,
    Dang,
    Chua,
    KhongLoi,
}
struct Viec {
    khoa: String,
    loi: String,
    ngu: String,
    g: &'static dl::GiongDoc,
    nhanh: f64,
    cao: f64,
    am: Option<(String, f32, f32)>,
}

/// Đọc cả thân trả lời, báo dần số byte đã về
async fn tai_dan(url: &str, mut dan: impl FnMut(f64)) -> Result<JsValue, String> {
    let r = wasm_bindgen_futures::JsFuture::from(cua_so().fetch_with_str(url)).await.map_err(loi_js)?;
    if !lay(&r, "ok").is_truthy() {
        return Err(format!("Không tải được {url} ({})", so(&r, "status")));
    }
    let doc = goi(&lay(&r, "body"), "getReader", &[]).map_err(loi_js)?;
    let ds = Array::new();
    let mut tong = 0u32;
    loop {
        let k = goi_cho(&doc, "read", &[]).await.map_err(loi_js)?;
        if lay(&k, "done").is_truthy() {
            break;
        }
        let v: Uint8Array = lay(&k, "value").unchecked_into();
        tong += v.length();
        dan(v.length() as f64);
        ds.push(&v);
    }
    let ra = Uint8Array::new_with_length(tong);
    let mut o = 0;
    for v in ds.iter() {
        let v: Uint8Array = v.unchecked_into();
        ra.set(&v, o);
        o += v.length();
    }
    Ok(ra.buffer().into())
}

impl May {
    pub fn tt_giong(&self, da: &DuAn, i: usize) -> Tt {
        match self.khoa_giong(da, i) {
            None => Tt::KhongLoi,
            Some(k) => {
                if self.clip.borrow().contains_key(&k) {
                    Tt::Co
                } else if self.doc.borrow().dang.contains(&k) {
                    Tt::Dang
                } else {
                    Tt::Chua
                }
            }
        }
    }
    pub fn chua_doc(&self, da: &DuAn) -> Vec<usize> {
        (0..da.canh.len()).filter(|i| matches!(self.tt_giong(da, *i), Tt::Chua | Tt::Dang)).collect()
    }
    /// Bộ giọng của thứ tiếng này đã mở chưa
    pub fn giong_san(&self, ngu: &str) -> bool {
        let d = self.doc.borrow();
        if ngu == "zh" {
            d.trung.is_some()
        } else {
            !d.latin.is_empty()
        }
    }

    /// Nạp một bộ giọng vào luồng `w`; lần đầu tải từ mạng, các lần sau lấy trong máy
    async fn nap_bo(&self, thu_muc: &str, lenh: &str, w: &Rc<Nguoi>, bao: bool) -> Result<(), String> {
        let muc: serde_json::Value =
            serde_json::from_str(&tai_chu(&format!("{thu_muc}/muc_luc.json")).await?).map_err(|e| e.to_string())?;
        let muc = muc["muc"].as_array().cloned().unwrap_or_default();
        let mut thieu = vec![];
        for x in &muc {
            let ten = x["ten"].as_str().unwrap_or("");
            let khoa = format!("{thu_muc}/{ten}/{}", &x["sha256_nen"].as_str().unwrap_or("0000000000")[..10]);
            match kho::doc("giong", &khoa).await {
                Some(b) => {
                    w.goi("phan_giong", &[("ten", ten.into()), ("du", b)], &[]).await?;
                }
                None => thieu.push((x.clone(), khoa)),
            }
        }
        let tong: f64 = thieu
            .iter()
            .flat_map(|(x, _)| x["tep"].as_array().cloned().unwrap_or_default())
            .map(|t| t[1].as_f64().unwrap_or(0.0))
            .sum();
        let co = Cell::new(0.0f64);
        let ten_viec = if thu_muc == "giong" {
            "Đang tải bộ giọng đọc. Chỉ lần đầu, những lần sau có sẵn trong máy"
        } else {
            "Đang tải bộ giọng tiếng Trung. Chỉ lần đầu"
        };
        for (x, khoa) in thieu {
            let ten = x["ten"].as_str().unwrap_or("").to_string();
            let ds = Array::new();
            for t in x["tep"].as_array().cloned().unwrap_or_default() {
                let b = tai_dan(&format!("{thu_muc}/{}", t[0].as_str().unwrap_or("")), |n| {
                    co.set(co.get() + n);
                    if bao {
                        self.s.tai.set(Some((ten_viec.into(), (co.get() / tong.max(1.0)).min(0.98))));
                    }
                })
                .await?;
                ds.push(&b);
            }
            let r = w
                .goi(
                    "giai_goi",
                    &[
                        ("ten", ten.as_str().into()),
                        ("co", x["co"].as_f64().unwrap_or(0.0).into()),
                        ("ds", ds.clone().into()),
                    ],
                    &ds.iter().collect::<Vec<_>>(),
                )
                .await?;
            let _ = kho::ghi("giong", &khoa, &Uint8Array::new(&lay(&r, "du")).into()).await;
        }
        if bao {
            self.s.tai.set(Some(("Đang mở bộ giọng".into(), 0.99)));
        }
        w.goi(lenh, &[], &[]).await?;
        Ok(())
    }
    /// Mở bộ giọng cho một thứ tiếng (nếu chưa)
    pub async fn mo_giong(self: &Rc<Self>, ngu: &str) -> Result<(), String> {
        loop {
            let c = self.doc.borrow().dang_nap.clone();
            if c.is_none() {
                break;
            }
            cho(150).await;
        }
        if self.giong_san(ngu) {
            return Ok(());
        }
        self.doc.borrow_mut().dang_nap = Some(Rc::new(Cell::new(true)));
        let trung = ngu == "zh";
        let r = async {
            let w = Nguoi::moi(&self.mo_dun)?;
            if trung {
                self.nap_bo("giong_trung", "nap_trung", &w, true).await?;
            } else {
                self.nap_bo("giong", "nap_giong", &w, true).await?;
            }
            Ok::<_, String>(w)
        }
        .await;
        self.s.tai.set(None);
        self.doc.borrow_mut().dang_nap = None;
        let w = r?;
        {
            let mut d = self.doc.borrow_mut();
            if trung {
                d.trung = Some(w);
            } else {
                d.latin.push(w);
            }
        }
        // máy khoẻ thì mở thêm một luồng đọc nữa, chạy ngầm
        let n = cua_so().navigator();
        let nho = lay(&n, "deviceMemory").as_f64().unwrap_or(8.0);
        if !trung && n.hardware_concurrency() >= 4.0 && nho > 4.0 {
            let me = self.clone();
            wasm_bindgen_futures::spawn_local(async move {
                if let Ok(w) = Nguoi::moi(&me.mo_dun) {
                    if me.nap_bo("giong", "nap_giong", &w, false).await.is_ok() {
                        me.doc.borrow_mut().latin.push(w);
                    }
                }
            });
        }
        Ok(())
    }
    /// Lấy tệp tiếng đã giải mã (giọng người dùng nhập, giọng video mẫu)
    async fn tep_am(self: &Rc<Self>, ten: &str) -> Result<Float32Array, String> {
        if let Some(x) = self.doc.borrow().tep.get(ten) {
            return Ok(x.clone());
        }
        let b: Uint8Array = if let Some(k) = ten.strip_prefix("kho/") {
            let v = kho::doc("am", k).await.ok_or("Tệp giọng này nằm ở máy khác hoặc đã bị xoá")?;
            Uint8Array::new(&lay(&v, "du"))
        } else {
            tai_mang(&format!("{ten}.mp3")).await?
        };
        let bb = b.buffer();
        let r = self.tho_am()?.goi("giai_ma", &[("du", b.into())], &[bb.into()]).await?;
        let x = Float32Array::new(&lay(&r, "du"));
        let mut d = self.doc.borrow_mut();
        if d.tep.len() > 6 {
            d.tep.clear();
        }
        d.tep.insert(ten.into(), x.clone());
        Ok(x)
    }
    fn viec(&self, da: &DuAn, i: usize) -> Option<Viec> {
        let khoa = self.khoa_giong(da, i)?;
        let g = self.giong_canh(da, i);
        let c = &da.canh[i];
        Some(Viec {
            khoa,
            loi: c.loi.trim().to_string(),
            ngu: da.ngu.clone(),
            g,
            nhanh: (g.nhanh * da.toc_do) as f64,
            cao: g.cao * 2f64.powf(da.cao_do as f64 / 12.0),
            am: c.tep_am(),
        })
    }
    async fn lam_viec(self: &Rc<Self>, w: Option<&Rc<Nguoi>>, v: &Viec) -> Result<Clip, String> {
        let r = match &v.am {
            Some((ten, a, b)) => {
                let x = self.tep_am(ten).await?;
                let hz = tieng::HZ as f32;
                let d = x.slice((a * hz) as u32, ((b * hz) as u32).min(x.length()));
                self.tho_am()?
                    .goi(
                        "moc",
                        &[("du", d.into()), ("loi", v.loi.as_str().into()), ("ngu", v.ngu.as_str().into())],
                        &[],
                    )
                    .await?
            }
            None => {
                let w = w.ok_or("chưa mở bộ giọng")?;
                let mut ds: Vec<(&str, JsValue)> = vec![
                    ("loi", v.loi.as_str().into()),
                    ("ngu", v.ngu.as_str().into()),
                    ("giong", (v.g.so as f64).into()),
                    ("nhanh", v.nhanh.into()),
                    ("cao", v.cao.into()),
                    ("buoc", VONG.into()),
                ];
                if let Some(t) = v.g.tron {
                    ds.push(("tron", (t as f64).into()));
                }
                w.goi("doc", &ds, &[]).await?
            }
        };
        Ok(Clip::tu_js(&r))
    }
    /// Đọc các cảnh trong danh sách, cảnh nào có rồi thì bỏ qua. Xong hết mới trả về.
    pub async fn doc_canh(self: &Rc<Self>, ds: Vec<usize>) -> Result<(), String> {
        let da = self.s.da.get_untracked();
        let mut hang: VecDeque<Viec> = VecDeque::new();
        let mut can_bo = false;
        for i in ds {
            if i >= da.canh.len() || self.tt_giong(&da, i) != Tt::Chua {
                continue;
            }
            if let Some(v) = self.viec(&da, i) {
                if hang.iter().any(|h| h.khoa == v.khoa) {
                    continue;
                }
                can_bo |= v.am.is_none();
                self.doc.borrow_mut().dang.insert(v.khoa.clone());
                hang.push_back(v);
            }
        }
        if hang.is_empty() {
            return self.cho_doc(&da).await;
        }
        self.s.giong_ban.update(|x| *x += 1);
        let luot = self.doc.borrow().luot;
        let bo = |hang: &VecDeque<Viec>| {
            let mut d = self.doc.borrow_mut();
            for v in hang {
                d.dang.remove(&v.khoa);
            }
        };
        if can_bo {
            if let Err(e) = self.mo_giong(&da.ngu).await {
                bo(&hang);
                self.s.giong_ban.update(|x| *x += 1);
                return Err(e);
            }
        }
        let hang = Rc::new(RefCell::new(hang));
        let loi: Rc<RefCell<Option<String>>> = Default::default();
        let tho: Vec<Option<Rc<Nguoi>>> = {
            let d = self.doc.borrow();
            if !can_bo {
                vec![None]
            } else if da.ngu == "zh" {
                vec![d.trung.clone()]
            } else {
                d.latin.iter().cloned().map(Some).collect()
            }
        };
        let mot = |w: Option<Rc<Nguoi>>| {
            let (me, hang, loi) = (self.clone(), hang.clone(), loi.clone());
            async move {
                loop {
                    let Some(v) = hang.borrow_mut().pop_front() else { break };
                    if me.doc.borrow().luot != luot {
                        me.doc.borrow_mut().dang.remove(&v.khoa);
                        continue;
                    }
                    let r = me.lam_viec(w.as_ref(), &v).await;
                    me.doc.borrow_mut().dang.remove(&v.khoa);
                    match r {
                        Ok(c) => {
                            me.clip.borrow_mut().insert(v.khoa.clone(), Rc::new(c));
                        }
                        Err(e) => {
                            *loi.borrow_mut() = Some(e);
                        }
                    }
                    me.s.giong_ban.update(|x| *x += 1);
                    me.hen_dong_bo(80);
                }
            }
        };
        futures_util::future::join_all(tho.into_iter().map(mot)).await;
        let l = loi.borrow_mut().take();
        if let Some(e) = l {
            return Err(e);
        }
        self.cho_doc(&da).await
    }
    /// Chờ các câu do lần gọi khác đang đọc
    async fn cho_doc(&self, da: &DuAn) -> Result<(), String> {
        loop {
            let con = (0..da.canh.len()).any(|i| self.tt_giong(da, i) == Tt::Dang);
            if !con {
                return Ok(());
            }
            cho(120).await;
        }
    }
    pub fn dung_doc(&self) {
        self.doc.borrow_mut().luot += 1;
    }
    /// Nghe thử một giọng với câu mẫu
    pub async fn thu_giong(
        self: &Rc<Self>,
        g: &'static dl::GiongDoc,
        ngu: String,
        cau: String,
    ) -> Result<Float32Array, String> {
        self.mo_giong(&ngu).await?;
        let w = {
            let d = self.doc.borrow();
            if ngu == "zh" {
                d.trung.clone()
            } else {
                d.latin.iter().min_by_key(|w| w.ban()).cloned()
            }
        };
        let v = Viec { khoa: String::new(), loi: cau, ngu, g, nhanh: g.nhanh as f64, cao: g.cao, am: None };
        Ok(self.lam_viec(w.as_ref(), &v).await?.du)
    }
}
