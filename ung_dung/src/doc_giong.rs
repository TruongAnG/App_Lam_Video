//! Đọc giọng cho các cảnh: giao câu cho đội đọc, hoặc lấy lời từ tệp tiếng có sẵn.
use crate::{
    du_lieu as dl, kho,
    may::{Clip, May},
    nen::*,
    tho::{doan, CauDoc},
};
use loi::canh::*;
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet, VecDeque},
    rc::Rc,
    sync::Arc,
};
use tieng::HZ;

#[derive(Default)]
pub struct Doc {
    /// khoá của những câu đang đọc
    dang: HashSet<String>,
    /// tệp tiếng đã giải mã
    tep: HashMap<String, Arc<Vec<f32>>>,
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
    cau: CauDoc,
    am: Option<(String, f32, f32)>,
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
    /// Đã dùng bộ giọng của thứ tiếng này lần nào chưa. Rồi thì sửa lời xong app tự đọc lại câu đó.
    pub fn giong_san(&self, ngu: &str) -> bool {
        self.da_doc.borrow().contains(if ngu == "zh" { "zh" } else { "" })
    }
    /// Mở bộ giọng cho một thứ tiếng (nếu chưa)
    async fn mo_giong(self: &Rc<Self>, ngu: &str) -> Result<(), String> {
        if !self.doi_doc.san(ngu) {
            self.s.tai.set(Some(("Đang mở bộ giọng".into(), -1.0)));
            let r = self.doi_doc.mo(ngu).await;
            self.s.tai.set(None);
            r.map_err(|_| "Phần đọc giọng đã dừng, mở lại app giúp mình".to_string())??;
        }
        self.da_doc.borrow_mut().insert(if ngu == "zh" { "zh" } else { "" });
        Ok(())
    }
    /// Lấy tệp tiếng đã giải mã (giọng người dùng nhập, giọng video mẫu)
    async fn tep_am(&self, ten: &str) -> Result<Arc<Vec<f32>>, String> {
        if let Some(x) = self.doc.borrow().tep.get(ten) {
            return Ok(x.clone());
        }
        let b = if let Some(k) = ten.strip_prefix("kho/") {
            kho::doc("am", k).await.ok_or("Tệp giọng này nằm ở máy khác hoặc đã bị xoá")?
        } else {
            tai_mang(&format!("{ten}.mp3")).await?
        };
        let x = lam_nen(move || Ok::<_, String>(tieng::giai_ma::giai_ma(b)?.ve_hz(HZ).mono())).await??;
        let x = Arc::new(x);
        let mut d = self.doc.borrow_mut();
        if d.tep.len() > 3 {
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
            cau: CauDoc {
                loi: c.loi.trim().to_string(),
                ngu: da.ngu.clone(),
                giong: g.so as usize,
                tron: g.tron.map(|t| t as usize),
                nhanh: (g.nhanh * da.toc_do) as f64,
                cao: g.cao * 2f64.powf(da.cao_do as f64 / 12.0),
            },
            am: c.tep_am(),
        })
    }
    async fn lam_viec(&self, v: Viec) -> Result<Clip, String> {
        let Some((ten, a, b)) = v.am else {
            return self
                .doi_doc
                .doc(v.cau)
                .await
                .map_err(|_| "Phần đọc giọng đã dừng, mở lại app giúp mình".to_string())?;
        };
        let x = self.tep_am(&ten).await?;
        lam_nen(move || {
            let vi = |t: f32| ((t.max(0.0) * HZ as f32) as usize).min(x.len());
            doan(x[vi(a)..vi(b).max(vi(a))].to_vec(), &v.cau.loi, &v.cau.ngu)
        })
        .await
    }
    /// Đọc các cảnh trong danh sách, cảnh nào có rồi thì bỏ qua. Xong hết mới trả về.
    pub async fn doc_canh(self: &Rc<Self>, ds: Vec<usize>) -> Result<(), String> {
        let da = self.s.da.get();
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
        if can_bo {
            if let Err(e) = self.mo_giong(&da.ngu).await {
                let mut d = self.doc.borrow_mut();
                for v in &hang {
                    d.dang.remove(&v.khoa);
                }
                self.s.giong_ban.update(|x| *x += 1);
                return Err(e);
            }
        }
        let hang = Rc::new(RefCell::new(hang));
        let loi: Rc<RefCell<Option<String>>> = Default::default();
        // giao vừa đủ việc cho đội đọc, để bấm Dừng là dừng được ngay
        let mot = || {
            let (me, hang, loi) = (self.clone(), hang.clone(), loi.clone());
            async move {
                loop {
                    let Some(v) = hang.borrow_mut().pop_front() else { break };
                    let khoa = v.khoa.clone();
                    if me.doc.borrow().luot != luot {
                        me.doc.borrow_mut().dang.remove(&khoa);
                        continue;
                    }
                    let r = me.lam_viec(v).await;
                    me.doc.borrow_mut().dang.remove(&khoa);
                    match r {
                        Ok(c) => drop(me.clip.borrow_mut().insert(khoa, Rc::new(c))),
                        Err(e) => *loi.borrow_mut() = Some(e),
                    }
                    me.s.giong_ban.update(|x| *x += 1);
                    me.hen_dong_bo(80);
                }
            }
        };
        futures_util::future::join_all((0..3).map(|_| mot())).await;
        self.don_clip();
        let l = loi.borrow_mut().take();
        if let Some(e) = l {
            return Err(e);
        }
        self.cho_doc(&da).await
    }
    /// Bỏ bớt các câu đã đọc mà video đang mở không dùng nữa, giữ lại chừng năm phút tiếng
    fn don_clip(&self) {
        let da = self.s.da.get();
        let dung: HashSet<String> = (0..da.canh.len()).filter_map(|i| self.khoa_giong(&da, i)).collect();
        let mut c = self.clip.borrow_mut();
        if c.values().map(|x| x.dai).sum::<f32>() > 300.0 {
            c.retain(|k, _| dung.contains(k));
        }
    }
    /// Chờ các câu do lần gọi khác đang đọc
    async fn cho_doc(&self, da: &DuAn) -> Result<(), String> {
        while (0..da.canh.len()).any(|i| self.tt_giong(da, i) == Tt::Dang) {
            cho(120).await;
        }
        Ok(())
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
    ) -> Result<Arc<Vec<f32>>, String> {
        self.mo_giong(&ngu).await?;
        let cau = CauDoc {
            loi: cau,
            ngu,
            giong: g.so as usize,
            tron: g.tron.map(|t| t as usize),
            nhanh: g.nhanh as f64,
            cao: g.cao,
        };
        Ok(self.lam_viec(Viec { khoa: String::new(), cau, am: None }).await?.du)
    }
}
