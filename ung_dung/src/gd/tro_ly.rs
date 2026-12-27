//! Ngăn "Trợ lý": hỏi đáp, nhờ sửa video, vẽ hình, làm ảnh, tạo nhân vật.
use super::{chung::*, nhan_vat};
use crate::{
    ai::{self, CoAi},
    may::{m, Hop},
    nen::*,
    nhap::{self, Loai},
    tro_ly::Tin,
    xuat::ten_tep,
};
use eframe::egui::{
    accesskit::Role, text::LayoutJob, vec2, Align, Color32, Frame, Id, Key, Label, Layout, Margin, Modifiers, Pos2,
    Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, WidgetInfo,
};
use loi::canh::*;
use std::{cell::RefCell, path::PathBuf};

thread_local! { static ANH: RefCell<Vec<Anh>> = const { RefCell::new(vec![]) }; }
const GOI_Y: &[&str] = &[
    "Vẽ con trâu đội nón lá",
    "Làm ảnh bìa cho video này",
    "Đổi cảnh đang xem cho vui hơn",
    "Viết tiêu đề và mô tả để đăng",
    "Nghĩ 5 ý tưởng video về ẩm thực",
    "Vì sao trời có màu xanh?",
];

fn gui(chu: &str) {
    let s = m().s;
    if chu.trim().is_empty() || s.tro.with(|v| v.last().is_some_and(|t| t.dang)) {
        return;
    }
    let anh = ANH.with(|a| std::mem::take(&mut *a.borrow_mut()));
    let ma = s.anh_gui.get();
    s.anh_gui.set(vec![]);
    s.go.set(String::new());
    spawn_local(m().hoi_tro_ly(chu.trim().to_string(), anh, ma, s.tim_tl.get()));
}

pub fn ve(ui: &mut Ui) {
    let v = m().s.tro.xem();
    if v.is_empty() {
        chu(
            ui,
            "Hỏi gì cũng được, hoặc nhờ làm việc trong app: sửa cảnh, đổi giọng, vẽ hình, làm ảnh bìa, tạo nhân vật.",
        );
        cach(ui, 14.0);
        hang(ui, |ui| {
            if ui.add(Nut::moi("Tìm AI mạnh mà miễn phí").o(false)).clicked() {
                m().s.hop.set(Hop::NoiAi);
            }
            for g in GOI_Y {
                if ui.add(Nut::moi(*g).o(false)).clicked() {
                    gui(g);
                }
            }
        });
    }
    for t in v.iter() {
        ui.push_id(t.so, |ui| mot_tin(ui, t));
        cach(ui, 18.0);
    }
}

