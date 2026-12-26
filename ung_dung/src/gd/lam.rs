//! Màn theo dõi tổ AI đang làm: từng bước, kết quả từng bước, làm lại từ giữa chừng.
use super::chung::*;
use crate::{
    ai, du_lieu as dl,
    may::{m, Hop},
    nen::spawn_local,
    to_ai::{Lam, Tt, DUYET, HINH, TIM, VIET, Y_},
};
use eframe::egui::{
    accesskit::Role, vec2, Frame, Label, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo,
};

fn lam_lai(tu: usize) {
    spawn_local(m().lam_video(tu))
}

pub fn ve(ui: &mut Ui) {
    let s = m().s;
    let l = s.lam.xem();
    let Some(l) = l.as_ref() else { return };
    let tt = |i: usize| l.buoc.get(i).map_or(Tt::Cho, |b| b.tt);
    let ten = match () {
        _ if l.chay => "Đang làm video của bạn",
        _ if l.loi.is_some() => "Chưa xong",
        _ if tt(DUYET) == Tt::Cho => "Đã dừng",
        _ => "Xong rồi",
    };
    tua(ui, ten, 21.0);
    let de = s.de.with(|d| d.y.trim().to_string());
    let ve_gi = match () {
        _ if !l.kb.ten.is_empty() => l.kb.ten.clone(),
        _ if de.is_empty() => "Từ tư liệu của bạn".into(),
        _ => de,
    };
    ui.add_space(-4.0);
    phu(ui, ve_gi);
    cach(ui, 14.0);
    if let Some(e) = &l.loi {
        let k = mau(ui);
        Frame::new().stroke(Stroke::new(1.0, k.nhan)).corner_radius(8.0).inner_margin(14.0).show(ui, |ui| {
            chu(ui, e.as_str());
            cach(ui, 12.0);
            if ui.add(Nut::moi("Làm tiếp từ bước này").chinh().rong(ui.available_width())).clicked() {
                lam_lai(l.hong_o);
            }
        });
        cach(ui, 12.0);
    }
    if !l.chay && l.loi.is_none() && tt(DUYET) == Tt::Cho && tt(TIM) != Tt::Cho {
        if ui.add(Nut::moi("Làm tiếp").rong(ui.available_width())).clicked() {
            lam_lai((0..l.buoc.len()).find(|i| tt(*i) == Tt::Cho).unwrap_or(0));
        }
        cach(ui, 12.0);
    }
    for i in 0..l.buoc.len() {
        buoc(ui, l, i);
    }
    if l.chay && ai::dang_cho() {
        cach(ui, 14.0);
        dang_lam(ui, format!("{} đang bận. App chờ một lát rồi tự hỏi lại.", ai::ten()));
    }
}

fn buoc(ui: &mut Ui, l: &Lam, i: usize) {
    let b = &l.buoc[i];
    let k = mau(ui);
    if i > 0 {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 9.0), Sense::hover());
        ui.painter().hline(r.x_range(), r.center().y, Stroke::new(1.0, k.ke2));
    }
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        let (r, re) = ui.allocate_exact_size(vec2(20.0, 24.0), Sense::hover());
        re.widget_info(|| {
            let t = match b.tt {
                Tt::Cho => "chờ",
                Tt::Dang => "đang làm",
                Tt::Xong => "xong",
                Tt::Hong => "hỏng",
                Tt::Bo => "bỏ qua",
            };
            WidgetInfo::labeled(Role::Image, true, t)
        });
        let o = Rect::from_center_size(r.center(), Vec2::splat(20.0));
        let p = ui.painter();
        match b.tt {
            Tt::Xong => {
                p.circle_filled(o.center(), 10.0, k.chinh);
                net(ui, "xong", o.shrink(3.5), k.tren);
            }
            Tt::Dang => {
                p.circle_stroke(o.center(), 9.0, Stroke::new(2.0, k.ke));
                ve_quay(ui, o.center(), 9.0, k.chinh);
            }
            Tt::Hong => {
                p.circle_filled(o.center(), 10.0, k.nhan);
                net(ui, "dong", o.shrink(4.5), k.giay);
            }
            _ => {
                p.circle_stroke(o.center(), 9.0, Stroke::new(2.0, k.ke));
            }
        }
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            let mau_ = if matches!(b.tt, Tt::Cho | Tt::Bo) { k.mo } else { k.muc };
            ui.add(Label::new(job(b.ten, 16.0, Dam::Vua, mau_)).wrap());
            if !b.ghi.is_empty() {
                ui.add_space(-4.0);
                phu(ui, b.ghi.as_str());
            }
            if b.tt == Tt::Xong {
                chi_tiet(ui, l, i);
            }
        });
    });
}

