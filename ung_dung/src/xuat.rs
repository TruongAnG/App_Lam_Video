//! Xuất phim: đội vẽ làm từng khung, luồng xuất nén rồi ghi thẳng ra đĩa. Xong thì tệp đã nằm sẵn trong thư mục
//! người dùng chọn; chưa chọn thì là một ngăn riêng trong thư mục Video của họ.
use crate::{
    cai::{app_hay_don, cung_cho, nam_trong, noi_chay, o_dia},
    kho::loi_dia,
    may::May,
    nen::*,
    nhap,
    phim::{pcm16, Co, Hong, MayGhi},
    tho::{Ban, DoiVe, Khung, O},
    trong_may::con_trong,
};
use loi::{canh::*, kieu};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    future::Future,
    path::{Path, PathBuf},
    rc::Rc,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering::*},
        Arc,
    },
    task::{Context, Poll, Wake},
    thread::Thread,
    time::Instant,
};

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
    pub tep: Option<PathBuf>,
    pub mb: f64,
    /// xuất mất bao nhiêu giây
    pub giay: f64,
    /// nén bằng card màn hình hay phần mềm
    pub bo_nen: String,
}
impl TienDo {
    fn moi() -> TienDo {
        TienDo {
            buoc: Buoc::Giong,
            xong: 0.0,
            con: None,
            loi: None,
            tep: None,
            mb: 0.0,
            giay: 0.0,
            bo_nen: String::new(),
        }
    }
}
thread_local! {
    static HUY: RefCell<Arc<AtomicBool>> = RefCell::new(Default::default());
    static LUOT: Cell<u32> = const { Cell::new(0) };
    /// dự án lúc xuất tệp gần nhất
    static CUA: RefCell<Option<DuAn>> = const { RefCell::new(None) };
}
pub fn huy() {
    LUOT.set(LUOT.get() + 1);
    HUY.with(|h| h.borrow().store(true, Release));
}
/// Quên tệp đã xuất nếu dự án từ lúc đó tới giờ đã khác. Tệp trên đĩa thì vẫn để nguyên.
pub fn bo_neu_cu(da: &DuAn, td: RwSignal<Option<TienDo>>) {
    let xong = td.with(|t| t.as_ref().is_some_and(|t| t.buoc == Buoc::Xong || t.loi.is_some()));
    if xong && CUA.with(|c| c.borrow().as_ref() != Some(da)) {
        td.set(None);
    }
}
/// Tên tệp Windows nhận được, giữ nguyên dấu tiếng Việt
pub fn ten_tep(ten: &str) -> String {
    let t: String = ten.chars().map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { ' ' } else { c }).collect();
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    let t: String = t.chars().take(70).collect();
    let t = t.trim_matches(['.', ' ']);
    let goc = t.split('.').next().unwrap_or("").to_uppercase();
    let cam = matches!(goc.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (goc.len() == 4 && (goc.starts_with("COM") || goc.starts_with("LPT")));
    if t.is_empty() {
        "Video".into()
    } else if cam {
        format!("Video {t}")
    } else {
        t.into()
    }
}