fn mot_tin(ui: &mut Ui, t: &Tin) {
    let k = mau(ui);
    if t.toi {
        let f = Frame::new().fill(k.chon).corner_radius(8.0).inner_margin(Margin::symmetric(14, 10));
        f.outer_margin(Margin { left: 40, ..Default::default() }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            for a in &t.anh_vao {
                if let Some(x) = anh_tep(ui, a) {
                    let c = x.resolution_vec2();
                    let (r, re) = ui.allocate_exact_size(c * (160.0 / c.max_elem()).min(1.0), Sense::hover());
                    re.widget_info(|| WidgetInfo::labeled(Role::Image, true, "Ảnh bạn gửi"));
                    dan(ui, x.id(), UV, r, 6);
                }
            }
            chu_dep(ui, &t.chu, k.muc);
        });
        return;
    }
    if !t.chu.is_empty() {
        chu_dep(ui, &t.chu, if t.loi { k.nhan } else { k.muc });
    }
    if t.dang {
        let cau = match () {
            _ if ai::dang_cho() => format!("{} đang bận, app sắp tự hỏi lại…", ai::ten()),
            _ if t.chu.is_empty() => "Đang nghĩ…".into(),
            _ => "Đang làm…".into(),
        };
        dang_lam(ui, cau);
    }
    for h in &t.hinh {
        the_hinh(ui, h);
    }
    for (i, d) in t.anh.iter().enumerate() {
        ui.push_id(i, |ui| the_anh_dung(ui, d, (t.so, i)));
    }
    for n in &t.nv {
        Frame::new().stroke(Stroke::new(1.0, k.ke)).corner_radius(8.0).inner_margin(12.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 14.0;
                let (r, _) = ui.allocate_exact_size(Vec2::splat(130.0), Sense::hover());
                nhan_vat::hinh_nguoi(ui, r, "tin", n);
                ui.vertical(|ui| {
                    dam(ui, n.ten.as_str());
                    phu(ui, n.ta.as_str());
                    if ui.add(Nut::moi("Dùng trong video").nho()).clicked() {
                        nhan_vat::dung_luon(n);
                        m().bao("Đã đưa vào video, và cất vào bộ nhân vật của bạn");
                    }
                });
            });
        });
    }
    if !t.lam.is_empty() {
        let r = Frame::new().inner_margin(Margin { left: 14, right: 0, top: 2, bottom: 2 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            for x in &t.lam {
                da_xong(ui, x, 15.0);
            }
            if nut(ui, m().s.lui.get().0 > 0, Nut::moi("Hoàn tác").voi("lui").nho()) {
                m().hoan_tac();
            }
        });
        let r = r.response.rect;
        ui.painter().rect_filled(Rect::from_min_size(r.min, vec2(3.0, r.height())), 1.0, k.chinh);
    }
    let nguon: Vec<_> = t.nguon.iter().filter(|x| x.1.starts_with("https://")).collect();
    if !nguon.is_empty() {
        them_dd(ui, "nguon", &format!("{} nguồn đã xem", nguon.len()), false, |ui| {
            for (a, u) in nguon {
                lien_ket(ui, if a.is_empty() { u } else { a }, u);
            }
        });
    }
    if !t.dang && !t.loi && t.chu.chars().count() > 60 && ui.add(Nut::moi("Chép").voi("chep").tron().nho()).clicked() {
        ui.ctx().copy_text(t.chu.replace("**", ""));
        m().bao("Đã chép");
    }
}

