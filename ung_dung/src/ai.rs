//! Phía cửa sổ của phần AI: hỏi, xem tình trạng, nối khoá. Việc gọi mạng nằm ở `hang.rs` và luôn chạy ngoài luồng cửa sổ.
pub use crate::hoi::*;
use crate::{hang, nen::*};
use base64::Engine;
use nao::Vai;
use serde::Deserialize;
use std::{
    cell::{Cell, RefCell},
    sync::{
        atomic::{AtomicBool, Ordering::*},
        Arc,
    },
};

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
/// App đang có những AI nào
#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct Noi {
    pub gemini: bool,
    pub groq: bool,
    pub openrouter: bool,
    /// số khoá FPT đã nối
    pub fpt: usize,
    pub zai: bool,
    pub mau_gemini: String,
    pub mau_groq: String,
    /// hãng vừa báo khoá không dùng được nữa
    pub khoa_hong: Option<String>,
    /// AI sẽ trả lời câu tới; trống là chưa có AI nào
    pub dang: String,
    pub anh: bool,
    pub mien_phi: MienPhi,
    pub trong_may: TrongMay,
    pub chi_may: bool,
    /// con người dùng chọn gọi trước, trống là để app tự chọn
    pub dung_truoc: String,
}
/// Lần tìm AI lúc mở app đã xong chưa; chưa xong thì chưa được nói là không có AI
static DA_TIM: AtomicBool = AtomicBool::new(false);
thread_local! {
    static A: RefCell<Option<Arc<hang::Ai>>> = const { RefCell::new(None) };
    static NOI: RefCell<Option<RwSignal<Noi>>> = const { RefCell::new(None) };
    /// số câu đang hỏi
    static DANG: Cell<u32> = const { Cell::new(0) };
    /// AI vừa trả lời xong
    static VUA: RefCell<String> = const { RefCell::new(String::new()) };
}
fn may() -> Option<Arc<hang::Ai>> {
    A.with(|a| a.borrow().clone())
}
/// Các lượt hỏi AI miễn phí kể từ `tu`, để biết chậm ở đâu
pub fn cac_luot(tu: std::time::Instant) -> Vec<String> {
    may().map_or(vec![], |a| a.cac_luot(tu))
}
/// Bật phần AI và đi tìm các AI miễn phí
pub fn mo(a: Arc<hang::Ai>, noi: RwSignal<Noi>) {
    let b = a.clone();
    std::thread::spawn(move || {
        b.tim_ai(false);
        DA_TIM.store(true, Release);
    });
    A.with(|x| *x.borrow_mut() = Some(a));
    NOI.with(|x| *x.borrow_mut() = Some(noi));
    lam_moi();
    // đang tìm hay đang tải thì xem luôn tay, còn lại thì thưa cho nhẹ máy
    spawn_local(async {
        loop {
            let ban = !DA_TIM.load(Acquire) || noi_().mien_phi.dang || matches!(noi_().trong_may.tt.as_str(), "tai" | "kiem");
            cho(if ban { 700 } else { 5000 }).await;
            lam_moi();
        }
    });
}
fn lam_moi() {
    let (Some(a), Some(s)) = (may(), NOI.with(|n| *n.borrow())) else { return };
    let da_tim = DA_TIM.load(Acquire);
    let n: Noi = serde_json::from_value(a.tinh_trang()).unwrap_or_default();
    let c = if !n.dang.is_empty() {
        CoAi::Co { tim: true, anh: n.anh }
    } else if n.mien_phi.dang || !da_tim {
        // lần đầu mở app, đang đi tìm AI thì chưa vội nói là không có
        CoAi::ChuaRo
    } else {
        CoAi::Khong
    };
    // chỉ báo khi có gì đổi, không thì cửa sổ cứ phải vẽ lại
    if co_ai() != c {
        dat_co_ai(c);
    }
    if s.with(|cu| *cu != n) {
        s.set(n);
    }
}
fn noi_() -> Noi {
    NOI.with(|n| *n.borrow()).map(|n| n.get()).unwrap_or_default()
}
pub fn vua_tra_loi() -> String {
    VUA.with(|v| v.borrow().clone())
}
/// Đây là bản cài trên máy
pub fn ban_tai_ve() -> bool {
    true
}
/// Tên AI đang dùng, để nói cho đúng trong lời báo
pub fn ten() -> String {
    Some(noi_().dang).filter(|d| !d.is_empty()).unwrap_or("AI".into())
}
/// Muốn dùng phần AI thì phải làm gì
pub fn can_gi() -> &'static str {
    "cần có AI trước"
}

