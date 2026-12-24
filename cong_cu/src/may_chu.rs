//! Máy chủ nhỏ để mở app ngay trên máy: `cargo mo [cổng]`. Chỉ nghe trên 127.0.0.1, máy khác không vào được.
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    path::{Component, Path, PathBuf},
    thread,
};

fn loai(p: &Path) -> &'static str {
    match p.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json; charset=utf-8",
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
fn tim(goc: &Path, url: &str) -> Option<PathBuf> {
    let s = url.split(['?', '#']).next().unwrap_or("/").trim_start_matches('/');
    let s = if s.is_empty() { "index.html" } else { s };
    let p = Path::new(s);
    if p.components().all(|c| matches!(c, Component::Normal(_))) {
        Some(goc.join(p))
    } else {
        None
    }
}
fn tra(mut s: TcpStream, goc: &Path) -> std::io::Result<()> {
    let mut d = BufReader::new(s.try_clone()?);
    loop {
        let mut l = String::new();
        if d.read_line(&mut l)? == 0 {
            return Ok(());
        }
        let mut x = l.split_whitespace();
        let (cach, url) = (x.next().unwrap_or("").to_string(), x.next().unwrap_or("/").to_string());
        loop {
            let mut h = String::new();
            if d.read_line(&mut h)? == 0 || h.trim().is_empty() {
                break;
            }
        }
        let than = if cach == "GET" || cach == "HEAD" {
            tim(goc, &url).and_then(|p| fs::read(&p).ok().map(|b| (b, loai(&p))))
        } else {
            None
        };
        let (ma, b, l) = match than {
            Some((b, l)) => ("200 OK", b, l),
            None => ("404 Not Found", "Không có tệp này".into(), "text/plain; charset=utf-8"),
        };
        write!(
            s,
            "HTTP/1.1 {ma}\r\nContent-Type: {l}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\n\r\n",
            b.len()
        )?;
        if cach != "HEAD" {
            s.write_all(&b)?;
        }
    }
}
pub fn chay(goc: &Path, cong: u16) {
    if !goc.join("index.html").exists() {
        crate::dung("Chưa có thư mục trang/. Chạy `cargo xay` trước.");
    }
    let goc = goc.to_path_buf();
    let nghe = TcpListener::bind(("127.0.0.1", cong))
        .unwrap_or_else(|e| crate::dung(format!("Cổng {cong} đang bận ({e}). Thử: cargo mo {}", cong + 1)));
    println!("Xưởng video: mở http://127.0.0.1:{cong} bằng Chrome hoặc Edge. Bấm Ctrl+C để dừng.");
    for s in nghe.incoming().flatten() {
        let g = goc.clone();
        thread::spawn(move || {
            let _ = tra(s, &g);
        });
    }
}
#[cfg(test)]
mod thu_nghiem {
    #[test]
    fn khong_ra_ngoai() {
        let g = std::path::Path::new("/a/trang");
        assert!(super::tim(g, "/../bi_mat").is_none());
        assert!(super::tim(g, "/chu/../../x").is_none());
        assert_eq!(super::tim(g, "/").unwrap(), g.join("index.html"));
        assert_eq!(super::tim(g, "/mau/a5.json?x=1").unwrap(), g.join("mau/a5.json"));
    }
}
