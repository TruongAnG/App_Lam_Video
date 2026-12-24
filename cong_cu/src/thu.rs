//! Thử bản tải về như một người dùng: mở app bằng Edge hoặc Chrome thật, dựng một video ngắn từ chữ, lưu ra MP4,
//! nối AI bằng khoá sai, rồi đóng cửa sổ xem app có tự tắt không. Ảnh chụp từng bước nằm trong `target/thu/`.
//!
//!   cargo run --release -p cong_cu -- thu <tệp chạy>
use crate::{dung, goc};
use base64::Engine;
use serde_json::{json, Value};
use std::{
    fs,
    net::TcpStream,
    path::{Path, PathBuf},
    process::{Child, Command},
    thread::sleep,
    time::{Duration, Instant},
};
use tungstenite::{Message, WebSocket};

/// App được bảo gọi tệp này thay cho trình duyệt. Ở đây mở trình duyệt thật kèm cổng điều khiển, rồi chờ nó đóng.
pub fn thay_trinh_duyet(ts: &[String]) -> ! {
    let t = ung_dung::cua_so::tim().unwrap_or_else(|| dung("Máy này không có Edge hay Chrome"));
    let mut l = Command::new(t);
    l.args(ts).arg("--remote-debugging-port=0");
    if cfg!(target_os = "linux") {
        l.arg("--no-sandbox");
    }
    std::process::exit(l.status().ok().and_then(|s| s.code()).unwrap_or(1))
}

const JS: &str = r#"
const $ = (s) => document.querySelector(s);
const cho = async (f, giay) => {
  for (const t = Date.now(); Date.now() - t < giay * 1000; await new Promise((x) => setTimeout(x, 100))) { const v = f(); if (v) return v; }
  throw new Error('chờ quá ' + giay + ' giây: ' + f);
};
const nut = (chu) => [...document.querySelectorAll('button')].find((b) => b.innerText.trim() === chu && !b.disabled);
const bam = async (chu) => (await cho(() => nut(chu), 15)).click();
const go = (o, chu) => { o.value = chu; o.dispatchEvent(new Event('input', { bubbles: true })); };
"#;

/// Đường điều khiển trình duyệt (Chrome DevTools Protocol)
struct Trang {
    ws: WebSocket<TcpStream>,
    so: u64,
    loi: Vec<String>,
}
impl Trang {
    fn noi(cong: u16) -> Result<Trang, String> {
        let c = |e: String| format!("không nối được vào trình duyệt: {e}");
        let hoi = ureq::Agent::config_builder()
            .proxy(None)
            .build()
            .new_agent()
            .get(format!("http://127.0.0.1:{cong}/json/list"))
            .call();
        let t = hoi.and_then(|mut r| r.body_mut().read_to_string()).map_err(|e| c(e.to_string()))?;
        let ds: Value = serde_json::from_str(&t).map_err(|e| c(e.to_string()))?;
        let link = ds
            .as_array()
            .and_then(|a| {
                a.iter().find(|x| x["type"] == "page" && x["url"].as_str().unwrap_or("").contains("127.0.0.1"))
            })
            .and_then(|x| x["webSocketDebuggerUrl"].as_str())
            .ok_or_else(|| c(format!("chưa thấy cửa sổ app trong {ds}")))?;
        let s = TcpStream::connect(("127.0.0.1", cong)).map_err(|e| c(e.to_string()))?;
        let _ = s.set_read_timeout(Some(Duration::from_secs(400)));
        let (ws, _) = tungstenite::client(link, s).map_err(|e| c(e.to_string()))?;
        Ok(Trang { ws, so: 0, loi: vec![] })
    }
    fn goi(&mut self, viec: &str, ts: Value) -> Result<Value, String> {
        self.so += 1;
        let so = self.so;
        self.ws
            .send(Message::text(json!({ "id": so, "method": viec, "params": ts }).to_string()))
            .map_err(|e| e.to_string())?;
        loop {
            let m = self.ws.read().map_err(|e| format!("{viec}: {e}"))?;
            let Ok(v) = serde_json::from_str::<Value>(m.to_text().unwrap_or("")) else { continue };
            let p = &v["params"];
            match v["method"].as_str().unwrap_or("") {
                "Runtime.exceptionThrown" => self.loi.push(p["exceptionDetails"].to_string()),
                "Log.entryAdded" if p["entry"]["level"] == "error" => self.loi.push(p["entry"].to_string()),
                "Runtime.consoleAPICalled" if p["type"] == "error" => self.loi.push(p["args"].to_string()),
                _ => {}
            }
            if v["id"] == so {
                return v.get("error").map_or(Ok(v["result"].clone()), |e| Err(format!("{viec}: {e}")));
            }
        }
    }
    fn js(&mut self, ma: &str) -> Result<String, String> {
        let ma = format!("(async () => {{ {JS} {ma} }})()");
        let r = self.goi(
            "Runtime.evaluate",
            json!({ "expression": ma, "awaitPromise": true, "returnByValue": true, "userGesture": true }),
        )?;
        match r.get("exceptionDetails") {
            Some(e) => Err(e["exception"]["description"]
                .as_str()
                .unwrap_or(&e.to_string())
                .lines()
                .next()
                .unwrap_or("")
                .into()),
            None => Ok(r["result"]["value"].as_str().unwrap_or("").replace('\n', " | ")),
        }
    }
    fn chup(&mut self, tep: &Path) {
        let r = self.goi("Page.captureScreenshot", json!({ "format": "png" })).unwrap_or_default();
        if let Ok(b) = base64::engine::general_purpose::STANDARD.decode(r["data"].as_str().unwrap_or("")) {
            let _ = fs::write(tep, b);
        }
    }
}

