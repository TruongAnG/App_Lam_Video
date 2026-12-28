//! AI chạy ngay trong máy: tải tệp mô hình về một lần, mở khi cần, rảnh vài phút thì tự đóng để trả lại RAM.
use crate::hang::{doc_dap, khoa_an_toan, may_goi, Loi};
use nao::{Cach, Het, Nao, Vai};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::VecDeque,
    fs::{self, File, OpenOptions},
    io::{self, Read},
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed},
        mpsc, Arc, Mutex,
    },
    thread,
    time::{Duration, Instant, SystemTime},
};
use ureq::Agent;

/// Tệp mô hình Gemma 4 E2B, bản nén 4 bit, trong kho công khai của Docker. Tên tệp trong kho chính là mã SHA-256
/// của nó, nên tải về xong là biết ngay có đúng tệp này hay không.
#[derive(Clone)]
pub struct Kho {
    pub cua: String,
    pub kho: String,
    pub nang: u64,
    pub sha: String,
}
impl Default for Kho {
    fn default() -> Kho {
        Kho {
            cua: "https://auth.docker.io".into(),
            kho: "https://registry-1.docker.io".into(),
            nang: 2_620_370_976,
            sha: "e531007218dfab990486a5de7676a6932d6ea8dea233d1f698d7c21cf8a16889".into(),
        }
    }
}
pub const TEP: &str = "gemma-4-e2b.gguf";
/// Chia tệp thành khúc để tải nhiều luồng một lúc
const KHUC: u64 = 32 << 20;
const LUONG_TAI: usize = 4;
/// Không ai hỏi bấy lâu thì đóng AI
const NGHI: Duration = Duration::from_secs(180);

#[derive(Clone, Default)]
enum Tt {
    #[default]
    Chua,
    Tai {
        da: u64,
        toc: f64,
    },
    Kiem,
    Co,
    Loi(String),
}
struct HoiMay {
    so: u64,
    loi: Vec<(Vai, String)>,
    cach: Cach,
    dung: Arc<AtomicBool>,
    tra: mpsc::Sender<Result<nao::Dap, Loi>>,
}
enum Viec {
    Hoi(HoiMay),
    Dong(mpsc::Sender<()>),
}
/// Phần dùng chung giữa máy chủ, luồng tải và luồng AI
struct Chung {
    thu_muc: PathBuf,
    kho: Kho,
    may: Agent,
    tt: Mutex<Tt>,
    dung_tai: AtomicBool,
    /// Câu đang viết: số của câu hỏi, và phần chữ đã có
    dang: Mutex<Option<(u64, String)>>,
}
pub struct TrongMay {
    c: Arc<Chung>,
    viec: Mutex<Option<mpsc::Sender<Viec>>>,
}

#[cfg(unix)]
fn ghi_tai(f: &File, b: &[u8], vt: u64) -> io::Result<()> {
    std::os::unix::fs::FileExt::write_all_at(f, b, vt)
}
#[cfg(windows)]
fn ghi_tai(f: &File, mut b: &[u8], mut vt: u64) -> io::Result<()> {
    while !b.is_empty() {
        let n = std::os::windows::fs::FileExt::seek_write(f, b, vt)?;
        if n == 0 {
            return Err(io::ErrorKind::WriteZero.into());
        }
        (b, vt) = (&b[n..], vt + n as u64);
    }
    Ok(())
}
/// Chỗ trống còn lại của ổ đĩa
#[cfg(windows)]
pub fn con_trong(d: &std::path::Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    let p: Vec<u16> = d.as_os_str().encode_wide().chain([0]).collect();
    let mut n = 0u64;
    // SAFETY: đường dẫn kết thúc bằng 0, `n` sống tới hết lời gọi, hai tham số kia được phép để trống
    let r = unsafe {
        windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(
            p.as_ptr(),
            &mut n,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    (r != 0).then_some(n)
}
#[cfg(not(windows))]
pub fn con_trong(_: &std::path::Path) -> Option<u64> {
    None
}
/// Số byte RAM của máy
#[cfg(windows)]
pub fn ram() -> Option<u64> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    // SAFETY: cấu trúc toàn số, để 0 hết là hợp lệ, và đã ghi đúng cỡ trước khi gọi
    unsafe {
        let mut m: MEMORYSTATUSEX = std::mem::zeroed();
        m.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        (GlobalMemoryStatusEx(&mut m) != 0).then_some(m.ullTotalPhys)
    }
}
#[cfg(not(windows))]
pub fn ram() -> Option<u64> {
    let s = fs::read_to_string("/proc/meminfo").ok()?;
    let l = s.lines().find(|l| l.starts_with("MemTotal"))?;
    Some(l.split_whitespace().nth(1)?.parse::<u64>().ok()? * 1024)
}
/// Luồng tính nhường chỗ cho cửa sổ app và các việc khác trên máy
fn nhuong() {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Threading::{
            GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL,
        };
        // SAFETY: chỉ hạ mức ưu tiên của chính luồng này
        unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL) };
    }
}
fn so_nhan() -> usize {
    num_cpus::get_physical().max(1)
}

