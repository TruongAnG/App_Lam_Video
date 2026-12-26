//! Nền của app: tín hiệu cho giao diện, việc chạy xen kẽ trên luồng cửa sổ, việc nặng đưa ra luồng khác,
//! đồng hồ, và chỗ ghi nhớ nhỏ. Cả app chỉ có một luồng đụng vào trạng thái, các luồng khác chỉ nhận việc rồi trả kết quả.
use eframe::egui;
use futures_channel::oneshot;
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    future::Future,
    path::{Path, PathBuf},
    pin::Pin,
    rc::Rc,
    sync::{
        atomic::{AtomicBool, Ordering::*},
        mpsc, Arc, OnceLock,
    },
    task::{Context, Poll, Wake, Waker},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

// ---------- tín hiệu ----------
/// Một ô nhớ sống suốt đời app; đổi giá trị thì cửa sổ vẽ lại. Chép tay thoải mái vì chỉ là một con trỏ.
/// Người đọc cầm một bản chụp, nên đang xem mà có chỗ khác sửa cũng không vướng nhau.
pub struct RwSignal<T: 'static>(&'static RefCell<Rc<T>>);
impl<T> Clone for RwSignal<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for RwSignal<T> {}
impl<T: 'static> RwSignal<T> {
    pub fn new(v: T) -> Self {
        RwSignal(Box::leak(Box::new(RefCell::new(Rc::new(v)))))
    }
    /// Bản chụp lúc này, lấy ra gần như không tốn gì
    pub fn xem(&self) -> Rc<T> {
        self.0.borrow().clone()
    }
    pub fn get(&self) -> T
    where
        T: Clone,
    {
        T::clone(&self.xem())
    }
    pub fn get_untracked(&self) -> T
    where
        T: Clone,
    {
        self.get()
    }
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        f(&self.xem())
    }
    pub fn with_untracked<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        self.with(f)
    }
    pub fn set(&self, v: T) {
        drop(self.0.replace(Rc::new(v)));
        ve_lai();
    }
    pub fn update(&self, f: impl FnOnce(&mut T))
    where
        T: Clone,
    {
        f(Rc::make_mut(&mut self.0.borrow_mut()));
        ve_lai();
    }
}

// ---------- việc chạy xen kẽ trên luồng cửa sổ ----------
type Tuong = Pin<Box<dyn Future<Output = ()>>>;
struct Co {
    can: AtomicBool,
    ctx: Option<egui::Context>,
}
impl Wake for Co {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref()
    }
    fn wake_by_ref(self: &Arc<Self>) {
        if !self.can.swap(true, AcqRel) {
            if let Some(c) = &self.ctx {
                c.request_repaint();
            }
        }
    }
}
struct Viec {
    f: Tuong,
    co: Arc<Co>,
    goi: Waker,
}
thread_local! {
    static CTX: RefCell<Option<egui::Context>> = const { RefCell::new(None) };
    static VIEC: RefCell<Vec<Viec>> = const { RefCell::new(vec![]) };
    static MOI: RefCell<Vec<Viec>> = const { RefCell::new(vec![]) };
    /// những việc đang chờ khung hình tới
    static NHIP: RefCell<Vec<Waker>> = const { RefCell::new(vec![]) };
}
/// Gắn với cửa sổ, để việc nào xong thì cửa sổ tự vẽ lại
pub fn dat_ctx(c: &egui::Context) {
    CTX.with(|x| *x.borrow_mut() = Some(c.clone()));
}
pub fn ctx() -> Option<egui::Context> {
    CTX.with(|c| c.borrow().clone())
}
pub fn ve_lai() {
    CTX.with(|c| {
        if let Some(c) = c.borrow().as_ref() {
            c.request_repaint()
        }
    });
}
pub fn spawn_local(f: impl Future<Output = ()> + 'static) {
    let co = Arc::new(Co { can: AtomicBool::new(true), ctx: ctx() });
    let goi = Waker::from(co.clone());
    MOI.with(|m| m.borrow_mut().push(Viec { f: Box::pin(f), co, goi }));
    ve_lai();
}
/// Chạy mọi việc đã được đánh thức. Gọi ở đầu mỗi nhịp của cửa sổ, kể cả lúc cửa sổ bị thu nhỏ.
pub fn chay_viec() {
    for w in NHIP.take() {
        w.wake();
    }
    for _ in 0..64 {
        let mut ds = VIEC.take();
        ds.append(&mut MOI.take());
        let mut co_chay = false;
        ds.retain_mut(|v| {
            if !v.co.can.swap(false, AcqRel) {
                return true;
            }
            co_chay = true;
            v.f.as_mut().poll(&mut Context::from_waker(&v.goi)).is_pending()
        });
        VIEC.replace(ds);
        if !co_chay && MOI.with(|m| m.borrow().is_empty()) {
            return;
        }
    }
    ve_lai();
}
struct Nhuong(bool);
impl Future for Nhuong {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<()> {
        if self.0 {
            return Poll::Ready(());
        }
        self.0 = true;
        NHIP.with(|n| n.borrow_mut().push(cx.waker().clone()));
        ve_lai();
        Poll::Pending
    }
}
/// Chờ tới khung hình sau của cửa sổ
pub async fn nhuong() {
    Nhuong(false).await
}
/// Đưa một việc nặng ra luồng riêng rồi chờ kết quả
pub async fn lam_nen<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Result<T, String> {
    let (g, n) = oneshot::channel();
    std::thread::Builder::new()
        .name("viec".into())
        .spawn(move || drop(g.send(f())))
        .map_err(|e| format!("Máy không mở thêm được luồng: {e}"))?;
    n.await.map_err(|_| "Một việc chạy ngầm bị hỏng giữa chừng".to_string())
}

