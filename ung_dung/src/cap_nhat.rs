//! Tự cập nhật: xem trang tải về có bản mới không, tải những phần đã đổi, xếp chờ rồi dùng ở lần mở app sau.
use crate::{
    goi::{self, Goi},
    hang::{khoa_an_toan, may_goi},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs::{self, OpenOptions},
    io::{Read, Write},
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering::*},
        Arc, Mutex, OnceLock,
    },
    thread,
    time::{Duration, Instant},
};
use ureq::Agent;

/// Trang để bản mới, ghi vào lúc dựng app. Bản tự dựng trên máy thì trống và không tự cập nhật.
pub const TRANG: Option<&str> = option_env!("XUONG_VIDEO_TRANG_TAI");
/// Bao lâu thì xem lại một lần
const NHIP: Duration = Duration::from_secs(6 * 3600);

/// Một tệp zip trên trang tải về
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tep {
    pub tep: String,
    pub nang: u64,
    pub sha: String,
}
/// Tệp `ban.json` trên trang tải về: bản mới nhất, và mỗi phần nằm ở tệp nào
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Ke {
    #[serde(flatten)]
    pub goi: Goi,
    pub tep: BTreeMap<String, Tep>,
}
impl Ke {
    fn tu(b: &[u8]) -> Option<Ke> {
        let goi = Goi::tu(b)?;
        let k: Ke = serde_json::from_slice(b).ok()?;
        let sach = |t: &Tep| {
            let ten = t.tep.strip_suffix(".zip").is_some_and(goi::ten_sach);
            ten && t.nang < 1 << 30 && t.sha.len() == 64 && t.sha.bytes().all(|c| c.is_ascii_hexdigit())
        };
        (goi.phan.keys().all(|p| k.tep.contains_key(p)) && k.tep.values().all(sach)).then_some(k)
    }
}