impl Chung {
    fn tep(&self) -> PathBuf {
        self.thu_muc.join(TEP)
    }
    fn tam(&self) -> PathBuf {
        self.thu_muc.join(format!("{TEP}.tai"))
    }
    fn so_khuc(&self) -> usize {
        self.kho.nang.div_ceil(KHUC) as usize
    }
    fn dai_khuc(&self, i: usize) -> u64 {
        KHUC.min(self.kho.nang - i as u64 * KHUC)
    }
    /// Mỗi khúc đã tải được bao nhiêu byte từ lần trước, ghi trong tệp nhỏ nằm cạnh
    fn da_tai(&self) -> Vec<u64> {
        let s = fs::read_to_string(self.tam().with_extension("khuc")).unwrap_or_default();
        let v: Vec<u64> = s.split_whitespace().filter_map(|x| x.parse().ok()).collect();
        let du = v.len() == self.so_khuc() && fs::metadata(self.tam()).is_ok_and(|m| m.len() == self.kho.nang);
        if du && v.iter().enumerate().all(|(i, x)| *x <= self.dai_khuc(i)) {
            v
        } else {
            vec![0; self.so_khuc()]
        }
    }
    fn ghi_da_tai(&self, da: &[AtomicU64]) {
        let s = da.iter().map(|d| d.load(Relaxed).to_string()).collect::<Vec<_>>().join(" ");
        let (moi, cu) = (self.tam().with_extension("khuc_"), self.tam().with_extension("khuc"));
        if fs::write(&moi, s).is_ok() {
            let _ = fs::rename(moi, cu);
        }
    }
    fn dat(&self, t: Tt) {
        *khoa_an_toan(&self.tt) = t;
    }

