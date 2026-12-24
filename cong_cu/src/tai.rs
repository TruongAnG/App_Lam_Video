//! Tải hai bộ giọng miễn phí từ kho của dự án sherpa-onnx, soát mã SHA-256, rồi gói vào `app/`.
//! Tải bằng `curl`, có sẵn trong Windows 10 trở lên, macOS và Linux.
use crate::{dung, goc, goi};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::Command,
};

struct Bo {
    ten: &'static str,
    ma: &'static str,
    sha: &'static str,
    nang: &'static str,
}
const NGUON: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models";
const VIET: Bo = Bo {
    ten: "tiếng Việt, tiếng Anh và 29 thứ tiếng khác (Supertonic 3)",
    ma: "sherpa-onnx-supertonic-3-tts-int8-2026-05-11",
    sha: "82fa96f91c4ef8abaae3a14a3f4153facf88bed821d1f7331cec2700f432c427",
    nang: "129 MB",
};
const TRUNG: Bo = Bo {
    ten: "tiếng Trung (Kokoro v1.1-zh)",
    ma: "kokoro-int8-multi-lang-v1_1",
    sha: "259c9c8bc906d6078e4e0570421885dabb68b539c2f970fcbb890a58eeaf3e9c",
    nang: "147 MB",
};

fn ma_tep(f: &Path) -> std::io::Result<String> {
    let mut t = fs::File::open(f)?;
    let mut h = Sha256::new();
    let mut b = vec![0; 1 << 20];
    loop {
        let n = t.read(&mut b)?;
        if n == 0 {
            break;
        }
        h.update(&b[..n]);
    }
    Ok(h.finalize().iter().map(|x| format!("{x:02x}")).collect())
}
/// Mở nén ngay trong Rust, vì lệnh `tar` của Windows 10 không đọc được .bz2
fn mo_nen(nen: &Path, ra: &Path) -> std::io::Result<()> {
    let tep = std::io::BufReader::new(fs::File::open(nen)?);
    tar::Archive::new(bzip2::bufread::MultiBzDecoder::new(tep)).unpack(ra)
}
/// Tải, soát mã rồi mở nén. Trả về thư mục chứa bộ giọng gốc
fn lay(b: &Bo) -> PathBuf {
    let tm = goc().join("tai_ve");
    fs::create_dir_all(&tm).unwrap_or_else(|e| dung(e));
    let ra = tm.join(b.ma);
    let nen = tm.join(format!("{}.tar.bz2", b.ma));
    if !ma_tep(&nen).is_ok_and(|m| m == b.sha) {
        println!("Đang tải giọng {}, {}…", b.ten, b.nang);
        let link = format!("{NGUON}/{}.tar.bz2", b.ma);
        let tai = Command::new("curl").args(["-L", "--fail", "--progress-bar", "-o"]).arg(&nen).arg(&link).status();
        if !tai.is_ok_and(|s| s.success()) {
            dung(format!(
                "Tải bộ giọng chưa được. Kiểm tra mạng rồi chạy lại, hoặc tự tải {link} vào {}",
                tm.display()
            ));
        }
        let m = ma_tep(&nen).unwrap_or_else(|e| dung(e));
        if m != b.sha {
            dung(format!("Tệp tải về không đúng bản đã kiểm (mã {m}). Mình dừng ở đây cho an toàn."));
        }
    }
    println!("Đang mở nén…");
    mo_nen(&nen, &tm).unwrap_or_else(|e| dung(format!("Mở nén chưa được: {e}")));
    ra
}

pub fn giong(chon: Option<&str>) {
    let app = goc().join("app");
    if chon != Some("trung") {
        goi::supertonic(&lay(&VIET), &app.join("giong"));
    }
    if chon != Some("viet") {
        goi::kokoro(&lay(&TRUNG), &app.join("giong_trung"));
    }
    println!("Xong. Thư mục tai_ve/ xoá được rồi. Chạy `cargo xay` để đưa giọng vào app.");
}