/// Khung một hình trợ lý làm: hình to, tên, hàng nút
fn khung_hinh(ui: &mut Ui, ten: &str, hinh: impl FnOnce(&mut Ui, f32), nut_: impl FnOnce(&mut Ui)) {
    let k = mau(ui);
    Frame::new().stroke(Stroke::new(1.0, k.ke)).corner_radius(8.0).inner_margin(12.0).show(ui, |ui| {
        let w = ui.available_width();
        ui.set_width(w);
        hinh(ui, w);
        dam(ui, ten);
        hang(ui, nut_);
    });
}
/// Hình trợ lý vừa vẽ
fn the_hinh(ui: &mut Ui, h: &HinhRieng) {
    if loi::hinh::chuan(&h.ma).is_none() {
        if let Some(x) = loi::hinh::doc_svg(&h.ma, &h.ten, &h.svg) {
            loi::hinh::dat(x);
        }
    }
    let hinh = |ui: &mut Ui, w: f32| {
        let (r, _) = ui.allocate_exact_size(vec2(w, w.min(280.0)), Sense::hover());
        let o = Rect::from_center_size(r.center(), Vec2::splat(r.height()));
        if let Some(t) = hinh_nho(ui, &h.ma, o.width()) {
            ui.painter().image(t, o, UV, Color32::WHITE);
        }
    };
    khung_hinh(ui, &h.ten, hinh, |ui| {
        if ui.add(Nut::moi("Đặt vào cảnh đang xem").nho()).clicked() {
            let i = m().s.chon.get();
            m().nho();
            m().sua(|d| {
                if !d.rieng.iter().any(|r| r.ma == h.ma) {
                    d.rieng.push(h.clone());
                }
                if let Some(c) = d.canh.get_mut(i) {
                    if c.hinh.len() >= 6 {
                        c.hinh.pop();
                    }
                    c.hinh.push(HinhDat { e: h.ma.clone(), ..Default::default() });
                    if matches!(c.bo_cuc.as_str(), "chu_lon" | "ket" | "anh") {
                        c.bo_cuc = "vat_the".into();
                    }
                }
            });
            m().bao(format!("Đã đặt vào cảnh {}", i + 1));
        }
        if ui.add(Nut::moi("Lưu ảnh").voi("tai_ve").nho()).clicked() {
            let h = h.clone();
            spawn_local(async move {
                let co = 1024;
                let b = loi::hinh::nho(&h.ma, co).unwrap_or_default();
                luu_png(&h.ten, co as u32, co as u32, b).await;
            });
        }
    });
}
/// Ảnh hoàn chỉnh dựng bằng kho hình của app
fn the_anh_dung(ui: &mut Ui, d: &DuAn, so: (u32, usize)) {
    let ten = if d.ten.is_empty() { "Ảnh" } else { &d.ten };
    let hinh = |ui: &mut Ui, w: f32| {
        let (rw, rh) = d.co(540);
        let cao = (w * rh as f32 / rw as f32).min(340.0);
        let (r, _) = ui.allocate_exact_size(vec2(w, cao), Sense::hover());
        let o = Rect::from_center_size(r.center(), vec2(cao * rw as f32 / rh as f32, cao));
        ui.painter().rect_filled(o, 6.0, mau(ui).ke2);
        if let Some(t) = nhan_vat::xem_truoc(ui, Id::unique(("anh_dung", so)), so.0 + 1, (rw, rh), 4.6, || d.clone()) {
            dan(ui, t.id(), UV, o, 6);
        }
    };
    khung_hinh(ui, ten, hinh, |ui| {
        if ui.add(Nut::moi("Lưu ảnh").voi("tai_ve").nho()).clicked() {
            let (d, ten) = (d.clone(), ten.to_string());
            spawn_local(async move {
                m().nap_rieng(&d).await;
                let (w, h) = d.co(1080);
                if let Some(a) = m().anh_mot(&d, w, h, 4.6).await {
                    luu_png(&ten, a.w as u32, a.h as u32, a.du.to_vec()).await;
                }
            });
        }
    });
}
/// Lưu điểm ảnh (đã nhân sẵn độ trong) thành tệp PNG
async fn luu_png(ten: &str, w: u32, h: u32, b: Vec<u8>) {
    let r = async {
        let png = lam_nen(move || {
            let thuong = b.chunks_exact(4).flat_map(|p| Color32::from_rgba_premultiplied(p[0], p[1], p[2], p[3]).to_srgba_unmultiplied());
            image::RgbaImage::from_raw(w, h, thuong.collect()).map(|a| nhap::png(&a)).ok_or("Ảnh bị lỗi")
        })
        .await??;
        nhap::luu_tep(&ten_tep(ten), "png", "Ảnh PNG", png).await
    }
    .await;
    match r {
        Ok(Some(_)) => m().bao("Đã lưu ảnh"),
        Ok(None) => {}
        Err(e) => m().loi(e),
    }
}

/// Chữ trả lời: hiểu đoạn, gạch đầu dòng, chữ đậm và đường dẫn. Bôi đen để chép được.
fn chu_dep(ui: &mut Ui, s: &str, mau_: Color32) {
    for l in s.lines() {
        let t = l.trim();
        if t.is_empty() {
            continue;
        }
        let gach = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")).or_else(|| t.strip_prefix("• "));
        if let Some(x) = gach {
            ui.horizontal_top(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(12.0, 24.0), Sense::hover());
                ui.painter().circle_filled(Pos2::new(r.left() + 5.0, r.center().y), 2.5, mau_);
                ui.vertical(|ui| trong_dong(ui, x, mau_, false));
            });
            continue;
        }
        let h = t.trim_start_matches('#').trim();
        trong_dong(ui, h, mau_, h.len() < t.len());
    }
}
fn trong_dong(ui: &mut Ui, s: &str, mau_: Color32, dam_: bool) {
    let d = |i: usize| if dam_ || i % 2 == 1 { Dam::Vua } else { Dam::Thuong };
    if !s.contains("](https://") {
        let mut j = LayoutJob::default();
        for (i, p) in s.split("**").enumerate().filter(|x| !x.1.is_empty()) {
            j.append(p, 0.0, dang_chu(16.0, d(i), mau_));
        }
        ui.add(Label::new(j).wrap().selectable(true));
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        for (i, p) in s.split("**").enumerate().filter(|x| !x.1.is_empty()) {
            let mut con = p;
            while let Some(a) = con.find("](https://") {
                let (Some(m), Some(het)) = (con[..a].rfind('['), con[a..].find(')')) else { break };
                ui.add(Label::new(job(&con[..m], 16.0, d(i), mau_)).selectable(true));
                lien_ket(ui, &con[m + 1..a], &con[a + 2..a + het]);
                con = &con[a + het + 1..];
            }
            ui.add(Label::new(job(con, 16.0, d(i), mau_)).selectable(true));
        }
    });
}