    /// Xin một link tải có chữ ký, dùng được trong ít phút
    fn xin_link(&self) -> Result<String, Loi> {
        let q = self.may.get(format!("{}/token", self.kho.cua));
        let q = q.query("service", "registry.docker.io").query("scope", "repository:ai/gemma4:pull");
        let (ma, _, v) = doc_dap(q.call())?;
        let the =
            v["token"].as_str().filter(|_| ma == 200).ok_or_else(|| Loi::moi("khac", format!("kho báo mã {ma}")))?;
        let link = format!("{}/v2/ai/gemma4/blobs/sha256:{}", self.kho.kho, self.kho.sha);
        let r = self.may.get(link).config().max_redirects(0).max_redirects_will_error(false).build();
        let r = r.header("authorization", format!("Bearer {the}")).call().map_err(crate::hang::loi_mang)?;
        let toi = r.headers().get("location").and_then(|l| l.to_str().ok());
        toi.map(String::from).ok_or_else(|| Loi::moi("khac", format!("kho báo mã {}", r.status().as_u16())))
    }
    /// Tải nốt một khúc vào đúng chỗ của nó trong tệp tạm, `da` là số byte đã có. Trả về false nếu bị bảo dừng.
    fn tai_khuc(&self, f: &File, i: usize, link: &str, da: &AtomicU64) -> Result<bool, String> {
        let (a, n) = (i as u64 * KHUC, self.dai_khuc(i));
        let mut vt = da.load(Relaxed);
        let r = self.may.get(link).header("range", format!("bytes={}-{}", a + vt, a + n - 1)).call();
        let r = r.map_err(|e| e.to_string())?;
        if r.status().as_u16() != 206 {
            return Err(format!("mã {}", r.status().as_u16()));
        }
        let mut d = r.into_body().into_with_config().limit(n - vt + 1).reader();
        let mut b = vec![0u8; 256 << 10];
        while vt < n {
            if self.dung_tai.load(Relaxed) {
                return Ok(false);
            }
            let k = d.read(&mut b).map_err(|e| e.to_string())?;
            if k == 0 || vt + k as u64 > n {
                return Err("khúc tải về thiếu".into());
            }
            ghi_tai(f, &b[..k], a + vt).map_err(|e| format!("GHI:{e}"))?;
            vt += k as u64;
            da.store(vt, Relaxed);
        }
        Ok(true)
    }
    /// Tải cả tệp. Trả về false nếu người dùng bấm dừng.
    fn tai_het(&self) -> Result<bool, String> {
        let ghi = |e: io::Error| format!("Không ghi được vào ổ đĩa ({e})");
        fs::create_dir_all(&self.thu_muc).map_err(ghi)?;
        let da: Vec<AtomicU64> = self.da_tai().into_iter().map(AtomicU64::new).collect();
        let tong = || da.iter().map(|d| d.load(Relaxed)).sum::<u64>();
        let co = tong();
        let can = self.kho.nang - co + (200 << 20);
        if con_trong(&self.thu_muc).is_some_and(|c| c < can) {
            return Err(format!("Ổ đĩa sắp đầy. Cần trống ít nhất {:.1} GB rồi bấm tải lại", can as f64 / 1e9));
        }
        let f = OpenOptions::new().create(true).truncate(false).read(true).write(true).open(self.tam()).map_err(ghi)?;
        f.set_len(self.kho.nang).map_err(ghi)?;
        let link = Mutex::new(String::new());
        let ke = AtomicUsize::new(0);
        let con_tho = AtomicUsize::new(LUONG_TAI);
        let loi: Mutex<Option<String>> = Mutex::new(None);
        let tho = || {
            loop {
                let i = ke.fetch_add(1, Relaxed);
                let Some(d) = da.get(i) else { return };
                if self.dung_tai.load(Relaxed) || khoa_an_toan(&loi).is_some() {
                    return;
                }
                let mut lan = 0;
                while d.load(Relaxed) < self.dai_khuc(i) {
                    let l = {
                        // bốn luồng dùng chung một link, luồng nào thấy trống thì đi xin
                        let mut l = khoa_an_toan(&link);
                        if l.is_empty() {
                            *l = self.xin_link().unwrap_or_default();
                        }
                        l.clone()
                    };
                    let truoc = d.load(Relaxed);
                    let r =
                        if l.is_empty() { Err("chưa xin được link".into()) } else { self.tai_khuc(&f, i, &l, d) };
                    match r {
                        Ok(true) => break,
                        Ok(false) => return,
                        Err(e) => {
                            if let Some(e) = e.strip_prefix("GHI:") {
                                *khoa_an_toan(&loi) = Some(format!("Không ghi được vào ổ đĩa ({e})"));
                                return;
                            }
                            // mạng chập chờn mà vẫn nhích được thì cứ tải tiếp
                            lan = if d.load(Relaxed) > truoc { 1 } else { lan + 1 };
                            if lan > 6 {
                                *khoa_an_toan(&loi) =
                                    Some("Mạng bị ngắt giữa chừng. Bấm tải tiếp, phần đã tải vẫn giữ nguyên".into());
                                return;
                            }
                            // link hết hạn thì xin link mới
                            khoa_an_toan(&link).clear();
                            for _ in 0..(1 << lan.min(4)) * 4 {
                                if self.dung_tai.load(Relaxed) {
                                    return;
                                }
                                thread::sleep(Duration::from_millis(125));
                            }
                        }
                    }
                }
            }
        };
        thread::scope(|s| {
            for _ in 0..LUONG_TAI {
                s.spawn(|| {
                    tho();
                    con_tho.fetch_sub(1, Relaxed);
                });
            }
            // tốc độ là trung bình của chừng 10 giây gần nhất
            let mut moc = VecDeque::from([(Instant::now(), co)]);
            let mut nhip = 0;
            while con_tho.load(Relaxed) > 0 {
                thread::sleep(Duration::from_millis(250));
                let n = tong();
                moc.push_back((Instant::now(), n));
                if moc.len() > 40 {
                    moc.pop_front();
                }
                let toc = n.saturating_sub(moc[0].1) as f64 / moc[0].0.elapsed().as_secs_f64().max(0.1);
                self.dat(Tt::Tai { da: n, toc });
                // tắt app giữa chừng thì lần sau vẫn tải tiếp được từ đây
                nhip += 1;
                if nhip % 8 == 0 {
                    self.ghi_da_tai(&da);
                }
            }
        });
        self.ghi_da_tai(&da);
        if let Some(e) = loi.into_inner().unwrap_or_else(|e| e.into_inner()) {
            return Err(e);
        }
        if tong() < self.kho.nang {
            return Ok(false);
        }
        self.dat(Tt::Kiem);
        drop(f);
        let dung = ma_sha(&self.tam()).map_err(ghi)? == self.kho.sha;
        let _ = fs::remove_file(self.tam().with_extension("khuc"));
        if !dung {
            let _ = fs::remove_file(self.tam());
            return Err("Tệp tải về không đúng bản gốc nên app đã bỏ. Bấm tải lại giúp mình".into());
        }
        fs::rename(self.tam(), self.tep()).map_err(ghi)?;
        Ok(true)
    }
    /// Luồng riêng của AI: mở mô hình ở câu hỏi đầu, trả lời lần lượt từng câu, rảnh thì đóng
    fn tho_ai(&self, rx: mpsc::Receiver<Viec>) {
        nhuong();
        let mut ai: Option<Nao> = None;
        loop {
            let v = match rx.recv_timeout(if ai.is_some() { NGHI } else { Duration::from_secs(86_400) }) {
                Ok(v) => v,
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    ai = None;
                    continue;
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
            };
            let h = match v {
                Viec::Hoi(h) => h,
                Viec::Dong(xong) => {
                    ai = None;
                    let _ = xong.send(());
                    continue;
                }
            };
            if h.dung.load(Relaxed) {
                continue;
            }
            let n = match &mut ai {
                Some(n) => n,
                None => match Nao::mo(&self.tep(), so_nhan().min(8), nhuong) {
                    Ok(n) => ai.insert(n),
                    Err(e) => {
                        let l = Loi::moi(
                            "noi_ro",
                            format!("Chưa mở được AI trong máy ({e}). Xoá đi rồi tải lại giúp mình"),
                        );
                        let _ = h.tra.send(Err(l));
                        continue;
                    }
                },
            };
            *khoa_an_toan(&self.dang) = Some((h.so, String::new()));
            let loi: Vec<(Vai, &str)> = h.loi.iter().map(|(v, s)| (*v, s.as_str())).collect();
            let r = n.hoi(&loi, &h.cach, &h.dung, &mut |s| {
                if let Some(d) = khoa_an_toan(&self.dang).as_mut() {
                    d.1.push_str(s)
                }
            });
            *khoa_an_toan(&self.dang) = None;
            let r = r.map_err(|e| match e {
                nao::Loi::DaiQua => Loi::moi("prompt_too_large", "AI trong máy"),
                nao::Loi::Tep(e) => Loi::moi("noi_ro", format!("Đọc tệp AI trong máy bị lỗi ({e})")),
            });
            let _ = h.tra.send(r);
        }
    }
}
fn ma_sha(p: &std::path::Path) -> io::Result<String> {
    let mut f = File::open(p)?;
    let mut h = Sha256::new();
    let mut b = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut b)?;
        if n == 0 {
            return Ok(h.finalize().iter().map(|x| format!("{x:02x}")).collect());
        }
        h.update(&b[..n]);
    }
}

