//! Những điều chung về một dự án đã lưu: mã, dòng trong danh sách, dự án mới dựng từ dự án đang mở.
use crate::{du_an::ds, nen::*};
use loi::canh::*;

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Muc {
    pub ma: String,
    pub ten: String,
    pub luc: f64,
    pub kieu: String,
    pub giay: f64,
    pub chuyen_muc: String,
    pub dinh_dang: String,
    pub hinh: String,
}
/// Mã mới cho một dự án, xếp theo thời gian
pub fn ma_moi() -> String {
    format!("v{}{:03}", bay_gio() as u64, (ngau_nhien() * 1000.0) as u32)
}
/// Dự án của người dùng (khác với video mẫu của app)
pub fn cua_toi(ma: &str) -> bool {
    ma.starts_with('v')
}
/// Video gần đây của một chuyên mục: (tên, định dạng)
pub async fn gan_day(chuyen_muc: &str) -> Vec<(String, String)> {
    let c = chuyen_muc.trim().to_lowercase();
    if c.is_empty() {
        return vec![];
    }
    let ten_dd = |m: &str| crate::du_lieu::dinh_dang(m).map_or("tự do", |d| d.ten).to_string();
    ds().await
        .unwrap_or_default()
        .into_iter()
        .filter(|m| m.chuyen_muc.trim().to_lowercase() == c)
        .map(|m| (m.ten, ten_dd(&m.dinh_dang)))
        .collect()
}
/// Dự án mới lấy vẻ ngoài của video đang mở (kiểu hình, giọng, nhạc, khung) và đề bài vừa gõ.
/// Làm từ đầu thì ra một video mới, video cũ của người dùng vẫn nằm trong kho; làm lại từ giữa chừng thì ghi tiếp lên video đang làm.
pub fn moi_tu(goc: &DuAn, de: &De, tu_dau: bool) -> DuAn {
    let ngu = if de.ngu.is_empty() { goc.ngu.clone() } else { de.ngu.clone() };
    let giu = !tu_dau && cua_toi(&goc.ma);
    let doi_bo = (ngu == "zh") != (goc.ngu == "zh");
    DuAn {
        ma: if giu { goc.ma.clone() } else { ma_moi() },
        kieu: goc.kieu.clone(),
        khung: goc.khung.clone(),
        giong: if doi_bo { String::new() } else { goc.giong.clone() },
        toc_do: goc.toc_do,
        cao_do: goc.cao_do,
        nhac_to: goc.nhac_to,
        tieng_to: goc.tieng_to,
        phu_de: goc.phu_de,
        // chỉ mang theo nhân vật người dùng đã chọn cho video này; còn lại để người chọn hình tự đặt
        nhan_vat: de.nv.clone(),
        rieng: {
            let mut v = if giu {
                goc.rieng.clone()
            } else {
                goc.rieng.iter().filter(|r| cua_toi(&goc.ma) && r.anh.is_empty()).cloned().collect()
            };
            for a in &de.anh {
                if !v.iter().any(|x: &HinhRieng| x.ma == a.ma) {
                    v.push(a.clone());
                }
            }
            v
        },
        ngu,
        de: de.clone(),
        ..Default::default()
    }
}