// ---------- chỗ lưu video ----------
/// Tên thư mục app tự đặt ra để chứa video
const NGAN: &str = "Xưởng video";
/// Mục trong phần ghi nhớ nhỏ giữ thư mục người dùng đã chọn
const NHO_NOI: &str = "noi_luu_video";
/// Chưa ai chọn gì thì video vào ngăn riêng của app trong thư mục Video
pub fn noi_mac_dinh() -> PathBuf {
    if let Some(d) = std::env::var_os("XUONG_VIDEO_PHIM").filter(|v| !v.is_empty()) {
        return d.into();
    }
    thu_muc_video().unwrap_or_else(std::env::temp_dir).join(NGAN)
}
/// Thư mục người dùng đã chọn, nếu có
pub fn noi_da_chon() -> Option<PathBuf> {
    nho(NHO_NOI).filter(|v| !v.is_empty()).map(PathBuf::from)
}
/// Nơi video làm xong được lưu vào
pub fn noi_luu() -> PathBuf {
    noi_da_chon().unwrap_or_else(noi_mac_dinh)
}
/// Người dùng chọn thư mục `p` thì video nằm ở đâu. Chọn thẳng gốc ổ đĩa thì thêm một thư mục riêng cho gọn.
fn noi_trong(p: PathBuf) -> PathBuf {
    if p.parent().is_none() {
        p.join(NGAN)
    } else {
        p
    }
}
/// Đường dẫn dài hơn mức này thì cộng thêm tên video là quá 260 chữ, bộ nén của Windows không ghi được
const DAI_NHAT: usize = 170;
/// Thư mục này lưu được một video nặng chừng `can` byte không. Được thì trả về ổ đó còn trống bao nhiêu, nếu hỏi được.
/// `thu` là tạo thư mục rồi ghi thử một tệp vào đó, chỉ làm khi người dùng vừa chọn hoặc sắp lưu.
pub fn xem_noi_luu(d: &Path, can: u64, thu: bool) -> Result<Option<u64>, String> {
    if !d.is_absolute() {
        return Err("Đây không phải một thư mục trên máy. Chọn thư mục khác nhé".into());
    }
    if d.to_string_lossy().encode_utf16().count() > DAI_NHAT {
        return Err("Đường dẫn này dài quá, Windows không lưu nổi. Chọn thư mục ngắn hơn nhé".into());
    }
    let Some(goc) = d.ancestors().find(|d| d.is_dir()) else {
        return Err(match o_dia(d) {
            Some(o) => format!("Không thấy ổ {}. Cắm lại ổ đó hoặc chọn thư mục khác nhé", o.trim_end_matches(':')),
            None => "Không thấy thư mục này. Chọn thư mục khác nhé".into(),
        });
    };
    if goc != d && d.exists() {
        return Err("Chỗ này là một tệp chứ không phải thư mục. Chọn thư mục khác nhé".into());
    }
    if thu {
        let t = d.join(format!("{DO_DANG}thu_{}", std::process::id()));
        let ghi = std::fs::create_dir_all(d).and_then(|_| std::fs::write(&t, "a"));
        let _ = std::fs::remove_file(&t);
        ghi.map_err(|e| loi_dia(&e))?;
    }
    let trong = con_trong(goc);
    if let Some(c) = trong.filter(|c| *c < can) {
        let mb = |n: u64| n.div_ceil(1_000_000);
        return Err(format!("Ổ này chỉ còn trống {} MB, video cần chừng {} MB. Chọn ổ khác nhé", mb(c), mb(can)));
    }
    Ok(trong)
}
/// Chỗ lưu video lúc này, để cửa sổ hiện cho người dùng
#[derive(Clone, Default, PartialEq, Debug)]
pub struct NoiLuu {
    /// thư mục đã xem, và ổ đó còn trống bao nhiêu hoặc vì sao không lưu được
    pub xem: Option<(PathBuf, Result<Option<u64>, String>)>,
    /// đang mở hộp chọn thư mục
    pub dang_chon: bool,
}
impl May {
    /// Xem lại chỗ lưu video. Ổ mạng hay ổ rời có khi trả lời chậm nên hỏi ở luồng khác.
    pub fn xem_noi_luu(&self) {
        let (d, noi) = (noi_luu(), self.noi);
        spawn_local(async move {
            let d2 = d.clone();
            let r = lam_nen(move || xem_noi_luu(&d2, 0, false)).await.and_then(|r| r);
            noi.update(|n| n.xem = Some((d, r)));
        });
    }
    /// Hỏi người dùng muốn lưu video vào thư mục nào. Chỗ mới ghi được thì từ đó về sau app lưu vào đấy.
    pub fn chon_noi_luu(self: &Rc<Self>) {
        if self.noi.with(|n| n.dang_chon) {
            return;
        }
        self.noi.update(|n| n.dang_chon = true);
        let may = self.clone();
        spawn_local(async move {
            let p = nhap::hoi_thu_muc("Chọn thư mục lưu video", noi_luu()).await;
            may.noi.update(|n| n.dang_chon = false);
            let Some(d) = p.map(noi_trong) else { return };
            if app_hay_don(&d, &noi_chay(), &du_lieu()) {
                return may.loi("App hay dọn thư mục này, để video vào là mất. Chọn thư mục khác nhé");
            }
            let d2 = d.clone();
            match lam_nen(move || xem_noi_luu(&d2, 0, true)).await.and_then(|r| r) {
                Ok(_) => may.dat_noi_luu(Some(&d)),
                Err(e) => may.loi(e),
            }
        });
    }
    /// Đổi chỗ lưu video. `None` là về chỗ mặc định.
    pub fn dat_noi_luu(&self, d: Option<&Path>) {
        let d = d.filter(|d| !cung_cho(d, &noi_mac_dinh()));
        let Some(t) = d.map_or(Some(""), Path::to_str) else {
            return self.loi("Tên thư mục này có ký tự lạ. Chọn thư mục khác nhé");
        };
        ghi_nho(NHO_NOI, t);
        // lần lưu trước hỏng vì chỗ cũ thì cho làm lại từ đầu với chỗ mới
        if self.s.xuat.with(|t| t.as_ref().is_some_and(|t| t.loi.is_some())) {
            self.s.xuat.set(None);
        }
        let noi = noi_luu();
        let ten = noi.file_name().unwrap_or(noi.as_os_str()).to_string_lossy().into_owned();
        self.bao(format!("Từ giờ video lưu vào «{ten}»"));
        self.xem_noi_luu();
    }
}