// ---------- đồng hồ ----------
struct Cho {
    het: Instant,
    goi: Option<Waker>,
}
/// Một luồng giữ mọi lời hẹn; tới giờ thì đánh thức việc đang chờ, không phụ thuộc cửa sổ đang hiện hay ẩn
fn hen() -> &'static mpsc::Sender<(Instant, Waker)> {
    static HEN: OnceLock<mpsc::Sender<(Instant, Waker)>> = OnceLock::new();
    HEN.get_or_init(|| {
        let (g, n) = mpsc::channel::<(Instant, Waker)>();
        let _ = std::thread::Builder::new().name("dong_ho".into()).spawn(move || {
            let mut ds: Vec<(Instant, Waker)> = vec![];
            loop {
                let nay = Instant::now();
                for (_, w) in ds.extract_if(.., |x| x.0 <= nay) {
                    w.wake();
                }
                let r = match ds.iter().map(|x| x.0).min() {
                    Some(t) => n.recv_timeout(t.saturating_duration_since(nay)),
                    None => n.recv().map_err(|_| mpsc::RecvTimeoutError::Disconnected),
                };
                match r {
                    Ok(x) => ds.push(x),
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                    Err(mpsc::RecvTimeoutError::Disconnected) => return,
                }
            }
        });
        g
    })
}
impl Future for Cho {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<()> {
        if Instant::now() >= self.het {
            return Poll::Ready(());
        }
        if !self.goi.as_ref().is_some_and(|w| w.will_wake(cx.waker())) {
            self.goi = Some(cx.waker().clone());
            let _ = hen().send((self.het, cx.waker().clone()));
        }
        Poll::Pending
    }
}
pub async fn cho(ms: i32) {
    Cho { het: Instant::now() + Duration::from_millis(ms.max(0) as u64), goi: None }.await
}
/// Mili giây kể từ lúc mở app
pub fn gio() -> f64 {
    static DAU: OnceLock<Instant> = OnceLock::new();
    DAU.get_or_init(Instant::now).elapsed().as_secs_f64() * 1000.0
}
/// Mili giây kể từ năm 1970
pub fn bay_gio() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64)
}
/// Giờ của máy lệch giờ quốc tế bao nhiêu phút (Việt Nam là 420)
#[cfg(windows)]
fn lech_gio() -> i64 {
    use windows_sys::Win32::System::Time::{GetTimeZoneInformation, TIME_ZONE_INFORMATION};
    // SAFETY: Windows ghi đầy cấu trúc này trước khi trả về; hỏng thì mọi trường vẫn là 0
    unsafe {
        let mut t: TIME_ZONE_INFORMATION = std::mem::zeroed();
        let mua = GetTimeZoneInformation(&mut t);
        -(t.Bias + if mua == 2 { t.DaylightBias } else { t.StandardBias }) as i64
    }
}
#[cfg(not(windows))]
fn lech_gio() -> i64 {
    0
}
/// Năm, tháng, ngày theo giờ của máy, từ số mili giây kể từ năm 1970
pub fn ngay_may(ms: f64) -> (i64, u32, u32) {
    ngay_tu(((ms / 60_000.0) as i64 + lech_gio()).div_euclid(1440))
}
/// Đổi số ngày kể từ 1/1/1970 ra năm, tháng, ngày
fn ngay_tu(so: i64) -> (i64, u32, u32) {
    let z = so + 719_468;
    let ky = z.div_euclid(146_097);
    let n = z.rem_euclid(146_097);
    let nam = (n - n / 1460 + n / 36_524 - n / 146_096) / 365;
    let ng = n - (365 * nam + nam / 4 - nam / 100);
    let t = (5 * ng + 2) / 153;
    let thang = if t < 10 { t + 3 } else { t - 9 } as u32;
    (nam + ky * 400 + i64::from(thang <= 2), thang, (ng - (153 * t + 2) / 5 + 1) as u32)
}
/// Số ngẫu nhiên từ 0 tới 1
pub fn ngau_nhien() -> f64 {
    use std::hash::{BuildHasher, Hasher};
    let x = std::collections::hash_map::RandomState::new().build_hasher().finish();
    (x >> 11) as f64 / (1u64 << 53) as f64
}

