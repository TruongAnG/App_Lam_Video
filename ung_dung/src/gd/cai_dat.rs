//! Cửa sổ "Cài đặt": màu sáng tối, chỗ để video, dữ liệu của app.
use super::chung::*;
use crate::{
    he,
    may::{m, Hop},
    nen::{ghi_nho, nho},
    xuat,
};
use eframe::egui::Ui;

#[derive(Default)]
pub struct NhoCai {}

pub fn ve(ui: &mut Ui, _: &mut NhoCai) {
    dam(ui, "Màu nền");
    let gt = nho("chu_de").unwrap_or_default();
    let ds = [("", "Theo máy"), ("sang", "Sáng"), ("toi", "Tối")];
    if let Some(v) = chia(ui, "Màu nền", &ds, &gt) {
        super::dat_chu_de(ui.ctx(), &v);
        ghi_nho("chu_de", &v);
    }
    cach(ui, 24.0);
    dam(ui, "Video làm xong nằm ở");
    let noi = xuat::noi_luu();
    phu(ui, noi.display().to_string());
    if ui.add(Nut::moi("Mở thư mục này").voi("thu_muc").nho()).clicked() {
        let _ = std::fs::create_dir_all(&noi);
        if !he::mo_tep(&noi) {
            m().loi("Chưa mở được thư mục này");
        }
    }
    cach(ui, 24.0);
    if ui.add(Nut::moi("Nguồn và giấy phép").nho()).clicked() {
        m().s.hop.set(Hop::GiayPhep);
    }
    phu(ui, format!("{} {}", crate::TEN, crate::BAN));
}
