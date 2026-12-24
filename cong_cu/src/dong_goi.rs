//! Gói bản tải về cho Windows: tệp chạy, thư mục `trang/`, giấy phép và mấy dòng hướng dẫn, tất cả trong một tệp zip.
use crate::{dung, goc};
use std::{
    fs, io,
    path::{Path, PathBuf},
};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipWriter};

const DOC: &str = "XƯỞNG VIDEO
===========

Mở app
  Bấm đúp vào Xuong-video.exe. Đóng cửa sổ là app tự tắt.
  Nếu Windows hiện khung xanh «Windows protected your PC», bấm More info (Thông tin thêm) rồi Run anyway (Vẫn chạy).
  Khung này hiện vì app chưa mua chữ ký số.

AI
  Mở lên là app tự tìm các AI mạnh đang cho dùng miễn phí, không cần khoá. Tên con đang dùng hiện ở góc trên.
  Muốn dùng không giới hạn: bấm tên đó, rồi bấm «Tải về máy» ở phần «AI trong máy» (2,6 GB, một lần).
  Con này chạy ngay trên máy bạn, không cần mạng. Nó viết đơn giản hơn AI trên mạng.

Máy cần gì
  Windows 10 hoặc 11, có Edge hoặc Chrome (Windows nào cũng có sẵn Edge).
  Giọng đọc, hình, dựng video đều chạy ngay trên máy, không cần mạng.
  AI trong máy: RAM 8 GB là đủ, bộ xử lý từ khoảng năm 2015, trống 3 GB ổ đĩa, không cần card đồ hoạ.
  Vài dòng Pentium và Celeron không chạy được, app sẽ báo ngay trong hộp AI.

Dữ liệu nằm ở đâu
  Video đã lưu, khoá AI và AI trong máy nằm trong %LOCALAPPDATA%\\XuongVideo. Xoá thư mục đó là xoá hết dữ liệu của app.
  Gỡ app: xoá thư mục này và thư mục vừa nói, app không cài gì vào Windows.
";

fn gom(d: &Path, ra: &mut Vec<PathBuf>) -> io::Result<()> {
    for t in fs::read_dir(d)? {
        let t = t?;
        if t.file_type()?.is_dir() {
            gom(&t.path(), ra)?;
        } else {
            ra.push(t.path());
        }
    }
    Ok(())
}
pub fn goi(exe: &Path, zip: Option<&str>) {
    let g = goc();
    let trang = g.join("trang");
    if !exe.is_file() {
        dung(format!("Không thấy tệp {}", exe.display()));
    }
    if !trang.join("index.html").exists() || !trang.join("giong/muc_luc.json").exists() {
        dung("Thư mục trang/ chưa đủ. Chạy `cargo giong` rồi `cargo xay` trước.");
    }
    let ra = zip.map(PathBuf::from).unwrap_or_else(|| g.join("target/Xuong-video-windows.zip"));
    let r = (|| -> io::Result<()> {
        let mut z = ZipWriter::new(io::BufWriter::new(fs::File::create(&ra)?));
        let kieu =
            SimpleFileOptions::default().compression_method(CompressionMethod::Deflated).compression_level(Some(6));
        let mut them = |ten: &str, b: &[u8]| -> io::Result<()> {
            z.start_file(format!("Xuong-video/{ten}"), kieu)?;
            io::Write::write_all(&mut z, b)
        };
        // Notepad đọc đúng tiếng Việt khi có dấu BOM, và xuống dòng kiểu Windows
        let doc = format!("\u{feff}{DOC}").replace('\n', "\r\n");
        them("Xuong-video.exe", &fs::read(exe)?)?;
        them("Doc-truoc.txt", doc.as_bytes())?;
        them("Giay-phep.txt", &fs::read(g.join("NGUON_VA_GIAY_PHEP.txt"))?)?;
        let mut ds = vec![];
        gom(&trang, &mut ds)?;
        ds.sort();
        for f in &ds {
            let ten = f.strip_prefix(&g).map_err(io::Error::other)?.to_string_lossy().replace('\\', "/");
            them(&ten, &fs::read(f)?)?;
        }
        z.finish()?;
        Ok(())
    })();
    match r {
        Ok(()) => {
            println!("Đã gói {} ({:.0} MB)", ra.display(), fs::metadata(&ra).map_or(0.0, |m| m.len() as f64 / 1e6))
        }
        Err(e) => dung(format!("Chưa gói được: {e}")),
    }
}