/// Thử lại tới khi được, hoặc hết giờ thì báo lỗi của lần thử cuối
fn cho<T>(viec: &str, giay: u64, mut f: impl FnMut() -> Result<T, String>) -> Result<T, String> {
    let t = Instant::now();
    loop {
        match f() {
            Ok(v) => return Ok(v),
            Err(e) if t.elapsed() > Duration::from_secs(giay) => {
                return Err(format!("{viec}: chờ quá {giay} giây ({e})"))
            }
            Err(_) => sleep(Duration::from_millis(200)),
        }
    }
}

/// Từng việc: tên, mã chạy trong trang
const VIEC: [(&str, &str); 5] = [
    (
        "mo",
        "await cho(() => $('.phim canvas') && !$('.cho_mo'), 90); await new Promise((x) => setTimeout(x, 1500)); return $('.dau').innerText + '\\n' + $('.chan').innerText;",
    ),
    (
        "dung",
        "go($('#de'), 'Con mèo gạt ly nước xuống đất. Rồi nó nhìn bạn chằm chằm.'); await bam('Dựng nhanh, không dùng AI');
         await cho(() => $('.tt_luu').innerText !== 'Video mẫu', 20); await cho(() => !$('.dong_tai'), 240); await new Promise((x) => setTimeout(x, 1500));
         return document.querySelectorAll('.canh').length + ' cảnh, ' + $('.phat').parentElement.querySelector('.gio').innerText;",
    ),
    (
        "noi_ai",
        "$('.nut_ai').click(); await cho(() => $('dialog[open] summary'), 10); await cho(() => !$('dialog .dang_tim'), 120);
         const ds = [...document.querySelectorAll('.ds_ai li')].map((l) => l.innerText.replace(/\\n+/g, ' ')).join(', ');
         if (!$('dialog details').open) $('dialog summary').click();
         const o = await cho(() => $('#khoa_gemini'), 10); go(o, 'khoa-thu');
         (await cho(() => o.closest('.o_khoa').querySelector('.chinh:enabled'), 10)).click();
         const b = await cho(() => $('dialog .chu_loi'), 60); return 'AI tìm được: ' + (ds || 'chưa có con nào') + '. Khoá sai: ' + b.innerText;",
    ),
    (
        "xuat",
        "$('dialog[open]') && $('dialog [aria-label=\"Đóng\"]').click(); await cho(() => !$('dialog[open]'), 5); await bam('Lưu video'); await bam('HD, xong nhanh hơn'); await bam('Bắt đầu');
         await cho(() => $('dialog video') || $('dialog .bao_loi'), 300); if ($('dialog .bao_loi')) throw new Error($('dialog .bao_loi').innerText); return $('dialog').innerText;",
    ),
    ("tai_ve", "[...document.querySelectorAll('dialog button')].find((b) => b.innerText.startsWith('Tải về máy')).click(); await new Promise((x) => setTimeout(x, 1000)); return ($('.bao_tin') || document.body).innerText;"),
];

