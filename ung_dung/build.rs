//! Gắn biểu tượng và tên app vào tệp .exe
fn main() {
    println!("cargo:rerun-if-changed=../app/bieu_tuong.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut r = winresource::WindowsResource::new();
    r.set_icon("../app/bieu_tuong.ico")
        .set("ProductName", "Xưởng video")
        .set("FileDescription", "Xưởng video")
        .set("InternalName", "xuong-video")
        .set("OriginalFilename", "Xuong-video.exe")
        .set_language(0x042A);
    if let Err(e) = r.compile() {
        println!("cargo:warning=Chưa gắn được biểu tượng: {e}");
    }
}