/// Ảnh gửi kèm câu hỏi
pub fn nhan_anh(mut ds: Vec<PathBuf>) {
    ds.retain(|p| Loai::Anh.hop(p));
    if ds.is_empty() {
        m().loi("Cần ảnh png, jpg hoặc webp");
    }
    spawn_local(async move {
        for p in ds.into_iter().take(4) {
            match async { nhap::anh_cho_ai(nhap::doc_tep(p, 40).await?.1).await }.await {
                Ok((b, u)) => {
                    ANH.with(|a| a.borrow_mut().push(b));
                    m().s.anh_gui.update(|v| v.push(u))
                }
                Err(e) => m().loi(e),
            }
        }
    })
}
/// Ô gõ câu hỏi ở dưới cùng
pub fn o_gui(ui: &mut Ui) {
    let s = m().s;
    nhac_ai(ui, "Trợ lý", "");
    let anh = s.anh_gui.xem();
    if !anh.is_empty() {
        hang(ui, |ui| {
            for (i, u) in anh.iter().enumerate() {
                let t = anh_tep(ui, u).map(|t| (t.id(), t.resolution_vec2()));
                ui.push_id(i, |ui| {
                    if anh_bo(ui, t, 64.0, "Bỏ ảnh này") {
                        ANH.with(|a| {
                            if i < a.borrow().len() {
                                a.borrow_mut().remove(i);
                            }
                        });
                        s.anh_gui.update(|v| {
                            if i < v.len() {
                                v.remove(i);
                            }
                        });
                    }
                });
            }
        });
    }
    let k = mau(ui);
    let dang = s.tro.with(|v| v.last().is_some_and(|t| t.dang));
    let id = Id::unique("go_tro_ly");
    // Enter là gửi, Shift+Enter là xuống dòng; bắt phím trước khi ô chữ kịp nhận
    let enter = ui.memory(|x| x.has_focus(id)) && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
    let mut t = s.go.get();
    let w = ui.available_width();
    // vừa khít hai dòng chữ, dài hơn thì cuộn ở trong
    let hai_dong = super::chung::kho_chu(16.0) * 2.0 + 21.0;
    let (r, _) = ui.allocate_exact_size(vec2(w, hai_dong + 6.0), Sense::hover());
    let v = if ui.memory(|x| x.has_focus(id)) { Stroke::new(2.0, k.chinh) } else { Stroke::new(1.0, k.ke) };
    ui.painter().rect(r, 8.0, k.giay, v, StrokeKind::Inside);
    let mut bam = enter;
    let b = UiBuilder::new().max_rect(r.shrink2(vec2(4.0, 2.0))).layout(Layout::left_to_right(Align::Center));
    ui.scope_builder(b, |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        if ui.add(Nut::net("anh", "Gửi kèm ảnh").tron()).clicked() {
            spawn_local(async {
                let v = nhap::chon_tep(Loai::Anh, true).await;
                if !v.is_empty() {
                    nhan_anh(v)
                }
            });
        }
        let rong = ui.available_width() - 50.0;
        let o = OChu::moi("Nói với trợ lý").goi_y("Hỏi hoặc nhờ làm gì đó…").khong_vien().cao(hai_dong).dong(2).rong(rong);
        if o.ve(ui, id, &mut t).doi {
            s.go.set(t.clone());
        }
        if dang {
            if ui.add(Nut::net("vuong", "Dừng trả lời")).clicked() {
                m().dung_tro_ly();
            }
        } else {
            let co = !t.trim().is_empty() && matches!(ai::co_ai(), CoAi::Co { .. });
            bam |= nut(ui, co, Nut::net("gui", "Gửi").chinh());
            bam &= co;
        }
    });
    if bam && !dang {
        gui(&t);
    }
    if let Some(v) = tick(ui, "Tìm trên mạng trước khi trả lời", s.tim_tl.get()) {
        s.tim_tl.set(v);
    }
}
