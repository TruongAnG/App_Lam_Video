//! Máy chủ nhỏ chỉ nghe trên 127.0.0.1, máy khác không vào được: đưa các tệp của app cho cửa sổ,
//! và hỏi AI thay cho giao diện để khoá không bao giờ phải ra khỏi đây.
use crate::{
    ai::{Ai, Hoi, Loi},
    cua_so, BAN, TEN_MAY,
};
use nao::Vai;
use serde_json::{json, Value};
use std::{
    fs,
    io::{self, BufRead, BufReader, Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    path::{Component, Path, PathBuf},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
    thread,
    time::Duration,
};

/// Ảnh gửi kèm được đổi sang chữ nên yêu cầu có thể nặng vài chục MB
const THAN_TOI_DA: usize = 60_000_000;
/// Trang chỉ được dùng thứ nằm ngay trong app; mọi thứ ra mạng đều đi qua máy chủ này
const CSP: &str =
    "default-src 'self'; script-src 'self' 'unsafe-inline' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; \
    img-src 'self' data: blob:; media-src 'self' data: blob:; connect-src 'self' data: blob:; worker-src 'self' blob:; \
    object-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";

pub struct MayChu {
    trang: PathBuf,
    cong: u16,
    ai: Ai,
    /// Số cửa sổ đang mở
    song: AtomicUsize,
}
struct YeuCau {
    cach: String,
    duong: String,
    nha: String,
    goc: String,
    loai: String,
    than: Vec<u8>,
}

fn loai(p: &Path) -> &'static str {
    match p.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "txt" => "text/plain; charset=utf-8",
        "wasm" => "application/wasm",
        "mp3" => "audio/mpeg",
        "jpg" => "image/jpeg",
        "png" => "image/png",
        "svg" => "image/svg+xml",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        _ => "application/octet-stream",
    }
}
/// Đường dẫn trong thư mục trang; đường vòng ra ngoài thì từ chối
fn tim(goc: &Path, duong: &str) -> Option<PathBuf> {
    let s = duong.trim_start_matches('/');
    let p = Path::new(if s.is_empty() { "index.html" } else { s });
    let lanh = p.components().all(|c| matches!(c, Component::Normal(_))) && !s.contains(['\\', ':', '\0']);
    lanh.then(|| goc.join(p))
}
/// Đọc một yêu cầu; `None` là bên kia đã đóng
fn doc(d: &mut BufReader<TcpStream>) -> io::Result<Option<YeuCau>> {
    let hong = |s: &str| io::Error::new(io::ErrorKind::InvalidData, s.to_string());
    let mut dong = |con: &mut u64| -> io::Result<String> {
        let mut l = String::new();
        let n = d.by_ref().take(*con).read_line(&mut l)?;
        *con -= n as u64;
        if *con == 0 {
            return Err(hong("phần đầu dài quá"));
        }
        Ok(l)
    };
    let mut con = 65_536;
    let l = dong(&mut con)?;
    if l.is_empty() {
        return Ok(None);
    }
    let mut x = l.split_whitespace();
    let cach = x.next().unwrap_or("").to_string();
    let duong = x.next().unwrap_or("/").split(['?', '#']).next().unwrap_or("/").to_string();
    let mut y = YeuCau { cach, duong, nha: String::new(), goc: String::new(), loai: String::new(), than: vec![] };
    let mut dai = 0usize;
    loop {
        let l = dong(&mut con)?;
        let Some((k, v)) = l.trim_end().split_once(':') else { break };
        let v = v.trim();
        match k.to_ascii_lowercase().as_str() {
            "host" => y.nha = v.into(),
            "origin" => y.goc = v.into(),
            "content-type" => y.loai = v.to_ascii_lowercase(),
            "content-length" => dai = v.parse().map_err(|_| hong("độ dài sai"))?,
            "transfer-encoding" => return Err(hong("không nhận kiểu gửi này")),
            _ => {}
        }
    }
    if dai > THAN_TOI_DA {
        return Err(hong("gửi nhiều quá"));
    }
    y.than = vec![0; dai];
    d.read_exact(&mut y.than)?;
    Ok(Some(y))
}
fn gui(s: &mut TcpStream, ma: &str, loai: &str, b: &[u8], chi_dau: bool) -> io::Result<()> {
    write!(
        s,
        "HTTP/1.1 {ma}\r\nContent-Type: {loai}\r\nContent-Length: {}\r\nCache-Control: no-store\r\n\
         Content-Security-Policy: {CSP}\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\n\r\n",
        b.len()
    )?;
    if !chi_dau {
        s.write_all(b)?;
    }
    s.flush()
}
fn loi_json(l: &Loi) -> Value {
    json!({ "loi": { "ma": l.ma, "het_luot": l.het_luot, "cho": l.cho, "chu": l.chu } })
}
fn doc_hoi(v: &Value) -> Hoi {
    let co = |k: &str| v[k] == true;
    let ds = |k: &str| v[k].as_array().cloned().unwrap_or_default();
    Hoi {
        loi: ds("loi").iter().map(|x| (x[0] == true, x[1].as_str().unwrap_or("").to_string())).collect(),
        anh: ds("anh").iter().filter_map(|x| Some((x[0].as_str()?.to_string(), x[1].as_str()?.to_string()))).collect(),
        kho: co("kho"),
        tim: co("tim"),
        moi: co("moi"),
        soat: co("soat"),
        nhe: ds("nhe")
            .iter()
            .filter_map(|x| {
                let vai = match x[0].as_str()? {
                    "dan" => Vai::Dan,
                    "ai" => Vai::Ai,
                    _ => Vai::Nguoi,
                };
                Some((vai, x[1].as_str()?.to_string()))
            })
            .collect(),
        so: v["so"].as_u64().unwrap_or(0),
        lan: v["lan"].as_u64().unwrap_or(0),
    }
}

