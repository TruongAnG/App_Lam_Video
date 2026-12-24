//! Tệp chạy của Xưởng video: bật máy chủ trong máy, mở cửa sổ app, đóng cửa sổ thì tự tắt.
#![cfg_attr(windows, windows_subsystem = "windows")]
use std::{
    net::TcpListener,
    path::PathBuf,
    process::Child,
    thread,
    time::{Duration, Instant},
};
use ung_dung::{
    ai::{Ai, Noi},
    cua_so, khoa,
    may_chu::{self, MayChu},
    BAN, CONG,
};

/// Thư mục `trang` nằm cạnh tệp chạy, hoặc ở gốc repo khi đang phát triển
fn tim_trang() -> Option<PathBuf> {
    let canh = std::env::current_exe().ok()?.parent()?.join("trang");
    let goc = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../trang"));
    let ds = if cfg!(debug_assertions) { vec![canh, goc] } else { vec![canh] };
    ds.into_iter().find(|t| t.join("index.html").is_file())
}
/// Địa chỉ các hãng AI; bản dựng để thử thì đổi được để khỏi gọi ra ngoài
fn noi() -> Noi {
    let mut n = Noi::default();
    if cfg!(debug_assertions) {
        let ds = [
            ("GEMINI", &mut n.gemini),
            ("GROQ", &mut n.groq),
            ("WIKI", &mut n.wiki),
            ("TIN", &mut n.tin),
            ("OVH", &mut n.ovh),
            ("KILO", &mut n.kilo),
            ("OPENROUTER", &mut n.openrouter),
            ("KHO_CUA", &mut n.kho.cua),
            ("KHO", &mut n.kho.kho),
            ("KHO_SHA", &mut n.kho.sha),
        ];
        let lay = |k: &str| std::env::var(format!("XUONG_VIDEO_{k}")).ok();
        for (k, o) in ds {
            if let Some(v) = lay(k) {
                *o = v;
            }
        }
        if let Some(v) = lay("KHO_NANG").and_then(|v| v.parse().ok()) {
            n.kho.nang = v;
        }
    }
    n
}
/// Mở được cổng thì trả về cổng; app đang mở sẵn thì trả về cổng của nó.
/// `rieng` là luôn bật một bản mới, dù đang có bản khác chạy.
fn chon_cong(rieng: bool) -> Option<Result<(TcpListener, u16), u16>> {
    for cong in CONG..CONG + 10 {
        let het = Instant::now() + Duration::from_secs(16);
        loop {
            if let Ok(n) = TcpListener::bind(("127.0.0.1", cong)) {
                return Some(Ok((n, cong)));
            }
            if rieng {
                break;
            }
            match may_chu::dang_chay(cong) {
                // bản khác vừa đóng cửa sổ, chờ nó tắt hẳn rồi thế chỗ
                Some((ban, 0)) if ban != BAN && Instant::now() < het => thread::sleep(Duration::from_millis(500)),
                Some(_) => return Some(Err(cong)),
                None => break,
            }
        }
    }
    None
}
/// Chờ tới khi không còn cửa sổ nào mở
fn cho_dong(may: &MayChu, mut trinh_duyet: Option<Child>) {
    let mut da_mo = false;
    let mut vang = Instant::now();
    loop {
        thread::sleep(Duration::from_millis(500));
        if may.dang_mo() > 0 {
            (da_mo, vang) = (true, Instant::now());
            continue;
        }
        // trình duyệt còn chạy thì có thể trang chỉ đang tải lại, hoặc đang ngủ
        let con = trinh_duyet.as_mut().is_some_and(|c| matches!(c.try_wait(), Ok(None)));
        let cho = if con || !da_mo { 600 } else { 8 };
        if vang.elapsed() > Duration::from_secs(cho) {
            return;
        }
    }
}

fn main() {
    let khong_cua_so = std::env::args().any(|a| a == "--khong-cua-so");
    let Some(trang) = tim_trang() else {
        return cua_so::bao(
            "Không thấy thư mục «trang» nằm cạnh app.\n\nCó thể bạn đang mở app ngay trong tệp zip. Bấm chuột phải vào tệp zip, chọn Giải nén tất cả (Extract All), rồi mở app trong thư mục vừa giải nén.",
        );
    };
    let du_lieu = khoa::thu_muc();
    let _ = std::fs::create_dir_all(&du_lieu);
    let link = |cong: u16| format!("http://127.0.0.1:{cong}/");
    match chon_cong(khong_cua_so) {
        None => {
            cua_so::bao("App chưa bật được vì các cổng trong máy đều đang bận. Khởi động lại máy rồi mở lại giúp mình.")
        }
        Some(Err(cong)) => {
            cua_so::mo(&link(cong), &du_lieu);
        }
        Some(Ok((nghe, cong))) => {
            let may = MayChu::moi(trang, cong, Ai::moi(du_lieu.clone(), noi()));
            let m = may.clone();
            thread::spawn(move || m.chay(nghe));
            may.tim_ai(false);
            if khong_cua_so {
                println!("{}", link(cong));
                loop {
                    thread::park();
                }
            }
            let c = cua_so::mo(&link(cong), &du_lieu);
            cho_dong(&may, c);
        }
    }
}