/// Sổ ghi những video app đã lưu ra máy, nằm trong thư mục dữ liệu
const SO: &str = "da_luu.json";
#[derive(serde::Serialize, serde::Deserialize)]
struct MotTep {
    tep: PathBuf,
    nang: u64,
}
fn doc_so(du_lieu: &Path) -> Vec<MotTep> {
    std::fs::read(du_lieu.join(SO)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}
fn ghi_so(du_lieu: &Path, p: &Path) {
    let mut v = doc_so(du_lieu);
    v.retain(|x| x.tep != p);
    v.push(MotTep { tep: p.into(), nang: std::fs::metadata(p).map_or(0, |m| m.len()) });
    let _ = serde_json::to_vec(&v).map(|b| ghi_chac(&du_lieu.join(SO), &b));
}
/// Những tệp app đã lưu ra máy mà giờ vẫn còn. Trong ngăn riêng của app thì tính hết video, phụ đề và ảnh; ở thư mục
/// người dùng tự chọn thì chỉ tính đúng những tệp có trong sổ và chưa bị ai thay, vì ở đó còn có đồ của họ.
pub fn da_luu(du_lieu: &Path) -> Vec<PathBuf> {
    let cua_app = |p: &Path| {
        let duoi = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        p.is_file() && matches!(duoi.as_str(), "mp4" | "srt" | "png")
    };
    let ngan = std::fs::read_dir(noi_mac_dinh()).into_iter().flatten().flatten().map(|f| f.path());
    let mut v: Vec<PathBuf> = ngan.filter(|p| cua_app(p)).collect();
    let con = |x: &MotTep| std::fs::metadata(&x.tep).is_ok_and(|m| m.is_file() && m.len() == x.nang);
    for x in doc_so(du_lieu).into_iter().filter(con) {
        if !v.contains(&x.tep) {
            v.push(x.tep);
        }
    }
    v
}
/// Gỡ app xong thì dọn tệp lưu dở, rồi bỏ thư mục do app đặt ra nếu trong đó không còn gì. Thư mục người dùng tự chọn
/// thì trống cũng để lại, trừ khi nó nằm trong chỗ cài app: lúc đó cả hai chỉ còn là cái vỏ.
pub fn don_noi_luu(noi: &[PathBuf], app: &Path) {
    for d in noi {
        don_do_dang(d);
        // chỉ bỏ được thư mục trống, còn gì trong đó thì Windows không cho
        if d.file_name().is_some_and(|t| t == NGAN) && !nam_trong(d, app) {
            let _ = std::fs::remove_dir(d);
        }
        let _ = d.ancestors().take_while(|d| nam_trong(d, app)).try_for_each(std::fs::remove_dir);
    }
}
#[cfg(windows)]
fn thu_muc_video() -> Option<PathBuf> {
    crate::he::thu_muc_quen(&windows_sys::Win32::UI::Shell::FOLDERID_Videos)
}
#[cfg(not(windows))]
fn thu_muc_video() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Videos"))
}
/// Đầu tên của tệp đang lưu dở. Lưu trọn vẹn rồi mới đổi sang tên thật.
const DO_DANG: &str = ".dang_xuat_";
/// Dọn tệp lưu dở còn lại từ những lần app hay máy bị tắt ngang. Tệp của chính lần chạy này thì không đụng tới.
pub fn don_do_dang(d: &Path) {
    let dang = format!("{DO_DANG}{}.", std::process::id());
    for f in std::fs::read_dir(d).into_iter().flatten().flatten() {
        let ten = f.file_name().to_string_lossy().into_owned();
        if ten.starts_with(DO_DANG) && !ten.starts_with(&dang) {
            let _ = std::fs::remove_file(f.path());
        }
    }
}
/// Tên chưa ai dùng trong thư mục: «Mèo.mp4», rồi «Mèo (2).mp4»
fn cho_trong(d: &Path, ten: &str) -> PathBuf {
    (1..)
        .map(|i| d.join(if i == 1 { format!("{ten}.mp4") } else { format!("{ten} ({i}).mp4") }))
        .find(|p| !p.exists())
        .unwrap_or_else(|| d.join("Video.mp4"))
}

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
/// Video này lưu ra thì nặng nhất chừng bao nhiêu byte
pub fn nang_nhat(da: &DuAn, canh: i32, dai: f64) -> u64 {
    let (w, h) = da.co(canh);
    let hinh = Co::moi(w, h, nhip_phim(kieu::lay(&da.kieu).fps).0).bit as f64 / 8.0;
    // tiếng nén còn 20 000 byte mỗi giây, xem `phim`
    ((hinh + 20_000.0) * dai) as u64
}
/// Chờ một kết quả ngay trên luồng này, dùng cho luồng xuất
fn doi<F: Future + Unpin>(mut f: F) -> F::Output {
    struct Goi(Thread);
    impl Wake for Goi {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }
    let w = Arc::new(Goi(std::thread::current())).into();
    loop {
        if let Poll::Ready(v) = std::pin::Pin::new(&mut f).poll(&mut Context::from_waker(&w)) {
            return v;
        }
        std::thread::park();
    }
}
const DA_DUNG: &str = "đã dừng";

