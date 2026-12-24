//! Dựng app ra thư mục `trang/`: biên dịch Rust sang WebAssembly rồi chép tài nguyên cạnh nó.
use crate::{dung, goc};
use std::{fs, io, path::Path, process::Command};

fn chep(tu: &Path, den: &Path) -> io::Result<()> {
    fs::create_dir_all(den)?;
    for t in fs::read_dir(tu)?.flatten() {
        let d = den.join(t.file_name());
        if t.file_type()?.is_dir() {
            chep(&t.path(), &d)?;
        } else {
            fs::copy(t.path(), d)?;
        }
    }
    Ok(())
}

pub fn xay(nhanh: bool) {
    let g = goc();
    let kieu = if nhanh { "release" } else { "web" };
    println!("Đang biên dịch{}…", if nhanh { "" } else { " (bản gọn nhất, mất vài phút)" });
    // thư mục biên dịch riêng, để cờ của bản web không lẫn với công cụ này
    let xong = Command::new(std::env::var("CARGO").unwrap_or("cargo".into()))
        .current_dir(&g)
        .args([
            "build",
            "-p",
            "web",
            "--target",
            "wasm32-unknown-unknown",
            "--target-dir",
            "target_web",
            "--profile",
            kieu,
        ])
        .status()
        .is_ok_and(|s| s.success());
    if !xong {
        dung("Biên dịch chưa được, xem lỗi ở trên.");
    }
    let trang = g.join("trang");
    let vao = g.join(format!("target_web/wasm32-unknown-unknown/{kieu}/xuong.wasm"));
    let mut b = wasm_bindgen_cli_support::Bindgen::new();
    b.no_modules(true)
        .expect("no_modules")
        .typescript(false)
        .remove_name_section(!nhanh)
        .out_name("xuong")
        .input_path(vao);
    b.generate(&trang).unwrap_or_else(|e| dung(format!("Không nối được lõi với trình duyệt: {e:#}")));

    let r = (|| -> io::Result<u64> {
        let co = fs::metadata(trang.join("xuong_bg.wasm"))?.len();
        let v = fs::read_to_string(g.join("web/index.html"))?;
        let (dau, duoi) =
            v.split_once("const CO = 1;").ok_or(io::Error::other("web/index.html thiếu dòng «const CO = 1;»"))?;
        fs::write(trang.join("index.html"), format!("{dau}const CO = {co};{duoi}"))?;
        fs::copy(g.join("web/tho.js"), trang.join("tho.js"))?;
        fs::copy(g.join("NGUON_VA_GIAY_PHEP.txt"), trang.join("giay_phep.txt"))?;
        fs::copy(g.join("app/anh_dai_dien.jpg"), trang.join("thumb.jpg"))?;
        fs::copy(g.join("app/bieu_tuong.png"), trang.join("bieu_tuong.png"))?;
        fs::copy(g.join("app/giao_dien.css"), trang.join("giao_dien.css"))?;
        for t in ["chu", "chu_ve", "hinh", "tieng", "nhac", "mau", "giong", "giong_trung"] {
            let tu = g.join("app").join(t);
            if tu.exists() {
                chep(&tu, &trang.join(t))?;
            }
        }
        Ok(co)
    })();
    match r {
        Ok(co) => println!("Xong. Lõi nặng {:.1} MB, nằm trong {}", co as f64 / 1e6, trang.display()),
        Err(e) => dung(format!("Chép tài nguyên chưa được: {e}")),
    }
    if !g.join("app/giong/muc_luc.json").exists() {
        println!("Chưa có bộ giọng đọc. Chạy `cargo giong` rồi `cargo xay` lại để nghe được giọng.");
    }
    println!("Mở app: cargo mo");
}