impl TrongMay {
    pub fn moi(thu_muc: PathBuf, kho: Kho) -> TrongMay {
        let co = fs::metadata(thu_muc.join(TEP)).is_ok_and(|m| m.len() == kho.nang);
        let tt = Mutex::new(if co { Tt::Co } else { Tt::Chua });
        let c = Chung { thu_muc, kho, may: may_goi(900), tt, dung_tai: AtomicBool::new(false), dang: Mutex::new(None) };
        TrongMay { c: Arc::new(c), viec: Mutex::new(None) }
    }
    pub fn san(&self) -> bool {
        matches!(*khoa_an_toan(&self.c.tt), Tt::Co)
    }
    /// Cho giao diện: đã có chưa, tải tới đâu, và máy này chạy nổi không
    pub fn tinh_trang(&self) -> Value {
        let t = khoa_an_toan(&self.c.tt).clone();
        let dai_do = || self.c.da_tai().iter().sum::<u64>();
        let (ten, da, toc, loi) = match t {
            Tt::Chua => ("chua", dai_do(), 0.0, String::new()),
            Tt::Tai { da, toc } => ("tai", da, toc, String::new()),
            Tt::Kiem => ("kiem", self.c.kho.nang, 0.0, String::new()),
            Tt::Co => ("co", self.c.kho.nang, 0.0, String::new()),
            Tt::Loi(e) => ("loi", dai_do(), 0.0, e),
        };
        json!({ "tt": ten, "da": da, "tong": self.c.kho.nang, "toc": toc, "loi": loi,
            "ram": ram().map_or(0.0, |r| r as f64 / (1u64 << 30) as f64), "nhan": so_nhan(), "duoc": nao::nhanh() })
    }
    pub fn tai(&self) {
        {
            let mut t = khoa_an_toan(&self.c.tt);
            if matches!(*t, Tt::Tai { .. } | Tt::Kiem | Tt::Co) {
                return;
            }
            *t = Tt::Tai { da: 0, toc: 0.0 };
        }
        self.c.dung_tai.store(false, Relaxed);
        let c = self.c.clone();
        thread::spawn(move || {
            let r = c.tai_het();
            c.dat(match r {
                Ok(true) => Tt::Co,
                Ok(false) => Tt::Chua,
                Err(e) => Tt::Loi(e),
            });
        });
    }
    pub fn dung_tai(&self) {
        self.c.dung_tai.store(true, Relaxed);
    }
    /// Xoá tệp mô hình, trả lại chỗ trong ổ đĩa
    pub fn xoa(&self) -> Result<(), Loi> {
        if matches!(*khoa_an_toan(&self.c.tt), Tt::Tai { .. } | Tt::Kiem) {
            return Err(Loi::moi("noi_ro", "Đang tải dở, bấm dừng trước rồi mới xoá được"));
        }
        self.c.dat(Tt::Chua);
        let g = khoa_an_toan(&self.viec).clone();
        if let Some(g) = g {
            let (tx, rx) = mpsc::channel();
            if g.send(Viec::Dong(tx)).is_ok() {
                let _ = rx.recv_timeout(Duration::from_secs(60));
            }
        }
        for f in [self.c.tep(), self.c.tam(), self.c.tam().with_extension("khuc")] {
            match fs::remove_file(&f) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => {
                    return Err(Loi::moi("noi_ro", format!("Chưa xoá được tệp AI ({e})")));
                }
                _ => {}
            }
        }
        Ok(())
    }
    /// Phần chữ AI đang viết dở cho câu hỏi số `so`
    pub fn dang_viet(&self, so: u64) -> Option<String> {
        khoa_an_toan(&self.c.dang).as_ref().filter(|d| d.0 == so).map(|d| d.1.clone())
    }
    fn gui(&self, v: Viec) {
        let mut g = khoa_an_toan(&self.viec);
        let v = match &*g {
            Some(x) => match x.send(v) {
                Ok(()) => return,
                Err(e) => e.0,
            },
            None => v,
        };
        let (tx, rx) = mpsc::channel();
        let c = self.c.clone();
        thread::spawn(move || c.tho_ai(rx));
        let _ = tx.send(v);
        *g = Some(tx);
    }
    /// Hỏi và chờ viết xong. `con` trả về false khi người hỏi đã bỏ đi.
    pub fn hoi(
        &self,
        so: u64,
        loi: &[(Vai, String)],
        nong: f32,
        con: &dyn Fn() -> bool,
    ) -> Result<(String, bool), Loi> {
        let hat = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
        let (tra, rx) = mpsc::channel();
        let dung = Arc::new(AtomicBool::new(false));
        let cach = Cach { nong, toi_da: 1600, hat, ..Default::default() };
        self.gui(Viec::Hoi(HoiMay { so, loi: loi.to_vec(), cach, dung: dung.clone(), tra }));
        loop {
            match rx.recv_timeout(Duration::from_millis(250)) {
                Ok(r) => {
                    let d = r?;
                    if d.chu.trim().is_empty() {
                        return Err(Loi::moi("empty_completion", "AI trong máy"));
                    }
                    return Ok((d.chu.trim().to_string(), d.het == Het::DaiQua));
                }
                Err(mpsc::RecvTimeoutError::Timeout) if con() => {}
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    dung.store(true, Relaxed);
                    return Err(Loi::moi("aborted", ""));
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    return Err(Loi::moi(
                        "noi_ro",
                        "AI trong máy vừa gặp lỗi và đã tự khởi động lại. Bấm lại giúp mình",
                    ));
                }
            }
        }
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    #[ignore = "tải 2,6 GB rồi hỏi AI thật"]
    fn tai_va_hoi_that() {
        let d = std::env::temp_dir().join(format!("xuong_ai_{}", std::process::id()));
        let a = TrongMay::moi(d.clone(), Kho::default());
        println!("{}", a.tinh_trang());
        let t = Instant::now();
        a.tai();
        // dừng giữa chừng rồi tải tiếp, phần đã có phải còn nguyên
        thread::sleep(Duration::from_secs(4));
        a.dung_tai();
        while a.tinh_trang()["tt"] == "tai" {
            thread::sleep(Duration::from_millis(100));
        }
        println!("dừng ở {:.0} MB", a.tinh_trang()["da"].as_f64().unwrap() / 1e6);
        a.tai();
        loop {
            let v = a.tinh_trang();
            match v["tt"].as_str().unwrap() {
                "co" => break,
                "tai" | "kiem" => thread::sleep(Duration::from_millis(500)),
                _ => panic!("{v}"),
            }
        }
        println!("tải xong sau {:.0} giây", t.elapsed().as_secs_f32());
        for cau in ["Vì sao trời mưa? Trả lời đúng một câu.", "Kể ba con vật sống dưới nước, mỗi dòng một con."]
        {
            let t = Instant::now();
            let (chu, _) = a.hoi(1, &[(Vai::Nguoi, cau.into())], 0.4, &|| true).map_err(|e| e.chu).unwrap();
            println!("{cau} → {chu} ({:.1} giây)", t.elapsed().as_secs_f32());
            assert!(chu.chars().count() > 10);
        }
        a.xoa().map_err(|e| e.chu).unwrap();
        assert!(!a.san() && fs::read_dir(&d).unwrap().next().is_none());
        let _ = fs::remove_dir_all(d);
    }
}