fn lam(exe: &Path, du_lieu: &Path, ra: &Path, app: &mut Option<Child>) -> Result<(), String> {
    let t0 = Instant::now();
    let ghi = |ten: &str, chu: &str| {
        println!("{:6.1}s  {ten}: {}", t0.elapsed().as_secs_f32(), chu.chars().take(400).collect::<String>())
    };
    let minh = std::env::current_exe().map_err(|e| e.to_string())?;
    let c = Command::new(exe).env("XUONG_VIDEO_DU_LIEU", du_lieu).env("XUONG_VIDEO_TRINH_DUYET", minh).spawn();
    *app = Some(c.map_err(|e| format!("không chạy được {}: {e}", exe.display()))?);
    let so = du_lieu.join("cua_so/DevToolsActivePort");
    let cong = cho("mở cửa sổ", 60, || {
        let t = fs::read_to_string(&so).map_err(|e| e.to_string())?;
        t.lines().next().unwrap_or("").parse().map_err(|_| "chưa có số cổng".to_string())
    })?;
    let mut t = cho("thấy trang app", 30, || Trang::noi(cong))?;
    for v in ["Runtime.enable", "Log.enable", "Page.enable"] {
        t.goi(v, json!({}))?;
    }
    ghi("trình duyệt", t.goi("Browser.getVersion", json!({}))?["product"].as_str().unwrap_or("?"));
    let tai = du_lieu.join("tai_ve");
    fs::create_dir_all(&tai).map_err(|e| e.to_string())?;
    t.goi("Browser.setDownloadBehavior", json!({ "behavior": "allow", "downloadPath": tai }))?;
    for (ten, ma) in VIEC {
        let r = t.js(ma);
        t.chup(&ra.join(format!("{ten}.png")));
        match r {
            Ok(s) => ghi(ten, &s),
            Err(e) => return Err(format!("{ten}: {e}\n{}", t.loi.join("\n"))),
        }
    }
    let phim = cho("lưu tệp MP4", 60, || {
        let ds = fs::read_dir(&tai).map_err(|e| e.to_string())?.flatten().map(|f| f.path());
        let f = ds.into_iter().find(|f| f.extension().is_some_and(|x| x == "mp4")).ok_or("chưa thấy tệp")?;
        fs::read(f).ok().filter(|b| b.len() > 10_000).ok_or("tệp còn trống".into())
    })?;
    let co = |k: &[u8]| phim.windows(k.len()).any(|w| w == k);
    if &phim[4..8] != b"ftyp" || !co(b"avc1") || !co(b"mp4a") {
        return Err("tệp MP4 không đủ hình và tiếng".into());
    }
    fs::write(ra.join("thu.mp4"), &phim).map_err(|e| e.to_string())?;
    ghi("tệp MP4", &format!("{} KB, có hình H.264 và tiếng AAC", phim.len() / 1000));
    if !t.loi.is_empty() {
        return Err(format!("trang có báo lỗi:\n{}", t.loi.join("\n")));
    }
    let _ = t.goi("Browser.close", json!({}));
    let c = app.as_mut().expect("app đang chạy");
    let ma =
        cho("app tự tắt sau khi đóng cửa sổ", 40, || c.try_wait().ok().flatten().ok_or("còn chạy".into()))?;
    *app = None;
    ghi("đóng cửa sổ", &format!("app tự tắt, {ma}"));
    Ok(())
}

pub fn thu(exe: &str) {
    let exe = fs::canonicalize(exe).unwrap_or_else(|e| dung(format!("{exe}: {e}")));
    let ra = goc().join("target/thu");
    let du_lieu: PathBuf = std::env::temp_dir().join(format!("xuong_video_thu_{}", std::process::id()));
    for d in [&ra, &du_lieu] {
        fs::create_dir_all(d).unwrap_or_else(|e| dung(e));
    }
    let mut app = None;
    let r = lam(&exe, &du_lieu, &ra, &mut app);
    if let Some(mut c) = app {
        let _ = c.kill();
    }
    let _ = fs::remove_dir_all(&du_lieu);
    match r {
        Ok(()) => println!("Chạy tốt. Ảnh và video thử nằm trong {}", ra.display()),
        Err(e) => dung(format!("Hỏng ở bước {e}")),
    }
}