// ---------- tệp của app và chỗ để dữ liệu ----------
#[derive(Clone, Default)]
struct Noi {
    trang: PathBuf,
    du_lieu: PathBuf,
}
thread_local! {
    static NOI: RefCell<Noi> = const { RefCell::new(Noi { trang: PathBuf::new(), du_lieu: PathBuf::new() }) };
    static NHO: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    static NHO_CHUA_GHI: Cell<bool> = const { Cell::new(false) };
}
/// `trang` là thư mục hình, nhạc, giọng đi kèm app; `du_lieu` là nơi để video và cài đặt của người dùng
pub fn dat_noi(trang: &Path, du_lieu: &Path) {
    NOI.with(|n| *n.borrow_mut() = Noi { trang: trang.into(), du_lieu: du_lieu.into() });
    let cu = std::fs::read_to_string(du_lieu.join("nho.json")).ok().and_then(|t| serde_json::from_str(&t).ok());
    NHO.with(|n| *n.borrow_mut() = cu.unwrap_or_default());
}
pub fn trang() -> PathBuf {
    NOI.with(|n| n.borrow().trang.clone())
}
pub fn du_lieu() -> PathBuf {
    NOI.with(|n| n.borrow().du_lieu.clone())
}
pub async fn tai_mang(duong: &str) -> Result<Vec<u8>, String> {
    let (p, ten) = (trang().join(duong), duong.to_string());
    lam_nen(move || std::fs::read(p).map_err(|e| format!("Thiếu tệp {ten} của app ({e}). Cài lại app giúp mình"))).await?
}
pub async fn tai_chu(duong: &str) -> Result<String, String> {
    String::from_utf8(tai_mang(duong).await?).map_err(|_| format!("Tệp {duong} của app bị hỏng. Cài lại app giúp mình"))
}
/// Ghi một tệp sao cho mất điện giữa chừng vẫn còn bản cũ nguyên vẹn
pub fn ghi_chac(p: &Path, b: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tam = p.with_extension("tam");
    let mut f = std::fs::File::create(&tam)?;
    f.write_all(b)?;
    f.sync_all()?;
    drop(f);
    std::fs::rename(&tam, p)
}
/// Ghi nhớ nhỏ, chỉ để tiện: mất cũng không sao
pub fn nho(k: &str) -> Option<String> {
    NHO.with(|n| n.borrow().get(k).cloned())
}
pub fn ghi_nho(k: &str, v: &str) {
    if NHO.with(|n| n.borrow_mut().insert(k.into(), v.into()).as_deref() == Some(v)) || NHO_CHUA_GHI.replace(true) {
        return;
    }
    spawn_local(async {
        cho(500).await;
        ghi_nho_ngay();
    });
}
/// Ghi ngay ra đĩa, dùng lúc đóng app
pub fn ghi_nho_ngay() {
    if NHO_CHUA_GHI.replace(false) {
        let t = NHO.with(|n| serde_json::to_vec(&*n.borrow()).unwrap_or_default());
        let _ = ghi_chac(&du_lieu().join("nho.json"), &t);
    }
}
/// Đọc và ghi một mẩu chữ trong ngăn «khac» của kho
pub async fn kho_chu(khoa: &str) -> Option<String> {
    String::from_utf8(crate::kho::doc("khac", khoa).await?).ok()
}
pub async fn ghi_kho_chu(khoa: &str, v: &str) {
    let _ = crate::kho::ghi("khac", khoa, v.as_bytes().to_vec()).await;
}

/// Ảnh đã nén, để gửi cho AI xem
#[derive(Clone, PartialEq)]
pub struct Anh {
    pub loai: &'static str,
    pub du: Arc<Vec<u8>>,
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn ngay_thang() {
        assert_eq!(ngay_tu(0), (1970, 1, 1));
        assert_eq!(ngay_tu(20_813), (2026, 12, 26));
        assert_eq!(ngay_tu(19_782), (2024, 2, 29));
    }
    fn chay_toi(xong: impl Fn() -> bool, giay: u64) -> bool {
        let het = Instant::now() + Duration::from_secs(giay);
        while !xong() {
            if Instant::now() > het {
                return false;
            }
            chay_viec();
            std::thread::sleep(Duration::from_millis(2));
        }
        true
    }
    #[test]
    fn viec_xen_ke() {
        let s = RwSignal::new(vec![]);
        spawn_local(async move {
            cho(30).await;
            s.update(|v| v.push(2));
            let x = lam_nen(|| 40 + 2).await.unwrap();
            s.update(|v| v.push(x));
        });
        spawn_local(async move { s.update(|v| v.push(1)) });
        assert!(chay_toi(|| s.with(|v| v.len() == 3), 5));
        assert_eq!(s.get(), [1, 2, 42]);
    }
    #[test]
    fn viec_nen_hong_thi_bao() {
        let s = RwSignal::new(None);
        spawn_local(async move {
            let r = lam_nen(|| -> u8 { panic!("thử") }).await;
            s.set(Some(r.is_err()));
        });
        assert!(chay_toi(|| s.with(|v| v.is_some()), 5));
        assert_eq!(s.get(), Some(true));
    }
}
