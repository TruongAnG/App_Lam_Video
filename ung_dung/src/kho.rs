//! Kho trên đĩa: mỗi ngăn một thư mục trong thư mục dữ liệu của app. Ngăn `am` giữ giọng người dùng đưa vào,
//! `anh` giữ ảnh, `khac` giữ những mẩu chữ nhỏ.
use crate::nen::{du_lieu, ghi_chac, lam_nen};
use std::path::PathBuf;

/// Tên tệp cho một khoá: chỉ nhận chữ, số, gạch, để không ai trỏ ra ngoài thư mục được
fn duong(ngan: &str, khoa: &str) -> Option<PathBuf> {
    let sach = |s: &str| {
        !s.is_empty() && s.len() < 80 && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
    };
    (sach(ngan) && sach(khoa)).then(|| du_lieu().join(ngan).join(format!("{khoa}.{}", duoi(ngan))))
}
fn duoi(ngan: &str) -> &'static str {
    match ngan {
        "am" => "wav",
        "anh" => "png",
        _ => "txt",
    }
}
pub async fn doc(ngan: &str, khoa: &str) -> Option<Vec<u8>> {
    let p = duong(ngan, khoa)?;
    lam_nen(move || std::fs::read(p).ok()).await.ok()?
}
pub async fn ghi(ngan: &str, khoa: &str, du: Vec<u8>) -> Result<(), String> {
    let p = duong(ngan, khoa).ok_or("Tên tệp không hợp lệ")?;
    lam_nen(move || ghi_chac(&p, &du).map_err(|e| loi_dia(&e))).await?
}
/// Lời báo dễ hiểu cho lỗi ghi đĩa
pub fn loi_dia(e: &std::io::Error) -> String {
    use std::io::ErrorKind::*;
    match e.kind() {
        StorageFull => "Ổ đĩa đầy, dọn bớt rồi thử lại".into(),
        PermissionDenied => "Windows không cho ghi vào chỗ này. Chọn thư mục khác rồi thử lại".into(),
        NotFound => "Không thấy tệp hoặc thư mục này nữa".into(),
        _ => format!("Chưa ghi được ra đĩa: {e}"),
    }
}

#[cfg(test)]
mod thu {
    #[test]
    fn khong_ra_ngoai_thu_muc() {
        assert!(super::duong("anh", "a17").is_some());
        for k in ["", "../x", "a/b", "a\\b", "..", "C:x"] {
            assert!(super::duong("anh", k).is_none(), "{k}");
        }
    }
}