/// Nút dừng cho một chuỗi lần hỏi
#[derive(Clone)]
pub struct Huy(Arc<AtomicBool>);
impl Huy {
    pub fn moi() -> Huy {
        Huy(Default::default())
    }
    pub fn dung(&self) {
        self.0.store(true, Release)
    }
    pub fn da_dung(&self) -> bool {
        self.0.load(Acquire)
    }
}
fn doi_loi(e: hang::Loi) -> LoiAi {
    loi_tu(e.ma, e.het_luot, e.cho, &e.chu)
}
/// Hỏi một lượt; bận hay hỏng thì phần chung lo việc hỏi lại
pub async fn hoi_mot(h: &Hoi, lan: u32, dan: Option<Nghe>) -> Result<Dap, LoiAi> {
    struct Bot;
    impl Drop for Bot {
        fn drop(&mut self) {
            DANG.set(DANG.get() - 1);
        }
    }
    let dung = || Err(LoiAi::moi("aborted", "Đã dừng"));
    let a = may().ok_or_else(|| loi_tu("chua_noi", false, 0.0, ""))?;
    // gói miễn phí không cho hỏi dồn
    while DANG.get() >= 3 {
        cho(120).await;
        if h.dung() {
            return dung();
        }
    }
    DANG.set(DANG.get() + 1);
    let _bot = Bot;
    let so = (ngau_nhien() * 9e15) as u64;
    let q = hang::Hoi {
        loi: h.loi.clone(),
        anh: h
            .anh
            .iter()
            .map(|a| (a.loai.to_string(), base64::engine::general_purpose::STANDARD.encode(&*a.du)))
            .collect(),
        kho: h.kho,
        tim: h.tim,
        moi: h.moi,
        soat: h.soat,
        nhe: h
            .nhe
            .iter()
            .map(|(v, t)| {
                let v = match *v {
                    "dan" => Vai::Dan,
                    "ai" => Vai::Ai,
                    _ => Vai::Nguoi,
                };
                (v, t.clone())
            })
            .collect(),
        so,
        lan: lan as u64,
    };
    let (a2, huy) = (a.clone(), h.huy.clone());
    let mut viec = Box::pin(lam_nen(move || a2.hoi(&q, &|| !huy.as_ref().is_some_and(Huy::da_dung))));
    // vừa chờ vừa xem người dùng có bấm dừng không, và AI trong máy viết tới đâu
    let r = loop {
        match futures_util::future::select(viec, Box::pin(cho(300))).await {
            futures_util::future::Either::Left((r, _)) => break r,
            futures_util::future::Either::Right((_, con)) => viec = con,
        }
        if h.dung() {
            return dung();
        }
        if let (Some(d), false) = (&dan, h.nhe.is_empty()) {
            if let Some(t) = a.trong_may.dang_viet(so).filter(|t| !t.is_empty()) {
                (d.borrow_mut())(t);
            }
        }
    };
    // con nào vừa hết lượt thì nút AI ở góc trên phải đổi tên theo
    lam_moi();
    if h.dung() {
        return dung();
    }
    let d = r.map_err(|e| LoiAi::moi("khac", &e))?.map_err(doi_loi)?;
    VUA.with(|v| *v.borrow_mut() = d.ai);
    Ok(Dap { chu: d.chu, nguon: d.nguon, cut: d.cut, may: d.may })
}

/// Sai phần AI làm một việc ở luồng khác rồi cập nhật lại tình trạng
async fn sai(f: impl FnOnce(&hang::Ai) -> Result<(), hang::Loi> + Send + 'static) -> Result<(), String> {
    let a = may().ok_or("Phần AI chưa bật")?;
    let r = lam_nen(move || f(&a)).await?;
    lam_moi();
    r.map_err(|e| doi_loi(e).chu)
}
/// Nối một hãng AI bằng khoá của người dùng; khoá rỗng là bỏ nối
pub async fn noi_khoa(hang: &'static str, khoa: String) -> Result<(), String> {
    sai(move |a| {
        a.noi_khoa(hang, &khoa)?;
        if !khoa.is_empty() {
            a.tim_noi(hang);
        }
        Ok(())
    })
    .await
}
/// Đi tìm lại các AI miễn phí
pub async fn tim_ai() -> Result<(), String> {
    sai(|a| {
        a.tim_ai(true);
        Ok(())
    })
    .await
}
/// Tìm lại rồi chờ tới khi thử xong hết. `nghe` nhận số con đã thử và tổng số.
pub async fn tim_ai_xong(nghe: impl Fn(&MienPhi)) -> Result<MienPhi, String> {
    tim_ai().await?;
    loop {
        let m = noi_().mien_phi;
        if !m.dang {
            return Ok(m);
        }
        nghe(&m);
        cho(500).await;
        lam_moi();
    }
}
/// Con được gọi trước mọi con khác; trống là để app tự chọn
pub async fn dung_truoc(con: String) -> Result<(), String> {
    sai(move |a| a.dat_dung_truoc(&con)).await
}
pub async fn chi_may(co: bool) -> Result<(), String> {
    sai(move |a| a.dat_chi_may(co)).await
}
/// AI trong máy: tải về, dừng tải, xoá đi
#[derive(Clone, Copy, PartialEq)]
pub enum ViecMay {
    Tai,
    Dung,
    Xoa,
}
pub async fn ai_trong_may(v: ViecMay) -> Result<(), String> {
    sai(move |a| {
        match v {
            ViecMay::Tai => a.trong_may.tai(),
            ViecMay::Dung => a.trong_may.dung_tai(),
            ViecMay::Xoa => {
                a.trong_may.xoa()?;
                a.dat_chi_may(false)?;
            }
        }
        Ok(())
    })
    .await
}
/// Đọc các link trong lời của người dùng. Trả về các trang, và các link không đọc được kèm lý do.
pub async fn doc_link(s: &str, huy: &Huy) -> (Vec<Trang>, Vec<String>) {
    let Some(a) = may() else { return (vec![], vec![]) };
    let kq = futures_util::future::join_all(link_trong(s).into_iter().map(|l| {
        let a = a.clone();
        async move {
            let l2 = l.clone();
            lam_nen(move || a.doc_link(&l2)).await.and_then(|r| r).map_err(|e| format!("{l}: {e}"))
        }
    }))
    .await;
    let (mut trang, mut hong) = (vec![], vec![]);
    if huy.da_dung() {
        return (trang, hong);
    }
    for r in kq {
        match r {
            Ok(t) => trang.push(Trang { ten: t.ten, link: t.link, chu: t.chu }),
            Err(e) => hong.push(e),
        }
    }
    (trang, hong)
}
/// Hôm nay theo giờ của máy, dạng 23/12/2026
pub fn hom_nay() -> String {
    let (n, t, d) = ngay_may(bay_gio());
    format!("{d:02}/{t:02}/{n}")
}