/// Số luồng vẽ lúc xuất: dùng gần hết máy, chừa một nhân cho cửa sổ. Máy ít bộ nhớ thì ít luồng hơn.
fn so_luong_xuat() -> usize {
    let nhan = num_cpus::get().saturating_sub(1).max(1);
    let ram = crate::may::ram_gb();
    nhan.min(if ram < 5.0 {
        2
    } else if ram < 9.0 {
        4
    } else {
        8
    })
}
struct Lenh {
    da: Arc<DuAn>,
    moc: Arc<Vec<Moc>>,
    w: i32,
    h: i32,
    pcm: Vec<i16>,
    tep: PathBuf,
    huy: Arc<AtomicBool>,
    /// số khung đã xong, tính theo phần triệu
    da_xong: Arc<AtomicU64>,
}
impl Lenh {
    /// Vẽ từng khung rồi nén. Trả về tên bộ nén đã dùng.
    fn chay(&self, mem: bool) -> Result<String, Hong> {
        let (nhip, lap) = nhip_phim(kieu::lay(&self.da.kieu).fps);
        let dai = self.moc.last().map_or(0.0, |m| (m.dau + m.dai) as f64);
        let n = (dai * nhip as f64 / lap as f64).ceil().max(1.0) as usize;
        let mut g = MayGhi::mo(&self.tep, Co::moi(self.w, self.h, nhip), self.pcm.clone(), mem)?;
        let ten = g.ten_bo_nen();
        let ban = Ban::moi(self.da.clone(), self.moc.clone(), self.w, self.h);
        let ve = DoiVe::moi(so_luong_xuat());
        let mut cho: VecDeque<futures_channel::oneshot::Receiver<Khung>> = VecDeque::new();
        let (mut xin, mut so) = (0usize, 0u64);
        for i in 0..n {
            while cho.len() < ve.so_luong() + 2 && xin < n {
                let t = (xin as f64 + 0.5) * lap as f64 / nhip as f64;
                cho.push_back(ve.khung(O::Xuat, &ban, t.min(dai - 0.001) as f32, true));
                xin += 1;
            }
            let k = cho.pop_front().and_then(|r| doi(r).ok());
            if self.huy.load(Acquire) {
                return Err(Hong::Khac(DA_DUNG.into()));
            }
            let k = k.ok_or_else(|| Hong::Khac("Có cảnh vẽ bị lỗi, app chưa xuất được. Thử đổi hình ở cảnh đó".into()))?;
            for _ in 0..lap {
                g.khung(&k.du, so)?;
                so += 1;
            }
            self.da_xong.store((i + 1) as u64 * 1_000_000 / n as u64, Release);
        }
        g.xong()?;
        Ok(ten)
    }
    fn lam(&self) -> Result<String, String> {
        let r = match self.chay(false) {
            // bộ nén của card màn hình có khi nhận việc rồi hỏng giữa chừng: làm lại bằng bộ nén phần mềm
            Err(Hong::BoNen(_)) => {
                self.da_xong.store(0, Release);
                self.chay(true)
            }
            r => r,
        };
        r.map_err(|e| {
            let _ = std::fs::remove_file(&self.tep);
            match e {
                Hong::BoNen(e) => format!("Bộ nén của máy dừng giữa chừng ({e}). Chọn bản HD rồi thử lại"),
                Hong::Khac(e) => e,
            }
        })
    }
}

