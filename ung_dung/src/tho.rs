//! Các luồng chạy ngầm: đội vẽ khung hình và đội đọc giọng. Luồng cửa sổ giao việc rồi chờ kết quả,
//! nên app không khựng dù đang vẽ hay đang đọc.
use futures_channel::oneshot::{self, Receiver, Sender};
use giong::{trung::Trung, Giong};
use loi::{canh::*, loi_van, ve};
use std::{
    collections::{HashMap, VecDeque},
    panic::{catch_unwind, AssertUnwindSafe},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU64, AtomicUsize, Ordering::*},
        Arc, Condvar, Mutex, MutexGuard,
    },
    time::{Duration, Instant},
};
use tieng::HZ;

fn khoa<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
/// Việc ngầm nhường cho cửa sổ và các app khác trên máy
#[cfg(windows)]
fn nhuong_may() {
    use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL};
    // SAFETY: tay nắm giả của chính luồng này luôn dùng được
    unsafe {
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
    }
}
#[cfg(not(windows))]
fn nhuong_may() {}

// ---------- vẽ ----------
/// Mỗi ô giữ riêng một bản dựng, để xem, làm hình nhỏ và xuất phim không giẫm chân nhau.
/// Xếp theo thứ tự ưu tiên: hình đang xem được vẽ trước.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum O {
    Xem,
    Mot,
    Xuat,
    Thu,
}
/// Một bản dự án ở một cỡ hình
pub struct Ban {
    so: u64,
    pub da: Arc<DuAn>,
    pub moc: Arc<Vec<Moc>>,
    pub w: i32,
    pub h: i32,
}
impl Ban {
    pub fn moi(da: Arc<DuAn>, moc: Arc<Vec<Moc>>, w: i32, h: i32) -> Arc<Ban> {
        static SO: AtomicU64 = AtomicU64::new(1);
        Arc::new(Ban { so: SO.fetch_add(1, Relaxed), da, moc, w, h })
    }
}
/// Khung hình đã vẽ: RGBA, hoặc NV12 khi vẽ để nén phim
pub struct Khung {
    pub w: usize,
    pub h: usize,
    pub du: Vec<u8>,
}
struct ViecVe {
    o: O,
    ban: Arc<Ban>,
    t: f32,
    nv12: bool,
    gui: Sender<Khung>,
}
#[derive(Default)]
struct HangVe {
    ds: VecDeque<ViecVe>,
    luong: usize,
    ranh: usize,
    dong: bool,
}
#[derive(Default)]
struct ChungVe {
    hang: Mutex<HangVe>,
    co: Condvar,
    toi_da: AtomicUsize,
    dang: AtomicUsize,
}
/// Đội vẽ. Luồng chỉ mở khi có việc, rảnh lâu thì trả lại bộ nhớ.
pub struct DoiVe(Arc<ChungVe>);
/// Rảnh bấy lâu thì bỏ các bản dựng đang giữ
const NGHI_VE: Duration = Duration::from_secs(20);
/// Số luồng vẽ hợp với máy này
pub fn so_luong_ve() -> usize {
    match num_cpus::get() {
        0..=2 => 1,
        3..=4 => 2,
        5..=8 => 3,
        _ => 4,
    }
}
/// Phông cho chữ Hán, nạp khi video cần. Mọi luồng vẽ dùng chung một bản.
static PHONG: Mutex<Vec<&'static [u8]>> = Mutex::new(vec![]);
pub fn them_phong(b: Vec<u8>) {
    khoa(&PHONG).push(Box::leak(b.into_boxed_slice()));
}
fn nap_phong(da_co: &mut usize) {
    let ds = khoa(&PHONG);
    for b in &ds[*da_co..] {
        loi::chu::them_phong_san(b);
    }
    *da_co = ds.len();
}
impl DoiVe {
    pub fn moi(n: usize) -> DoiVe {
        let c = ChungVe::default();
        c.toi_da.store(n.max(1), Relaxed);
        DoiVe(Arc::new(c))
    }
    pub fn so_luong(&self) -> usize {
        self.0.toi_da.load(Relaxed)
    }
    /// Số việc đang vẽ hoặc đang xếp hàng
    pub fn ban(&self) -> usize {
        self.0.dang.load(Relaxed)
    }
    /// Xin một khung tại giây `t`. Người xin bỏ đi (thả đầu nhận) thì việc này được bỏ qua.
    pub fn khung(&self, o: O, ban: &Arc<Ban>, t: f32, nv12: bool) -> Receiver<Khung> {
        let (gui, nhan) = oneshot::channel();
        self.0.dang.fetch_add(1, Relaxed);
        let mut h = khoa(&self.0.hang);
        h.ds.push_back(ViecVe { o, ban: ban.clone(), t, nv12, gui });
        if h.ranh < h.ds.len() && h.luong < self.so_luong() {
            h.luong += 1;
            let c = self.0.clone();
            let mo = std::thread::Builder::new().name("ve".into()).stack_size(4 << 20).spawn(move || c.chay());
            if mo.is_err() {
                h.luong -= 1;
            }
        }
        drop(h);
        self.0.co.notify_one();
        nhan
    }
}
impl Drop for DoiVe {
    fn drop(&mut self) {
        khoa(&self.0.hang).dong = true;
        self.0.co.notify_all();
    }
}
impl ChungVe {
    fn lay(&self, giu: bool) -> Option<Option<ViecVe>> {
        let mut h = khoa(&self.hang);
        let het = Instant::now() + NGHI_VE;
        loop {
            if h.dong {
                return None;
            }
            if let Some(i) = (0..h.ds.len()).min_by_key(|i| (h.ds[*i].o, *i)) {
                return Some(h.ds.remove(i));
            }
            h.ranh += 1;
            let con = het.saturating_duration_since(Instant::now());
            // không giữ gì thì cứ ngủ tới khi có việc
            let hen = if giu { con } else { Duration::from_secs(3600) };
            let (g, r) = self.co.wait_timeout(h, hen).unwrap_or_else(|e| e.into_inner());
            h = g;
            h.ranh -= 1;
            if giu && r.timed_out() {
                return Some(None);
            }
        }
    }
    fn chay(&self) {
        nhuong_may();
        let mut may: HashMap<O, (u64, ve::May)> = HashMap::new();
        let mut phong = 0;
        while let Some(v) = self.lay(!may.is_empty()) {
            let Some(v) = v else {
                may.clear();
                continue;
            };
            if !v.gui.is_canceled() {
                nap_phong(&mut phong);
                let r = catch_unwind(AssertUnwindSafe(|| {
                    if may.get(&v.o).is_none_or(|m| m.0 != v.ban.so) {
                        // bỏ bản cũ trước rồi mới dựng bản mới, để không giữ hai bản cùng lúc
                        may.remove(&v.o);
                        let b = &v.ban;
                        may.insert(v.o, (b.so, ve::May::moi((*b.da).clone(), (*b.moc).clone(), b.w, b.h)));
                    }
                    let g = may.get_mut(&v.o)?.1.ve(v.t);
                    let (w, h) = (g.w as usize, g.h as usize);
                    let du = if v.nv12 { crate::phim::nv12(g.pm.data(), w, h) } else { g.pm.data().to_vec() };
                    Some(Khung { w, h, du })
                }));
                match r {
                    Ok(Some(k)) => drop(v.gui.send(k)),
                    _ => drop(may.remove(&v.o)),
                }
                if matches!(v.o, O::Mot) {
                    may.remove(&O::Mot);
                }
            }
            self.dang.fetch_sub(1, Relaxed);
        }
    }
}

