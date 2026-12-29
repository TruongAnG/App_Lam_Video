//! Cửa sổ "Cài đặt": màu sáng tối, chỗ để video, cập nhật, xoá dữ liệu, gỡ app.
use super::{
    cai_go::{co, ke_du_lieu},
    chung::*,
};
use crate::{
    cai::{self, DangCo},
    cap_nhat::{self, Tt},
    he, khoa,
    may::{m, Hop},
    nen::{ghi_nho, nho},
    xuat,
};
use eframe::egui::Ui;
use std::path::PathBuf;

#[derive(Default)]
pub struct NhoCai {
    /// đang hỏi có xoá sạch dữ liệu không, kèm những gì đang có
    hoi: Option<DangCo>,
    /// chỗ của app, có qua bộ cài không, và chỗ của AI trong máy: xem một lần là đủ
    cho: Option<(PathBuf, bool, PathBuf)>,
}

pub fn ve(ui: &mut Ui, c: &mut NhoCai) {
    dam(ui, "Màu nền");
    let gt = nho("chu_de").unwrap_or_default();
    let ds = [("", "Theo máy"), ("sang", "Sáng"), ("toi", "Tối")];
    if let Some(v) = chia(ui, "Màu nền", &ds, &gt) {
        super::dat_chu_de(ui.ctx(), &v);
        ghi_nho("chu_de", &v);
    }
    cach(ui, 20.0);
    noi_luu(ui, "Video làm xong lưu vào", None);
    hang(ui, |ui| {
        if ui.add(Nut::moi("Mở thư mục này").voi("thu_muc").nho()).clicked() {
            let noi = xuat::noi_luu();
            let _ = std::fs::create_dir_all(&noi);
            if !he::mo_tep(&noi) {
                m().loi("Chưa mở được thư mục này");
            }
        }
        if xuat::noi_da_chon().is_some() && ui.add(Nut::moi("Về chỗ mặc định").nho()).clicked() {
            m().dat_noi_luu(None);
        }
    });
    cach(ui, 20.0);
    cap_nhat_(ui);
    cach(ui, 20.0);
    du_lieu(ui, c);
    cach(ui, 20.0);
    if ui.add(Nut::moi("Nguồn và giấy phép").nho()).clicked() {
        m().s.hop.set(Hop::GiayPhep);
    }
}
/// Ô thư mục lưu video, đổi được ngay tại đây
pub fn o_noi_luu(ui: &mut Ui, ten: &str) {
    dam(ui, ten);
    if chon_duong(ui, "Lưu vào", &xuat::noi_luu(), "Chọn thư mục", !m().noi.with(|n| n.dang_chon)) {
        m().chon_noi_luu();
    }
}
/// Như trên, thêm một dòng nói ổ đó còn trống bao nhiêu hoặc vì sao không lưu được. `nang` là cỡ nhiều nhất của
/// video sắp lưu, nếu có.
pub fn noi_luu(ui: &mut Ui, ten: &str, nang: Option<u64>) {
    o_noi_luu(ui, ten);
    let (d, n) = (xuat::noi_luu(), m().noi.xem());
    let o = cai::o_dia(&d).map_or("Ổ này".into(), |o| format!("Ổ {}", o.trim_end_matches(':')));
    let trong = match n.xem.as_ref().filter(|x| x.0 == d).map(|x| &x.1) {
        Some(Err(e)) => {
            chu_loi(ui, e.as_str());
            return;
        }
        Some(Ok(t)) => *t,
        None => None,
    };
    let video = nang.map(|n| format!("video này nặng nhất chừng {}", co(n)));
    match (trong, video) {
        (Some(t), Some(_)) if nang > Some(t) => {
            chu_loi(ui, format!("{o} chỉ còn trống {}, không đủ cho video này. Chọn ổ khác nhé", co(t)))
        }
        (Some(t), Some(v)) => phu(ui, format!("{o} còn trống {}, {v}.", co(t))),
        (Some(t), None) => phu(ui, format!("{o} còn trống {}.", co(t))),
        (None, Some(v)) => phu(ui, format!("{}.", v.replacen('v', "V", 1))),
        (None, None) => return,
    };
}
fn cap_nhat_(ui: &mut Ui) {
    dam(ui, "Cập nhật");
    let ban = format!("Đang dùng bản {}.", cap_nhat::may().map_or(crate::BAN, |c| c.ban()));
    let Some(c) = cap_nhat::may().filter(|c| c.duoc()) else {
        phu(ui, format!("{ban} Bản này chạy thẳng, không qua bộ cài, nên không tự cập nhật."));
        return;
    };
    let tt = c.tt();
    match &tt {
        Tt::Chua => phu(ui, ban),
        Tt::Xem => phu(ui, format!("{ban} Đang xem có bản mới không…")),
        Tt::MoiNhat => phu(ui, format!("{ban} Đây là bản mới nhất.")),
        Tt::Tai { ban: b, da, tong } => {
            phu(ui, format!("{ban} Đang tải bản {b}, {} trong {}.", co(*da), co(*tong)));
            tien(ui, *da as f64 / (*tong).max(1) as f64);
            ui.label("")
        }
        Tt::San(b) => phu(ui, format!("{ban} Bản {b} đã tải xong, mở lại app là dùng được.")),
        Tt::Loi(e) => phu(ui, format!("{ban} {e}.")),
    };
    let tu = tu_cap_nhat();
    if let Some(x) = tick(ui, "Tự cập nhật khi có bản mới", tu) {
        ghi_nho("tu_cap_nhat", if x { "" } else { "khong" });
        c.dat_tu_dong(x);
    }
    match tt {
        Tt::San(_) => {
            if ui.add(Nut::moi("Mở lại app").chinh().nho()).clicked() {
                he::tat_roi_mo(ui.ctx(), &[]);
            }
        }
        Tt::Xem | Tt::Tai { .. } => {}
        _ => {
            if ui.add(Nut::moi("Tìm bản mới").nho()).clicked() {
                std::thread::spawn(|| c.xem());
            }
        }
    }
}
/// Người dùng có cho tự cập nhật không; mặc định là có
pub fn tu_cap_nhat() -> bool {
    nho("tu_cap_nhat").is_none_or(|v| v.is_empty())
}
fn du_lieu(ui: &mut Ui, c: &mut NhoCai) {
    dam(ui, "Dữ liệu trên máy");
    let noi = khoa::thu_muc();
    let (app, da_cai, ai) = c.cho.get_or_insert_with(|| {
        let app = cai::noi_chay();
        (app.clone(), cai::ban_da_cai(&app).is_some(), cai::noi_ai(&app, &noi))
    });
    let Some(d) = &c.hoi else {
        if ai.starts_with(&noi) {
            phu(ui, format!("Video đang sửa, khoá AI, AI trong máy và cài đặt nằm ở {}", noi.display()));
        } else {
            phu(ui, format!("Video đang sửa, khoá AI và cài đặt nằm ở {}", noi.display()));
            phu(ui, format!("AI trong máy nằm ở {}", ai.display()));
        }
        if *da_cai {
            phu(ui, format!("App nằm ở {}. Muốn chuyển sang ổ khác thì mở bộ cài rồi chọn chỗ mới.", app.display()));
        }
        hang(ui, |ui| {
            if ui.add(Nut::moi("Xoá sạch dữ liệu").nho()).clicked() {
                c.hoi = Some(cai::dang_co(app, &noi, &xuat::da_luu(&noi)));
            }
            if *da_cai && ui.add(Nut::moi("Gỡ app").nho()).clicked() {
                he::tat_roi_mo(ui.ctx(), &["--go"]);
            }
        });
        return;
    };
    chu(ui, "App vẫn ở lại máy nhưng quên hết, như lúc mới cài. Những thứ này sẽ bị xoá hẳn:");
    ke_du_lieu(ui, d, false);
    if d.phim > 0 {
        phu(ui, format!("{} tệp đã xuất ra máy thì vẫn giữ.", d.phim));
    }
    let mut thoi = false;
    hang(ui, |ui| {
        if ui.add(Nut::moi("Xoá hết và mở lại app").xoa()).clicked() {
            he::tat_roi_mo(ui.ctx(), &["--xoa-du-lieu"]);
        }
        thoi = ui.add(Nut::moi("Thôi")).clicked();
    });
    if thoi {
        c.hoi = None;
    }
}