impl May {
    /// Làm trọn một tệp MP4 và để sẵn ở chỗ lưu video. `canh` là cạnh ngắn: 1080 hoặc 720.
    pub async fn xuat(self: &Rc<Self>, canh: i32, td: RwSignal<Option<TienDo>>) {
        let luot = LUOT.get() + 1;
        LUOT.set(luot);
        let song = move || LUOT.get() == luot;
        let mut t = TienDo::moi();
        td.set(Some(t.clone()));
        self.dung();
        self.tat_nghe();
        let bat = Instant::now();
        let r = self.xuat_(canh, td, &mut t, &song).await;
        if !song() {
            if let Ok(p) = r {
                let _ = std::fs::remove_file(p);
            }
            return td.set(None);
        }
        match r {
            Ok(p) => {
                CUA.with(|c| *c.borrow_mut() = Some(self.s.da.get()));
                t.mb = std::fs::metadata(&p).map_or(0.0, |m| m.len() as f64 / 1e6);
                (t.buoc, t.xong, t.giay) = (Buoc::Xong, 1.0, bat.elapsed().as_secs_f64());
                t.tep = Some(p);
            }
            Err(e) => t.loi = Some(e),
        }
        td.set(Some(t));
    }
    async fn xuat_(
        self: &Rc<Self>,
        canh: i32,
        td: RwSignal<Option<TienDo>>,
        t: &mut TienDo,
        song: &dyn Fn() -> bool,
    ) -> Result<PathBuf, String> {
        // 1. giọng
        let da = self.s.da.get();
        if da.canh.is_empty() {
            return Err("Chưa có cảnh nào".into());
        }
        // xem chỗ lưu trước khi làm, kẻo chờ cả phút rồi mới biết ổ đã rút ra hay không còn chỗ
        let d = noi_luu();
        let (d2, can) = (d.clone(), nang_nhat(&da, canh, self.s.dai()));
        lam_nen(move || xem_noi_luu(&d2, can, true)).await??;
        let ten = ten_tep(if da.ten.is_empty() { &da.canh[0].loi } else { &da.ten });
        let thieu = self.chua_doc(&da);
        if !thieu.is_empty() {
            let n = thieu.len() as f64;
            let mut v = Box::pin(self.doc_canh(thieu));
            loop {
                match futures_util::future::select(v, Box::pin(cho(300))).await {
                    futures_util::future::Either::Left((r, _)) => {
                        r?;
                        break;
                    }
                    futures_util::future::Either::Right((_, l)) => {
                        v = l;
                        if !song() {
                            self.dung_doc();
                            return Err(DA_DUNG.into());
                        }
                        t.xong = 1.0 - self.chua_doc(&self.s.da.get()).len() as f64 / n;
                        td.set(Some(t.clone()));
                    }
                }
            }
        }
        self.hen.set(self.hen.get().wrapping_add(1));
        self.dong_bo().await;
        if !song() {
            return Err(DA_DUNG.into());
        }
        // 2. tiếng
        (t.buoc, t.xong) = (Buoc::Tieng, 0.0);
        td.set(Some(t.clone()));
        let song_am = self.tron().await?;
        let pcm = lam_nen(move || pcm16(&song_am)).await?;
        // bộ giọng nặng vài trăm MB, cất đi để dành bộ nhớ cho việc vẽ
        self.doi_doc.cat();
        // 3. hình
        let (da, moc) = (self.s.da.get(), self.s.moc.get());
        let (w, h) = da.co(canh);
        let tam = d.join(format!("{DO_DANG}{}.mp4", std::process::id()));
        let (d2, tam2) = (d.clone(), tam.clone());
        lam_nen(move || {
            let _ = std::fs::remove_file(tam2);
            std::fs::create_dir_all(d2).map_err(|e| loi_dia(&e))
        })
        .await??;
        let huy = Arc::new(AtomicBool::new(false));
        HUY.with(|h| *h.borrow_mut() = huy.clone());
        let da_xong: Arc<AtomicU64> = Default::default();
        let l = Lenh {
            da: Arc::new(da),
            moc: Arc::new(moc),
            w,
            h,
            pcm,
            tep: tam.clone(),
            huy: huy.clone(),
            da_xong: da_xong.clone(),
        };
        (t.buoc, t.xong) = (Buoc::Hinh, 0.0);
        td.set(Some(t.clone()));
        let q0 = Instant::now();
        let mut v = Box::pin(lam_nen(move || l.lam()));
        t.bo_nen = loop {
            match futures_util::future::select(v, Box::pin(cho(250))).await {
                futures_util::future::Either::Left((r, _)) => break r??,
                futures_util::future::Either::Right((_, l)) => {
                    v = l;
                    let x = da_xong.load(Acquire) as f64 / 1e6;
                    t.xong = x;
                    let qua = q0.elapsed().as_secs_f64();
                    t.con = (qua > 2.0 && x > 0.02).then(|| qua / x * (1.0 - x));
                    if x >= 1.0 {
                        (t.buoc, t.con) = (Buoc::Goi, None);
                    }
                    td.set(Some(t.clone()));
                }
            }
        };
        // 4. đặt tên thật khi tệp đã trọn vẹn
        let dl = du_lieu();
        lam_nen(move || {
            let p = cho_trong(&d, &ten);
            std::fs::rename(&tam, &p).map_err(|e| loi_dia(&e))?;
            ghi_so(&dl, &p);
            Ok(p)
        })
        .await?
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn tat_ngang_luc_luu() {
        let d = crate::goi::thu::thu_muc("do_dang");
        std::fs::create_dir_all(&d).unwrap();
        for t in [".dang_xuat_12.mp4", ".dang_xuat_9.tieng.wav", "Mèo.mp4", "ghi chú.txt"] {
            std::fs::write(d.join(t), "x").unwrap();
        }
        don_do_dang(&d);
        let mut con: Vec<_> = std::fs::read_dir(&d).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect();
        con.sort();
        assert_eq!(con, ["Mèo.mp4", "ghi chú.txt"]);
        std::fs::remove_dir_all(&d).unwrap();
        // thư mục chưa có thì thôi
        don_do_dang(&d);
    }
    /// Người dùng trỏ chỗ lưu vào thư mục đã có sẵn đồ của họ
    #[test]
    fn so_ghi_video() {
        let d = crate::goi::thu::thu_muc("so_ghi");
        let (dl, cua_ho) = (d.join("XuongVideo"), d.join("Phim nhà mình"));
        for p in [&dl, &cua_ho] {
            std::fs::create_dir_all(p).unwrap();
        }
        let viet = |ten: &str, t: &str| {
            let p = cua_ho.join(ten);
            std::fs::write(&p, t).unwrap();
            p
        };
        let cuoi = viet("đám cưới.mp4", "của người dùng");
        let cua_app = |dl: &Path| da_luu(dl).into_iter().filter(|p| p.starts_with(&d)).collect::<Vec<_>>();
        assert!(cua_app(&dl).is_empty(), "chưa lưu gì thì không nhận tệp nào của người dùng");
        let (a, b) = (viet("Mèo.mp4", "mèo"), viet("Mưa.mp4", "mưa"));
        ghi_so(&dl, &a);
        ghi_so(&dl, &b);
        ghi_so(&dl, &a);
        assert_eq!(cua_app(&dl), [b.clone(), a.clone()]);
        // tệp đã bị thay bằng thứ khác, hay đã dời đi, thì không còn là của app
        std::fs::write(&a, "phim khác mang cùng tên").unwrap();
        assert_eq!(cua_app(&dl), [b.clone()]);
        std::fs::rename(&b, cua_ho.join("đã đổi tên.mp4")).unwrap();
        assert!(cua_app(&dl).is_empty() && cuoi.is_file());
        // dọn sau khi gỡ: bỏ tệp lưu dở, thư mục người dùng tự chọn thì trống cũng để lại
        let (trong, ngan) = (d.join("Trống"), d.join(NGAN));
        for p in [&trong, &ngan] {
            std::fs::create_dir_all(p).unwrap();
            std::fs::write(p.join(".dang_xuat_1.mp4"), "dở").unwrap();
        }
        don_noi_luu(&[trong.clone(), ngan.clone(), cua_ho.clone()], &d.join("app"));
        assert!(trong.is_dir() && !ngan.exists());
        assert_eq!(std::fs::read_dir(&trong).unwrap().count(), 0);
        assert_eq!(std::fs::read_dir(&cua_ho).unwrap().count(), 3);
        std::fs::remove_dir_all(&d).unwrap();
    }
    #[test]
    fn xem_truoc_cho_luu() {
        let d = crate::goi::thu::thu_muc("cho_luu");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("tệp"), "x").unwrap();
        // chỉ xem thì không tạo gì, sắp lưu thì tạo thư mục và ghi thử được, xong không để lại tệp thử
        let moi = d.join("Video của tôi/tháng này");
        assert!(xem_noi_luu(&moi, 0, false).is_ok() && !moi.exists());
        assert!(xem_noi_luu(&moi, 1000, true).is_ok());
        assert_eq!(std::fs::read_dir(&moi).unwrap().count(), 0);
        let loi = |p: &Path| xem_noi_luu(p, 0, true).unwrap_err();
        assert!(loi(&d.join("tệp")).contains("một tệp"));
        assert!(loi(Path::new("tuong/doi")).contains("Chọn thư mục khác"));
        assert!(loi(&d.join("dài ".repeat(60))).contains("dài quá"));
        assert!(!loi(&d.join("tệp/con")).is_empty());
        #[cfg(windows)]
        {
            let mat = ('A'..='Z').rev().map(|o| PathBuf::from(format!("{o}:\\"))).find(|o| !o.is_dir()).unwrap();
            assert!(loi(&mat.join("Phim")).starts_with("Không thấy ổ "));
            assert!(xem_noi_luu(&d, u64::MAX, false).unwrap_err().contains("chỉ còn trống"));
        }
        std::fs::remove_dir_all(&d).unwrap();
    }
    #[test]
    fn chon_roi_nho() {
        let d = crate::goi::thu::thu_muc("chon_noi");
        std::fs::create_dir_all(&d).unwrap();
        dat_noi(&d, &d);
        assert_eq!((noi_da_chon(), noi_luu()), (None, noi_mac_dinh()));
        let v = d.join("Video của tôi");
        ghi_nho(NHO_NOI, v.to_str().unwrap());
        ghi_nho_ngay();
        // như vừa mở lại app
        dat_noi(&d, &d);
        assert_eq!((noi_da_chon(), noi_luu()), (Some(v.clone()), v));
        ghi_nho(NHO_NOI, "");
        assert_eq!((noi_da_chon(), noi_luu()), (None, noi_mac_dinh()));
        let goc = d.ancestors().last().unwrap().to_path_buf();
        assert_eq!(noi_trong(goc.clone()), goc.join(NGAN), "chọn gốc ổ đĩa thì có thư mục riêng cho gọn");
        assert_eq!(noi_trong(d.clone()), d);
        std::fs::remove_dir_all(&d).unwrap();
    }
    #[test]
    fn ten_tep_windows() {
        for (a, b) in [
            ("Vì sao mèo thích hộp?", "Vì sao mèo thích hộp"),
            ("a/b\\c: «d» | e*", "a b c «d» e"),
            ("...", "Video"),
            ("  ", "Video"),
            ("con", "Video con"),
            ("Com1.txt", "Video Com1.txt"),
            ("Côn trùng", "Côn trùng"),
        ] {
            assert_eq!(ten_tep(a), b);
        }
        assert_eq!(ten_tep(&"dài ".repeat(60)).chars().count(), 70);
        // cắt trúng dấu cách thì bỏ luôn dấu cách, Windows không nhận tên có dấu cách ở cuối
        assert_eq!(ten_tep(&"mườichữdà ".repeat(20)).chars().count(), 69);
    }
    #[test]
    fn nhip() {
        assert_eq!([nhip_phim(12.0), nhip_phim(30.0), nhip_phim(24.0), nhip_phim(60.0)], [(24, 2), (30, 1), (24, 1), (30, 1)]);
    }
}