/// Cửa sổ còn chờ câu trả lời không; người dùng bấm dừng thì đường nối bị đóng
fn con_cho(s: &TcpStream) -> bool {
    let mut b = [0u8; 1];
    let _ = s.set_nonblocking(true);
    let r = s.peek(&mut b);
    let _ = s.set_nonblocking(false);
    match r {
        Ok(n) => n > 0,
        Err(e) => e.kind() == io::ErrorKind::WouldBlock,
    }
}

impl MayChu {
    pub fn moi(trang: PathBuf, cong: u16, ai: Ai) -> Arc<MayChu> {
        Arc::new(MayChu { trang, cong, ai, song: AtomicUsize::new(0) })
    }
    pub fn dang_mo(&self) -> usize {
        self.song.load(Ordering::Relaxed)
    }
    /// Đi tìm AI miễn phí ở luồng riêng, không bắt cửa sổ chờ
    pub fn tim_ai(self: &Arc<Self>, ep: bool) {
        let m = self.clone();
        thread::spawn(move || m.ai.tim_ai(ep));
    }
    /// Nghe mãi, mỗi kết nối một luồng
    pub fn chay(self: &Arc<Self>, nghe: TcpListener) {
        for s in nghe.incoming().flatten() {
            let m = self.clone();
            thread::spawn(move || {
                let _ = m.tra(s);
            });
        }
    }
    fn tra(self: &Arc<Self>, mut s: TcpStream) -> io::Result<()> {
        let _ = s.set_nodelay(true);
        let mut d = BufReader::new(s.try_clone()?);
        while let Some(y) = doc(&mut d)? {
            // tên khác 127.0.0.1 nghĩa là có trang lạ mượn tên miền để chui vào đây
            let nha = [format!("127.0.0.1:{}", self.cong), format!("localhost:{}", self.cong)];
            if !nha.contains(&y.nha) {
                return gui(
                    &mut s,
                    "403 Forbidden",
                    "text/plain; charset=utf-8",
                    "Chỗ này chỉ dành cho app".as_bytes(),
                    false,
                );
            }
            match (y.cach.as_str(), y.duong.as_str()) {
                ("GET", "/may/song") => return self.giu_song(&mut s),
                ("GET", "/may/tinh_trang") => self.gui_json(&mut s, &self.tinh_trang())?,
                ("POST", p) if p.starts_with("/may/") => {
                    // chỉ nhận lệnh từ chính trang của app, không nhận từ trang mạng nào khác
                    if !nha.iter().any(|n| y.goc == format!("http://{n}")) || !y.loai.starts_with("application/json") {
                        return gui(&mut s, "403 Forbidden", "text/plain; charset=utf-8", b"", false);
                    }
                    let v = serde_json::from_slice(&y.than).unwrap_or(Value::Null);
                    let r = self.viec(p, &v, &|| con_cho(&s));
                    self.gui_json(&mut s, &r)?;
                }
                ("GET" | "HEAD", p) => {
                    let tep = tim(&self.trang, p).and_then(|f| fs::read(&f).ok().map(|b| (b, loai(&f))));
                    let dau = y.cach == "HEAD";
                    match tep {
                        Some((b, l)) => gui(&mut s, "200 OK", l, &b, dau)?,
                        None => gui(
                            &mut s,
                            "404 Not Found",
                            "text/plain; charset=utf-8",
                            "Không có tệp này".as_bytes(),
                            dau,
                        )?,
                    }
                }
                _ => gui(&mut s, "405 Method Not Allowed", "text/plain; charset=utf-8", b"", false)?,
            }
        }
        Ok(())
    }
    fn gui_json(&self, s: &mut TcpStream, v: &Value) -> io::Result<()> {
        gui(s, "200 OK", "application/json; charset=utf-8", v.to_string().as_bytes(), false)
    }
    fn tinh_trang(&self) -> Value {
        let mut v = self.ai.tinh_trang();
        v["app"] = json!(TEN_MAY);
        v["ban"] = json!(BAN);
        v["mo"] = json!(self.dang_mo());
        v
    }
    fn viec(self: &Arc<Self>, p: &str, v: &Value, con: &dyn Fn() -> bool) -> Value {
        let chu = |k: &str| v[k].as_str().unwrap_or("");
        let xong = |r: Result<(), Loi>| match r {
            Ok(()) => self.tinh_trang(),
            Err(e) => loi_json(&e),
        };
        match p {
            "/may/noi" => {
                let r = self.ai.noi_khoa(chu("hang"), chu("khoa"));
                if r.is_ok() && chu("hang") == "openrouter" && !chu("khoa").is_empty() {
                    self.tim_ai(true);
                    // để câu trả lời kịp ghi là đang tìm
                    thread::sleep(Duration::from_millis(50));
                }
                xong(r)
            }
            "/may/hoi" => match self.ai.hoi(&doc_hoi(v), con) {
                Ok(d) => json!({ "chu": d.chu, "nguon": d.nguon, "cut": d.cut, "ai": d.ai, "may": d.may }),
                Err(e) => loi_json(&e),
            },
            "/may/viet" => json!({ "chu": self.ai.trong_may.dang_viet(v["so"].as_u64().unwrap_or(0)) }),
            "/may/tim_ai" => {
                self.tim_ai(true);
                thread::sleep(Duration::from_millis(50));
                self.tinh_trang()
            }
            "/may/ai_trong_may" => match chu("lam") {
                "tai" => {
                    self.ai.trong_may.tai();
                    self.tinh_trang()
                }
                "dung" => {
                    self.ai.trong_may.dung_tai();
                    self.tinh_trang()
                }
                "xoa" => xong(self.ai.trong_may.xoa()),
                _ => loi_json(&Loi::moi("khac", "Không có việc này")),
            },
            "/may/chi_may" => {
                let r = self.ai.dat_chi_may(v["co"] == true);
                if v["co"] == false {
                    self.tim_ai(false);
                }
                xong(r)
            }
            "/may/doc_link" => match self.ai.doc_link(chu("link")) {
                Ok(t) => json!({ "ten": t.ten, "link": t.link, "chu": t.chu }),
                Err(e) => json!({ "loi": { "ma": "noi_ro", "chu": e } }),
            },
            // link mở bằng trình duyệt quen dùng, nơi người dùng đã đăng nhập sẵn
            "/may/mo_link" => {
                let l = chu("link");
                let duoc =
                    l.starts_with("https://") && !l.contains(|c: char| c.is_whitespace() || c.is_control() || c == '"');
                json!({ "xong": duoc && cua_so::mo_ngoai(l) })
            }
            _ => json!({ "loi": { "ma": "khac", "chu": "Không có việc này" } }),
        }
    }
    /// Cửa sổ còn mở thì đường này còn nối, nhờ vậy app biết lúc nào nên tự tắt
    fn giu_song(&self, s: &mut TcpStream) -> io::Result<()> {
        struct Dem<'a>(&'a AtomicUsize);
        impl Drop for Dem<'_> {
            fn drop(&mut self) {
                self.0.fetch_sub(1, Ordering::Relaxed);
            }
        }
        self.song.fetch_add(1, Ordering::Relaxed);
        let _d = Dem(&self.song);
        s.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\n\r\n")?;
        loop {
            s.write_all(b":\n\n")?;
            s.flush()?;
            thread::sleep(Duration::from_secs(2));
        }
    }
}