/// Phần xem kỹ của từng bước đã xong
fn chi_tiet(ui: &mut Ui, l: &Lam, i: usize) {
    let s = m().s;
    match i {
        TIM if !l.tu_lieu.y.is_empty() => them_dd(ui, "tim", "Xem tư liệu", false, |ui| {
            for y in &l.tu_lieu.y {
                chu(ui, y.noi.as_str());
                if y.nguon.starts_with("https://") {
                    ui.add_space(-4.0);
                    lien_ket(ui, if y.ten_nguon.is_empty() { "nguồn" } else { &y.ten_nguon }, &y.nguon);
                }
            }
            if ui.add(Nut::moi("Tất cả nguồn").nho()).clicked() {
                s.hop.set(Hop::Nguon);
            }
        }),
        Y_ => them_dd(ui, "y", "Đổi định dạng hoặc hướng kể", true, |ui| {
            let ds: Vec<_> = dl::DINH_DANG.iter().chain(dl::DINH_DANG_THEM).map(|d| (d.ma, d.ten)).collect();
            if let Some(v) = chon(ui, "Định dạng", &ds, &l.y.dinh_dang).filter(|_| !l.chay) {
                m().sua_de(|d| d.dinh_dang = v);
                lam_lai(Y_);
            }
            for (k, h) in l.y.huong.iter().enumerate() {
                if the_huong(ui, &h.ten, &h.goc, k == l.y.chon, !l.chay) && k != l.y.chon {
                    s.lam.update(|l| {
                        if let Some(l) = l {
                            l.y.chon = k
                        }
                    });
                    lam_lai(VIET);
                }
            }
            phu(ui, "Chọn hướng khác thì app viết lại từ kịch bản.");
        }),
        VIET => them_dd(ui, "viet", "Xem kịch bản", false, |ui| {
            for (n, c) in l.kb.cau.iter().enumerate() {
                so_dong(ui, n + 1, c);
            }
            if nut(ui, !l.chay, Nut::moi("Viết lại").nho()) {
                lam_lai(VIET);
            }
        }),
        HINH => {
            if nut(ui, !l.chay, Nut::moi("Chọn hình lại").nho()) {
                lam_lai(HINH);
            }
        }
        _ => {}
    }
}
/// Dòng có số thứ tự ở đầu
pub fn so_dong(ui: &mut Ui, n: usize, t: &str) {
    ui.horizontal_top(|ui| {
        let k = mau(ui);
        let g = be_chu(ui, &format!("{n}."), 16.0, Dam::Thuong, k.mo, 40.0, 1);
        let (r, _) = ui.allocate_exact_size(vec2(26.0, g.size().y), Sense::hover());
        ui.painter().galley(r.min, g, k.mo);
        ui.vertical(|ui| chu(ui, t));
    });
}
/// Thẻ một hướng kể: tên và góc nhìn
fn the_huong(ui: &mut Ui, ten: &str, goc: &str, dang: bool, bat: bool) -> bool {
    let k = mau(ui);
    let w = ui.available_width();
    let lam = |t: &str, co, d, mau_| {
        let mut j = job(t, co, d, mau_);
        j.wrap.max_width = w - 28.0;
        ui.painter().layout_job(j)
    };
    let (a, b) = (lam(ten, 16.0, Dam::Vua, k.muc), lam(goc, 15.0, Dam::Thuong, k.mo));
    let cao = a.size().y + b.size().y + 20.0;
    let tam = if bat { Sense::click() } else { Sense::hover() };
    let (r, re) = ui.allocate_exact_size(vec2(w, cao), tam);
    re.widget_info(|| WidgetInfo::selected(Role::Button, bat, dang, ten));
    let v = if dang { k.chinh } else if re.hovered() && bat { k.mo } else { k.ke };
    let nen = if dang { k.chon } else { k.giay };
    ui.painter().rect(r, 8.0, nen, Stroke::new(1.0, v), StrokeKind::Inside);
    tieu_diem(ui, &re, r, 8.0);
    let p = r.min + vec2(14.0, 10.0);
    let cao_a = a.size().y;
    ui.painter().galley(p, a, k.muc);
    ui.painter().galley(Pos2::new(p.x, p.y + cao_a), b, k.mo);
    re.clicked()
}