// ---------- đọc giọng ----------
/// Lời đọc đã thành tiếng
pub struct Doan {
    pub du: Arc<Vec<f32>>,
    pub dai: f32,
    pub tu: Vec<Tu>,
    pub mieng: Vec<f32>,
}
/// Tính mốc từng từ và nhịp mở miệng cho một đoạn tiếng
pub fn doan(x: Vec<f32>, loi: &str, ngu: &str) -> Doan {
    let dai = x.len() as f32 / HZ as f32;
    let tu = loi_van::moc_tu(loi, ngu, Some((&x, HZ as f32)), dai);
    let mieng = loi_van::mieng(&x, HZ as f32);
    Doan { du: Arc::new(x), dai, tu, mieng }
}
#[derive(Clone)]
pub struct CauDoc {
    pub loi: String,
    pub ngu: String,
    pub giong: usize,
    pub tron: Option<usize>,
    pub nhanh: f64,
    pub cao: f64,
}
/// Số vòng làm mịn khi đọc: nhiều hơn thì đẹp hơn nhưng lâu hơn
const VONG: usize = 5;
enum ViecDoc {
    Mo(bool, Sender<Result<(), String>>),
    Doc(CauDoc, Sender<Result<Doan, String>>),
}
#[derive(Default)]
struct HangDoc {
    ds: VecDeque<ViecDoc>,
    luong: usize,
    ranh: usize,
    dong: bool,
    latin: Option<Arc<Giong>>,
    trung: Option<Arc<Trung>>,
    /// lần cuối dùng tới bộ giọng
    luc: Option<Instant>,
}
struct ChungDoc {
    trang: PathBuf,
    hang: Mutex<HangDoc>,
    co: Condvar,
    nap: Mutex<()>,
    toi_da: usize,
    nghi: Duration,
}
/// Đội đọc giọng. Bộ giọng nặng vài trăm MB trong bộ nhớ nên chỉ mở khi cần, rảnh một lúc thì cất đi.
pub struct DoiDoc(Arc<ChungDoc>);
impl DoiDoc {
    /// `it_ram` là máy ít bộ nhớ: đọc từng câu một và cất bộ giọng sớm
    pub fn moi(trang: PathBuf, it_ram: bool) -> DoiDoc {
        let toi_da = if it_ram || num_cpus::get() < 4 { 1 } else { 2 };
        let nghi = Duration::from_secs(if it_ram { 90 } else { 300 });
        DoiDoc(Arc::new(ChungDoc {
            trang,
            hang: Default::default(),
            co: Condvar::new(),
            nap: Mutex::new(()),
            toi_da,
            nghi,
        }))
    }
    pub fn san(&self, ngu: &str) -> bool {
        let h = khoa(&self.0.hang);
        if ngu == "zh" {
            h.trung.is_some()
        } else {
            h.latin.is_some()
        }
    }
    /// Cất bộ giọng ngay, để nhường bộ nhớ cho việc khác
    pub fn cat(&self) {
        let mut h = khoa(&self.0.hang);
        (h.latin, h.trung) = (None, None);
    }
    fn gui(&self, v: ViecDoc) {
        let mut h = khoa(&self.0.hang);
        h.ds.push_back(v);
        if h.ranh < h.ds.len() && h.luong < self.0.toi_da {
            h.luong += 1;
            let c = self.0.clone();
            if std::thread::Builder::new().name("doc".into()).stack_size(8 << 20).spawn(move || c.chay()).is_err() {
                h.luong -= 1;
            }
        }
        drop(h);
        self.0.co.notify_one();
    }
    /// Mở bộ giọng của một thứ tiếng
    pub fn mo(&self, ngu: &str) -> Receiver<Result<(), String>> {
        let (g, n) = oneshot::channel();
        self.gui(ViecDoc::Mo(ngu == "zh", g));
        n
    }
    pub fn doc(&self, v: CauDoc) -> Receiver<Result<Doan, String>> {
        let (g, n) = oneshot::channel();
        self.gui(ViecDoc::Doc(v, g));
        n
    }
}
impl Drop for DoiDoc {
    fn drop(&mut self) {
        khoa(&self.0.hang).dong = true;
        self.0.co.notify_all();
    }
}
/// Mở các tệp nén của một bộ giọng đi kèm app
fn doc_bo(d: &Path) -> Result<HashMap<String, Vec<u8>>, String> {
    use std::io::Write;
    let hong = |e: &dyn std::fmt::Display| format!("Bộ giọng của app bị thiếu hoặc hỏng ({e}). Cài lại app giúp mình");
    let t = std::fs::read(d.join("muc_luc.json")).map_err(|e| hong(&e))?;
    let muc: serde_json::Value = serde_json::from_slice(&t).map_err(|e| hong(&e))?;
    let ds = muc["muc"].as_array().cloned().unwrap_or_default();
    std::thread::scope(|s| {
        let viec: Vec<_> = ds
            .iter()
            .map(|x| {
                s.spawn(move || -> Result<(String, Vec<u8>), String> {
                    let ten = x["ten"].as_str().unwrap_or("").to_string();
                    let mut g = flate2::write::GzDecoder::new(Vec::with_capacity(x["co"].as_u64().unwrap_or(0) as usize));
                    for t in x["tep"].as_array().into_iter().flatten() {
                        let b = std::fs::read(d.join(t[0].as_str().unwrap_or(""))).map_err(|e| hong(&e))?;
                        // trong bản tải về các khúc đã bỏ vỏ, trong mã nguồn thì chưa
                        g.write_all(giong::goi::mo(&b).unwrap_or(&b)).map_err(|e| hong(&e))?;
                    }
                    Ok((ten, g.finish().map_err(|e| hong(&e))?))
                })
            })
            .collect();
        viec.into_iter().map(|v| v.join().unwrap_or_else(|_| Err(hong(&"luồng dừng")))).collect()
    })
}
impl ChungDoc {
    fn latin(&self) -> Result<Arc<Giong>, String> {
        let _g = khoa(&self.nap);
        if let Some(g) = khoa(&self.hang).latin.clone() {
            return Ok(g);
        }
        let mut b = doc_bo(&self.trang.join("giong"))?;
        let mut l = |k: &str| b.remove(k).ok_or(format!("Bộ giọng thiếu phần {k}. Cài lại app giúp mình"));
        let (a, c, d, e, f, h) = (
            l("duration_predictor")?,
            l("text_encoder")?,
            l("vector_estimator")?,
            l("vocoder")?,
            l("idx")?,
            l("voice")?,
        );
        let g = Arc::new(Giong::nap(a, c, d, e, &f, &h)?);
        khoa(&self.hang).latin = Some(g.clone());
        Ok(g)
    }
    fn trung(&self) -> Result<Arc<Trung>, String> {
        let _g = khoa(&self.nap);
        if let Some(g) = khoa(&self.hang).trung.clone() {
            return Ok(g);
        }
        let mut b = doc_bo(&self.trang.join("giong_trung"))?;
        let mut l = |k: &str| b.remove(k).ok_or(format!("Bộ giọng thiếu phần {k}. Cài lại app giúp mình"));
        let (m, t, d, g) = (l("model")?, l("tokens")?, l("lexicon")?, l("voices")?);
        let g = Arc::new(Trung::nap(m, &String::from_utf8_lossy(&t), &String::from_utf8_lossy(&d), &g)?);
        khoa(&self.hang).trung = Some(g.clone());
        Ok(g)
    }
    fn lay(&self) -> Option<Option<ViecDoc>> {
        let mut h = khoa(&self.hang);
        loop {
            if h.dong {
                return None;
            }
            if let Some(v) = h.ds.pop_front() {
                h.luc = Some(Instant::now());
                return Some(Some(v));
            }
            let co = h.latin.is_some() || h.trung.is_some();
            if co && h.luc.is_some_and(|l| l.elapsed() >= self.nghi) {
                (h.latin, h.trung) = (None, None);
                continue;
            }
            h.ranh += 1;
            let hen = if co { Duration::from_secs(10) } else { Duration::from_secs(3600) };
            h = self.co.wait_timeout(h, hen).unwrap_or_else(|e| e.into_inner()).0;
            h.ranh -= 1;
        }
    }
    fn chay(&self) {
        nhuong_may();
        while let Some(v) = self.lay() {
            match v {
                Some(ViecDoc::Mo(trung, g)) => {
                    let _ = g.send(if trung { self.trung().map(|_| ()) } else { self.latin().map(|_| ()) });
                }
                Some(ViecDoc::Doc(v, g)) if !g.is_canceled() => {
                    let r = catch_unwind(AssertUnwindSafe(|| self.doc(&v)));
                    let _ = g.send(r.unwrap_or_else(|_| Err("Giọng đọc bị hỏng giữa chừng, thử lại giúp mình".into())));
                }
                _ => {}
            }
            khoa(&self.hang).luc = Some(Instant::now());
        }
    }
    /// Đọc lời của một cảnh, trả về sóng âm và mốc từng từ
    fn doc(&self, v: &CauDoc) -> Result<Doan, String> {
        let (nhanh, cao) = (v.nhanh.clamp(0.5, 2.5) as f32, v.cao.clamp(0.6, 1.6));
        let hat = loi::nhip::bam_chu(&v.loi) as u64;
        let nhanh = nhanh / cao as f32;
        let mut x: Vec<f32> = vec![];
        for (i, c) in loi_van::tach_cau(&v.loi).iter().enumerate() {
            if i > 0 {
                x.extend(vec![0.0; (HZ as f32 * 0.16) as usize]);
            }
            let y = if v.ngu == "zh" {
                tieng::giai_ma::doi_hz(&self.trung()?.doc(c, v.giong, nhanh)?, giong::trung::HZ as u32, HZ)
            } else {
                let g = self.latin()?;
                let c = loi_van::chuan_doc(c, &v.ngu);
                let a = &g.chat[v.giong % g.chat.len()];
                let chat = match v.tron {
                    Some(b) => a.tron(&g.chat[b % g.chat.len()], 0.5),
                    None => a.clone(),
                };
                g.doc(&c, &v.ngu, &chat, VONG, nhanh, hat)?
            };
            x.extend(tieng::giai_ma::cat_im(&y, HZ, 0.05));
        }
        if (cao - 1.0).abs() > 0.005 {
            x = tieng::giai_ma::doi_nhip(&x, cao);
        }
        Ok(doan(x, &v.loi, &v.ngu))
    }
}

/// Đặt hình riêng của dự án vào kho hình chung: SVG do AI vẽ, hoặc ảnh RGBA của người dùng
pub fn dat_hinh_rieng(ma: &str, ten: &str, svg: &str, anh: Option<image::RgbaImage>) {
    let Some(a) = anh else {
        if let Some(h) = loi::hinh::doc_svg(ma, ten, svg) {
            loi::hinh::dat(h);
        }
        return;
    };
    let (w, h) = (a.width() as i32, a.height() as i32);
    let mut t = loi::tam::Tam::moi(w, h);
    for (d, s) in t.pm.data_mut().as_chunks_mut::<4>().0.iter_mut().zip(a.as_chunks::<4>().0) {
        let f = |v: u8| ((v as u32 * s[3] as u32 + 127) / 255) as u8;
        *d = [f(s[0]), f(s[1]), f(s[2]), s[3]];
    }
    loi::hinh::dat(loi::hinh::Hinh {
        ma: ma.into(),
        ten: ten.into(),
        w: 32.0,
        h: 32.0 * h as f32 / w.max(1) as f32,
        manh: vec![],
        anh: Some(t),
    });
}