#[derive(Clone, PartialEq, Debug, Default)]
pub enum Tt {
    /// chưa xem lần nào
    #[default]
    Chua,
    Xem,
    MoiNhat,
    Tai {
        ban: String,
        da: u64,
        tong: u64,
    },
    /// bản này đã tải xong, mở lại app là dùng
    San(String),
    Loi(String),
}
static MAY: OnceLock<Arc<CapNhat>> = OnceLock::new();
/// Phần tự cập nhật của app đang chạy
pub fn may() -> Option<&'static Arc<CapNhat>> {
    MAY.get()
}
/// Gọi một lần lúc mở app
pub fn dat(c: Arc<CapNhat>) {
    let _ = MAY.set(c);
}
pub fn trang_thai() -> Tt {
    may().map_or(Tt::Chua, |c| c.tt())
}
pub struct CapNhat {
    app: PathBuf,
    trang: Option<String>,
    ban: String,
    may: Agent,
    tt: Mutex<Tt>,
    dang: AtomicBool,
    tu_dong: AtomicBool,
    /// gọi mỗi khi trạng thái đổi, để cửa sổ vẽ lại; kèm lúc gọi gần nhất
    bao: OnceLock<Box<dyn Fn() + Send + Sync>>,
    luc_bao: Mutex<Option<Instant>>,
}
impl CapNhat {
    /// `ban` là số bản của tệp đang chạy; bản đã cài thì lấy theo tệp kê nằm cạnh nó
    pub fn moi(app: PathBuf, trang: Option<String>, ban: &str) -> Arc<CapNhat> {
        let ban = Goi::doc(&app).map_or(ban.to_string(), |g| g.ban);
        Arc::new(CapNhat {
            // chỉ app cài bằng bộ cài mới tự thay mình được
            trang: trang.filter(|t| !t.is_empty() && app.join(goi::TEP).is_file()),
            app,
            ban,
            may: may_goi(1800),
            tt: Default::default(),
            dang: Default::default(),
            tu_dong: Default::default(),
            bao: Default::default(),
            luc_bao: Default::default(),
        })
    }
    /// App này có tự cập nhật được không
    pub fn duoc(&self) -> bool {
        self.trang.is_some()
    }
    pub fn ban(&self) -> &str {
        &self.ban
    }
    pub fn tt(&self) -> Tt {
        khoa_an_toan(&self.tt).clone()
    }
    pub fn dat_tu_dong(&self, co: bool) {
        self.tu_dong.store(co, Release);
    }
    pub fn khi_doi(&self, f: impl Fn() + Send + Sync + 'static) {
        let _ = self.bao.set(Box::new(f));
    }
    fn dat(&self, t: Tt) {
        let dang_tai = matches!(t, Tt::Tai { .. });
        *khoa_an_toan(&self.tt) = t;
        let mut l = khoa_an_toan(&self.luc_bao);
        // đang tải thì con số nhảy liên tục, vẽ lại vài lần mỗi giây là đủ
        if dang_tai && l.is_some_and(|l| l.elapsed() < Duration::from_millis(250)) {
            return;
        }
        *l = Some(Instant::now());
        drop(l);
        if let Some(f) = self.bao.get() {
            f();
        }
    }
    /// Xem lúc mở app, rồi cứ vài tiếng xem lại một lần
    pub fn chay_ngam(self: &Arc<Self>) {
        if !self.duoc() {
            return;
        }
        let me = self.clone();
        let _ = thread::Builder::new().name("cap_nhat".into()).spawn(move || {
            // để app mở xong đã
            thread::sleep(Duration::from_secs(12));
            let mut luc: Option<Instant> = None;
            loop {
                if me.tu_dong.load(Acquire) && luc.is_none_or(|l| l.elapsed() > NHIP) {
                    luc = Some(Instant::now());
                    me.xem();
                }
                thread::sleep(Duration::from_secs(60));
            }
        });
    }
    /// Xem một lần, có bản mới thì tải luôn. Chạy tới khi xong nên phải gọi ở luồng riêng.
    pub fn xem(&self) {
        let Some(trang) = &self.trang else { return };
        if self.dang.swap(true, AcqRel) {
            return;
        }
        if !matches!(self.tt(), Tt::San(_)) {
            self.dat(Tt::Xem);
        }
        match self.lam(trang) {
            Ok(t) => self.dat(t),
            // đã có bản chờ sẵn thì mất mạng cũng không sao
            Err(_) if matches!(self.tt(), Tt::San(_)) => {}
            Err(e) => self.dat(Tt::Loi(e)),
        }
        self.dang.store(false, Release);
    }
    fn lam(&self, trang: &str) -> Result<Tt, String> {
        let r = self.may.get(format!("{trang}/releases/latest/download/ban.json"));
        let r = r.config().timeout_global(Some(Duration::from_secs(40))).build().call();
        let mut r = r.map_err(|_| "Chưa ra được mạng để tìm bản mới".to_string())?;
        if r.status().as_u16() != 200 {
            return Err(format!("Trang tải về chưa mở được (mã {})", r.status().as_u16()));
        }
        let b = r.body_mut().with_config().limit(1 << 20).read_to_vec().map_err(|e| e.to_string())?;
        let k = Ke::tu(&b).ok_or("Bản kê trên trang tải về bị hỏng")?;
        let ban = &k.goi.ban;
        if !goi::moi_hon(ban, &self.ban) {
            return Ok(Tt::MoiNhat);
        }
        let moi = self.app.join("moi");
        if goi::dang_cho(&self.app).is_some_and(|g| g == k.goi) {
            return Ok(Tt::San(ban.clone()));
        }
        // lần trước tải dở một bản khác thì bỏ
        let dau = moi.join("dang_tai.txt");
        let ma = serde_json::to_string(&k.goi).map_err(|e| e.to_string())?;
        let dia = |e: std::io::Error| crate::kho::loi_dia(&e);
        if fs::read_to_string(&dau).ok().as_deref() != Some(&ma) {
            goi::xoa(&moi).map_err(dia)?;
            fs::create_dir_all(moi.join("tai")).map_err(dia)?;
            fs::write(&dau, &ma).map_err(dia)?;
        }
        let can: Vec<(String, Tep)> =
            k.goi.thieu(&self.app).into_iter().filter_map(|p| k.tep.get(&p).map(|t| (p.clone(), t.clone()))).collect();
        let tong = can.iter().map(|c| c.1.nang).sum::<u64>();
        if crate::trong_may::con_trong(&self.app).is_some_and(|c| c < tong * 3 + (200 << 20)) {
            return Err(format!("Ổ đĩa sắp đầy, cần trống chừng {} MB để cập nhật", (tong * 3 >> 20) + 200));
        }
        let mut xong = 0;
        for (p, t) in &can {
            let co = moi.join("tai").join(format!("{p}.xong"));
            if !co.is_file() {
                self.tai(&format!("{trang}/releases/download/v{ban}/{}", t.tep), t, &|n| {
                    self.dat(Tt::Tai { ban: ban.clone(), da: xong + n, tong })
                })?;
                let z = moi.join("tai").join(&t.tep);
                let f = fs::File::open(&z).map_err(dia)?;
                let mut f = zip::ZipArchive::new(f).map_err(|e| e.to_string())?;
                goi::xoa(&moi.join(p)).map_err(dia)?;
                goi::bung(&mut f, &moi.join(p), |x| Some(x.into()), &mut |_| true).map_err(dia)?;
                drop(f);
                goi::xoa(&z).map_err(dia)?;
                fs::write(&co, "").map_err(dia)?;
            }
            xong += t.nang;
        }
        goi::xoa(&moi.join("tai")).map_err(dia)?;
        goi::xoa(&dau).map_err(dia)?;
        goi::xep_hang(&self.app, &k.goi).map_err(dia)?;
        Ok(Tt::San(ban.clone()))
    }
    /// Tải một tệp, đứt mạng thì tải tiếp từ chỗ dở, xong thì so mã
    fn tai(&self, link: &str, t: &Tep, tien: &dyn Fn(u64)) -> Result<(), String> {
        let p = self.app.join("moi/tai").join(&t.tep);
        let dia = |e: std::io::Error| crate::kho::loi_dia(&e);
        let mut lan = 0;
        loop {
            let co = fs::metadata(&p).map_or(0, |m| m.len());
            tien(co.min(t.nang));
            if co >= t.nang {
                break;
            }
            let r = match self.khuc(link, &p, co, t.nang, tien) {
                Err(e) if e.starts_with("GHI:") => return Err(e[4..].to_string()),
                r => r,
            };
            let nay = fs::metadata(&p).map_or(0, |m| m.len());
            if r.is_err() || nay == co {
                // mạng chập chờn mà vẫn nhích được thì cứ tải tiếp
                lan = if nay > co { 1 } else { lan + 1 };
                if lan > 5 {
                    return Err("Mạng bị ngắt giữa chừng. Lần sau app tải tiếp phần còn lại".into());
                }
                thread::sleep(Duration::from_millis(500 << lan));
            }
        }
        if goi::sha_tep(&p).map_err(dia)?.eq_ignore_ascii_case(&t.sha) {
            return Ok(());
        }
        goi::xoa(&p).map_err(dia)?;
        Err("Tệp tải về không đúng bản gốc nên app đã bỏ, lần sau tải lại".into())
    }
    fn khuc(&self, link: &str, p: &std::path::Path, co: u64, nang: u64, tien: &dyn Fn(u64)) -> Result<(), String> {
        let mut q = self.may.get(link);
        if co > 0 {
            q = q.header("range", format!("bytes={co}-"));
        }
        let r = q.call().map_err(|e| e.to_string())?;
        let tiep = match r.status().as_u16() {
            200 => false,
            206 => true,
            ma => return Err(format!("mã {ma}")),
        };
        let ghi = |e: std::io::Error| format!("GHI:{}", crate::kho::loi_dia(&e));
        let mut f = OpenOptions::new().create(true).write(true).append(tiep).truncate(!tiep).open(p).map_err(ghi)?;
        let mut da = if tiep { co } else { 0 };
        let mut d = r.into_body().into_with_config().limit(nang + 1).reader();
        let mut b = vec![0u8; 256 << 10];
        while da < nang {
            let n = d.read(&mut b).map_err(|e| e.to_string())?;
            if n == 0 || da + n as u64 > nang {
                return Err("thiếu".into());
            }
            f.write_all(&b[..n]).map_err(ghi)?;
            da += n as u64;
            tien(da);
        }
        Ok(())
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::goi::thu::*;
    use std::{
        io::{BufRead, BufReader},
        net::TcpListener,
        path::Path,
        sync::atomic::AtomicUsize,
    };

    /// Trang tải về giả: đọc tệp trong một thư mục, có đọc từng khúc, và cắt ngang lần tải đầu của tệp lớn
    fn trang(d: PathBuf) -> (String, Arc<AtomicUsize>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let (u, so) = (format!("http://{}", l.local_addr().unwrap()), Arc::new(AtomicUsize::new(0)));
        let dem = so.clone();
        thread::spawn(move || {
            for s in l.incoming().flatten() {
                let mut r = BufReader::new(s.try_clone().unwrap());
                let (mut dau, mut tu) = (String::new(), 0usize);
                r.read_line(&mut dau).unwrap();
                let mut l = String::new();
                while r.read_line(&mut l).is_ok_and(|n| n > 2) {
                    if let Some(x) = l.to_lowercase().strip_prefix("range: bytes=") {
                        tu = x.trim().trim_end_matches('-').parse().unwrap();
                    }
                    l.clear();
                }
                let ten = dau.split(' ').nth(1).unwrap().rsplit('/').next().unwrap().to_string();
                let mut s = s;
                let Ok(b) = fs::read(d.join(&ten)) else {
                    let _ = s.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\nconnection: close\r\n\r\n");
                    continue;
                };
                let lan = dem.fetch_add(1, SeqCst);
                let ma = if tu > 0 { "206 Partial Content" } else { "200 OK" };
                let _ = write!(s, "HTTP/1.1 {ma}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n", b.len() - tu);
                let het = if ten == "mau.zip" && tu == 0 && lan < 3 { b.len() / 2 } else { b.len() };
                let _ = s.write_all(&b[tu..het]);
            }
        });
        (u, so)
    }
    fn dua_len(d: &Path, g: &Goi, phan: &[&str]) {
        let mut tep = BTreeMap::new();
        for p in g.phan.keys() {
            let f = d.join(format!("{p}.zip"));
            if phan.contains(&p.as_str()) {
                let ten = if p == "app" { goi::EXE } else { "a.txt" };
                nen(&f, b"", &[(ten, format!("{p} {}", g.ban).repeat(400).as_bytes())]);
            }
            let nang = fs::metadata(&f).map_or(10, |m| m.len());
            let sha = goi::sha_tep(&f).unwrap_or_else(|_| "0".repeat(64));
            tep.insert(p.clone(), Tep { tep: format!("{p}.zip"), nang, sha });
        }
        fs::write(d.join("ban.json"), serde_json::to_vec(&Ke { goi: g.clone(), tep }).unwrap()).unwrap();
    }

    #[test]
    fn tai_roi_thay() {
        let (d, w) = (thu_muc("cap_nhat"), thu_muc("trang_tai"));
        dung_app(&d, &goi("0.3.0", &[("app", "1"), ("giong", "g1"), ("mau", "m1")]));
        let (u, so) = trang(w.clone());
        let c = CapNhat::moi(d.clone(), Some(u), "0.3.0");
        assert!(c.duoc());
        // trang chưa có gì
        c.xem();
        assert!(matches!(c.tt(), Tt::Loi(e) if e.contains("404")));
        // cùng bản, hoặc bản cũ hơn
        for b in ["0.3.0", "0.2.9"] {
            dua_len(&w, &goi(b, &[("app", "1")]), &["app"]);
            c.xem();
            assert_eq!(c.tt(), Tt::MoiNhat);
        }
        // bản mới: giọng không đổi nên không tải, tệp mẫu đứt giữa chừng vẫn tải tiếp
        so.store(0, SeqCst);
        let g = goi("0.3.1", &[("app", "2"), ("giong", "g1"), ("mau", "m2")]);
        dua_len(&w, &g, &["app", "mau"]);
        c.xem();
        assert_eq!(c.tt(), Tt::San("0.3.1".into()));
        assert_eq!(so.load(SeqCst), 4, "bản kê, app, mẫu hai lần");
        assert_eq!(fs::read_to_string(d.join("kho/mau/a.txt")).unwrap(), "mau 0.3.0", "chưa mở lại thì chưa đổi");
        // xem lại lúc đã có bản chờ thì không tải nữa
        c.xem();
        assert_eq!((c.tt(), so.load(SeqCst)), (Tt::San("0.3.1".into()), 5));
        assert_eq!(goi::ap_dung(&d).unwrap().as_deref(), Some("0.3.1"));
        assert!(fs::read_to_string(d.join("kho/mau/a.txt")).unwrap().starts_with("mau 0.3.1"));
        assert_eq!(fs::read_to_string(d.join("kho/giong/a.txt")).unwrap(), "giong 0.3.0");
        for d in [d, w] {
            fs::remove_dir_all(d).unwrap();
        }
    }
    /// Hỏi GitHub thật: tệp ở trang tải về nằm sau một lần chuyển hướng sang máy chủ khác, đứt giữa chừng vẫn phải tải tiếp được
    #[test]
    #[ignore]
    fn tai_tu_github_that() {
        let d = thu_muc("github");
        fs::create_dir_all(d.join("moi/tai")).unwrap();
        let c = CapNhat::moi(d.clone(), None, "0.0.0");
        let ten = "ripgrep-14.1.1-i686-pc-windows-msvc.zip";
        let link = format!("https://github.com/BurntSushi/ripgrep/releases/download/14.1.1/{ten}");
        let ma = c.may.get(format!("{link}.sha256")).call().unwrap().body_mut().read_to_string().unwrap();
        let sha = ma.split_whitespace().find(|x| x.len() == 64).unwrap().to_string();
        let t = Tep { tep: ten.into(), nang: 1_918_749, sha };
        c.tai(&link, &t, &|_| ()).unwrap();
        OpenOptions::new().write(true).open(d.join("moi/tai").join(ten)).unwrap().set_len(700_000).unwrap();
        let it_nhat = AtomicUsize::new(usize::MAX);
        c.tai(&link, &t, &|n| {
            it_nhat.fetch_min(n as usize, SeqCst);
        })
        .unwrap();
        assert_eq!(it_nhat.load(SeqCst), 700_000, "tải tiếp chứ không tải lại từ đầu");
        fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn tep_bi_doi_thi_khong_nhan() {
        let (d, w) = (thu_muc("sai_ma"), thu_muc("trang_sai"));
        dung_app(&d, &goi("0.3.0", &[("app", "1")]));
        dua_len(&w, &goi("0.4.0", &[("app", "2")]), &["app"]);
        let mut b = fs::read(w.join("app.zip")).unwrap();
        b[40] ^= 1;
        fs::write(w.join("app.zip"), b).unwrap();
        let c = CapNhat::moi(d.clone(), Some(trang(w.clone()).0), "0.3.0");
        c.xem();
        assert!(matches!(c.tt(), Tt::Loi(e) if e.contains("không đúng bản gốc")));
        assert!(goi::dang_cho(&d).is_none() && goi::ap_dung(&d).unwrap().is_none());
        // không cài bằng bộ cài thì không tự cập nhật
        fs::remove_file(d.join(goi::TEP)).unwrap();
        assert!(!CapNhat::moi(d.clone(), Some("https://example.com".into()), "0.3.0").duoc());
        for d in [d, w] {
            fs::remove_dir_all(d).unwrap();
        }
    }
}
