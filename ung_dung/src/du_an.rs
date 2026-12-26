//! Lưu và mở lại dự án. Mỗi video là ba tệp trong thư mục `du_an`: ruột dự án, dòng tóm tắt để mở danh sách cho nhanh, ảnh bìa.
pub use crate::muc::{cua_toi, gan_day, ma_moi, moi_tu, Muc};
use crate::{
    kho::loi_dia,
    may::May,
    nen::{du_lieu, *},
};
use loi::canh::*;
use serde_json::{json, Value};
use std::{
    cell::Cell,
    fs,
    path::{Path, PathBuf},
    rc::Rc,
};

thread_local! {
    /// đang ghi, và có sửa thêm trong lúc ghi
    static DANG: Cell<(bool, bool)> = const { Cell::new((false, false)) };
}
fn noi() -> PathBuf {
    du_lieu().join("du_an")
}
/// Mã dự án chỉ gồm chữ và số, nên không trỏ ra ngoài thư mục được
fn hop_le(ma: &str) -> bool {
    cua_toi(ma) && ma.len() < 40 && ma.chars().all(|c| c.is_ascii_alphanumeric())
}
fn doc_muc(d: &Path, ma: &str) -> Option<Muc> {
    let v: Value = serde_json::from_slice(&fs::read(d.join(format!("{ma}.muc.json"))).ok()?).ok()?;
    let c = |k: &str| v[k].as_str().unwrap_or("").to_string();
    let bia = d.join(format!("{ma}.jpg"));
    Some(Muc {
        ma: ma.into(),
        ten: c("ten"),
        luc: v["luc"].as_f64().unwrap_or(0.0),
        kieu: c("kieu"),
        giay: v["giay"].as_f64().unwrap_or(0.0),
        chuyen_muc: c("chuyen_muc"),
        dinh_dang: c("dinh_dang"),
        hinh: if bia.is_file() { bia.to_string_lossy().into_owned() } else { String::new() },
    })
}
/// Mọi dự án đã lưu, mới nhất trước
pub async fn ds() -> Result<Vec<Muc>, String> {
    let d = noi();
    lam_nen(move || {
        let mut v: Vec<Muc> = fs::read_dir(&d)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|f| {
                let ten = f.file_name().into_string().ok()?;
                let ma = ten.strip_suffix(".muc.json").filter(|m| hop_le(m))?;
                doc_muc(&d, ma).filter(|_| d.join(format!("{ma}.json")).is_file())
            })
            .collect();
        v.sort_by(|a, b| b.luc.total_cmp(&a.luc));
        v
    })
    .await
}
pub async fn doc(ma: &str) -> Result<DuAn, String> {
    if !hop_le(ma) {
        return Err("Không thấy video này nữa".into());
    }
    let p = noi().join(format!("{ma}.json"));
    let b = lam_nen(move || fs::read(p)).await?.map_err(|_| "Không thấy video này nữa".to_string())?;
    let mut da: DuAn = serde_json::from_slice(&b).map_err(|e| format!("Tệp dự án hỏng: {e}"))?;
    da.ma = ma.into();
    Ok(da)
}
pub async fn xoa(ma: &str) -> Result<(), String> {
    if !hop_le(ma) {
        return Ok(());
    }
    let (d, ma) = (noi(), ma.to_string());
    lam_nen(move || {
        for duoi in ["muc.json", "jpg", "json"] {
            match fs::remove_file(d.join(format!("{ma}.{duoi}"))) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(loi_dia(&e)),
                _ => {}
            }
        }
        Ok(())
    })
    .await?
}
impl May {
    /// Lưu dự án đang mở. Mỗi lúc chỉ một lần ghi; có sửa thêm thì ghi tiếp sau.
    pub async fn luu_du_an(self: &Rc<Self>) {
        if DANG.get().0 {
            DANG.set((true, true));
            return;
        }
        loop {
            DANG.set((true, false));
            let da = self.s.da.get();
            if !hop_le(&da.ma) || da.canh.is_empty() {
                break;
            }
            let (muc, du, bia) = self.goi_luu(&da);
            let (d, ma) = (noi(), da.ma.clone());
            let r = lam_nen(move || ghi_du_an(&d, &ma, &muc, &du, bia)).await.and_then(|r| r);
            match r {
                Ok(()) => {
                    if self.s.da.with(|d| *d == da) {
                        self.s.luu.set(true);
                    }
                }
                Err(e) => {
                    self.loi(format!("Chưa lưu được dự án. {e}"));
                    break;
                }
            }
            if !DANG.get().1 {
                break;
            }
            cho(800).await;
        }
        DANG.set((false, false));
    }
    /// Lưu ngay trên luồng này, dùng lúc đóng app
    pub fn luu_ngay(&self) {
        let da = self.s.da.get();
        if !self.s.luu.get() && hop_le(&da.ma) && !da.canh.is_empty() {
            let (muc, du, bia) = self.goi_luu(&da);
            let _ = ghi_du_an(&noi(), &da.ma, &muc, &du, bia);
        }
    }
    #[allow(clippy::type_complexity)]
    fn goi_luu(&self, da: &DuAn) -> (Vec<u8>, Vec<u8>, Option<(usize, usize, Vec<u8>)>) {
        let ten = if da.ten.is_empty() { da.canh[0].loi.chars().take(60).collect::<String>() } else { da.ten.clone() };
        let muc = json!({
            "ten": ten, "luc": bay_gio(), "kieu": da.kieu, "giay": self.s.dai().round(),
            "chuyen_muc": da.de.chuyen_muc.trim(), "dinh_dang": da.dinh_dang,
        });
        let bia = self.bia.borrow().as_ref().filter(|b| b.0 == da.ma).map(|b| (b.1.w, b.1.h, b.1.du.clone()));
        (serde_json::to_vec(&muc).unwrap_or_default(), serde_json::to_vec(da).unwrap_or_default(), bia)
    }
}
/// Ghi ruột trước, dòng tóm tắt sau cùng: đứt giữa chừng thì danh sách vẫn trỏ vào bản còn nguyên
fn ghi_du_an(d: &Path, ma: &str, muc: &[u8], du: &[u8], bia: Option<(usize, usize, Vec<u8>)>) -> Result<(), String> {
    ghi_chac(&d.join(format!("{ma}.json")), du).map_err(|e| loi_dia(&e))?;
    if let Some(b) = bia.and_then(|(w, h, du)| image::RgbaImage::from_raw(w as u32, h as u32, du)) {
        let _ = ghi_chac(&d.join(format!("{ma}.jpg")), &crate::nhap::jpeg(&b, 82));
    }
    ghi_chac(&d.join(format!("{ma}.muc.json")), muc).map_err(|e| loi_dia(&e))
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn ma_sach() {
        assert!(hop_le("v1798133379123001") && hop_le(&ma_moi()));
        for m in ["mau/a1", "v../../x", "v1/2", "v", "x1"] {
            assert_eq!(hop_le(m), m == "v", "{m}");
        }
    }
    #[test]
    fn ghi_roi_doc() {
        let d = std::env::temp_dir().join(format!("xuong_du_an_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        ghi_du_an(&d, "v1", br#"{"ten":"M\u00e8o","luc":5.0,"giay":12}"#, b"{}", Some((2, 2, vec![200; 16]))).unwrap();
        let m = doc_muc(&d, "v1").unwrap();
        assert_eq!((m.ten.as_str(), m.giay), ("Mèo", 12.0));
        assert!(m.hinh.ends_with("v1.jpg") && fs::metadata(&m.hinh).unwrap().len() > 100);
        fs::remove_dir_all(&d).unwrap();
    }
}