/// Hỏi xem ở cổng này có phải app đang chạy sẵn không. Trả về (bản, số cửa sổ đang mở).
pub fn dang_chay(cong: u16) -> Option<(String, u64)> {
    let mut s =
        TcpStream::connect_timeout(&SocketAddr::from((Ipv4Addr::LOCALHOST, cong)), Duration::from_secs(2)).ok()?;
    s.set_read_timeout(Some(Duration::from_secs(2))).ok()?;
    write!(s, "GET /may/tinh_trang HTTP/1.1\r\nHost: 127.0.0.1:{cong}\r\n\r\n").ok()?;
    let mut b = vec![];
    // máy chủ giữ đường nối nên đọc tới khi đủ khối JSON thì thôi
    let mut m = [0u8; 2048];
    while b.len() < 8192 {
        let n = s.read(&mut m).ok()?;
        b.extend_from_slice(&m[..n]);
        let t = String::from_utf8_lossy(&b);
        if let Some((_, than)) = t.split_once("\r\n\r\n") {
            if let Ok(v) = serde_json::from_str::<Value>(than) {
                return (v["app"] == TEN_MAY)
                    .then(|| (v["ban"].as_str().unwrap_or("").into(), v["mo"].as_u64().unwrap_or(0)));
            }
        }
        if n == 0 {
            break;
        }
    }
    None
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::ai::Noi;
    fn hoi(cong: u16, s: &str) -> String {
        let mut c = TcpStream::connect(("127.0.0.1", cong)).unwrap();
        c.write_all(s.as_bytes()).unwrap();
        // đóng đường gửi trong lúc chờ AI nghĩa là bỏ đi, nên câu hỏi thì giữ nguyên đường nối
        let giu = s.starts_with("POST");
        if !giu {
            let _ = c.shutdown(std::net::Shutdown::Write);
        }
        c.set_read_timeout(Some(Duration::from_millis(if giu { 800 } else { 5000 }))).unwrap();
        let mut r = vec![];
        let _ = c.read_to_end(&mut r);
        String::from_utf8_lossy(&r).into()
    }
    #[test]
    fn khong_ra_ngoai() {
        let g = Path::new("/a/trang");
        for x in ["/../bi_mat", "/chu/../../x", "/c:/x", "/..\\x", "//etc/../x"] {
            assert!(tim(g, x).is_none(), "{x}");
        }
        assert_eq!(tim(g, "/").unwrap(), g.join("index.html"));
        assert_eq!(tim(g, "/mau/a5.json").unwrap(), g.join("mau/a5.json"));
    }
    #[test]
    fn cua_va_khoa() {
        let d = std::env::temp_dir().join(format!("xuong_may_{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("index.html"), "chào").unwrap();
        fs::write(d.join("ai_config.json"), r#"{"api_keys":{"gemini":"BIMAT123"}}"#).unwrap();
        let n = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let cong = n.local_addr().unwrap().port();
        let khong = "http://127.0.0.1:1".to_string();
        let noi = Noi { gemini: khong.clone(), groq: khong, ..Default::default() };
        let m = MayChu::moi(d.clone(), cong, Ai::moi(d.clone(), noi));
        thread::spawn(move || m.chay(n));
        let get = |p: &str, nha: &str| hoi(cong, &format!("GET {p} HTTP/1.1\r\nHost: {nha}\r\n\r\n"));
        let nha = format!("127.0.0.1:{cong}");
        assert!(get("/", &nha).ends_with("chào"));
        assert!(get("/khong_co", &nha).starts_with("HTTP/1.1 404"));
        assert!(get("/", "xau.example").starts_with("HTTP/1.1 403"));
        let tt = get("/may/tinh_trang", &nha);
        assert!(tt.contains("\"gemini\":true") && !tt.contains("BIMAT"));
        assert_eq!(dang_chay(cong), Some((BAN.to_string(), 0)));
        let post = |goc: &str, loai: &str| {
            let b = r#"{"loi":[[true,"chào"]]}"#;
            hoi(cong, &format!("POST /may/hoi HTTP/1.1\r\nHost: {nha}\r\nOrigin: {goc}\r\nContent-Type: {loai}\r\nContent-Length: {}\r\n\r\n{b}", b.len()))
        };
        assert!(post("https://xau.example", "application/json").starts_with("HTTP/1.1 403"));
        assert!(post(&format!("http://{nha}"), "text/plain").starts_with("HTTP/1.1 403"));
        let r = post(&format!("http://{nha}"), "application/json");
        assert!(r.contains("mat_mang") && !r.contains("BIMAT"), "{r}");
        fs::remove_dir_all(&d).unwrap();
    }
}
