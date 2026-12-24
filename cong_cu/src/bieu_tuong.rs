//! Vẽ biểu tượng app bằng chính lõi vẽ, ra `app/bieu_tuong.png` và `app/bieu_tuong.ico` (16 tới 256 điểm).
use crate::{dung, goc};
use std::fs;

/// Bảng clapper trên nền xanh của app
const SVG: &str = r##"<svg viewBox="0 0 64 64">
<path d="M14 0h36a14 14 0 0 1 14 14v36a14 14 0 0 1-14 14H14A14 14 0 0 1 0 50V14A14 14 0 0 1 14 0z" fill="#0e6a4c"/>
<path d="M12 27h40v21a4 4 0 0 1-4 4H16a4 4 0 0 1-4-4z" fill="#ffffff"/>
<path d="M11.4 23.6 10 18.4a3 3 0 0 1 2.1-3.7l33.8-9a3 3 0 0 1 3.7 2.1l1.4 5.2z" fill="#ffd166"/>
<path d="M18.6 13 24.6 11.4 23.4 20.4 17.4 22zM31.2 9.6 37.2 8 36 17 30 18.6z" fill="#173b2f"/>
<path d="M27 32.6v13.8a1 1 0 0 0 1.5.9l11.8-6.9a1 1 0 0 0 0-1.8l-11.8-6.9a1 1 0 0 0-1.5.9z" fill="#0e6a4c"/>
</svg>"##;

fn png(px: &[u8], co: u32) -> Vec<u8> {
    let mut b = vec![];
    let mut e = png::Encoder::new(&mut b, co, co);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(px).unwrap();
    b
}
/// Ảnh kiểu BMP trong tệp ICO: các dòng xếp từ dưới lên, màu BGRA, kèm một mặt nạ để trống
fn bmp(px: &[u8], co: u32) -> Vec<u8> {
    let mut b = vec![];
    for x in [40, co, co * 2] {
        b.extend(x.to_le_bytes());
    }
    b.extend([1, 0, 32, 0]);
    b.extend([0; 24]);
    for d in px.chunks((co * 4) as usize).rev() {
        b.extend(d.chunks(4).flat_map(|p| [p[2], p[1], p[0], p[3]]));
    }
    b.extend(vec![0; (co.div_ceil(32) * 4 * co) as usize]);
    b
}
pub fn ve() {
    let h = loi::hinh::doc_svg("bieu_tuong", "", SVG).unwrap_or_else(|| dung("Hình biểu tượng bị hỏng"));
    loi::hinh::dat(h);
    let lay = |co: u32| loi::hinh::nho("bieu_tuong", co as i32).unwrap_or_default();
    let co = [16u32, 24, 32, 48, 64, 256];
    let anh: Vec<Vec<u8>> = co.iter().map(|c| if *c == 256 { png(&lay(*c), *c) } else { bmp(&lay(*c), *c) }).collect();
    let mut ico = vec![0, 0, 1, 0, co.len() as u8, 0];
    let mut tu = 6 + 16 * co.len();
    for (c, a) in co.iter().zip(&anh) {
        let c = (*c % 256) as u8;
        ico.extend([c, c, 0, 0, 1, 0, 32, 0]);
        ico.extend((a.len() as u32).to_le_bytes());
        ico.extend((tu as u32).to_le_bytes());
        tu += a.len();
    }
    ico.extend(anh.concat());
    let g = goc().join("app");
    let ghi = |t: &str, b: &[u8]| fs::write(g.join(t), b).unwrap_or_else(|e| dung(e));
    ghi("bieu_tuong.ico", &ico);
    ghi("bieu_tuong.png", &png(&lay(256), 256));
    println!("Đã vẽ app/bieu_tuong.png và app/bieu_tuong.ico");
}
