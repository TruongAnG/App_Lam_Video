//! Ngăn "Từng cảnh": sửa lời, hình, nhân vật, bối cảnh của từng cảnh.
use super::chung::*;
use crate::{
    doc_giong::Tt,
    may::{m, Hop},
    nen::*,
    nhap::{self, Loai},
};
use eframe::egui::{
    accesskit::Role, vec2, Align, Frame, Id, Label, Layout, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, WidgetInfo,
};
use loi::{boi_canh, canh::*, nguoi};

/// Sửa một cảnh
fn sua(i: usize, f: impl FnOnce(&mut Canh)) {
    m().sua(|d| {
        if let Some(c) = d.canh.get_mut(i) {
            f(c)
        }
    })
}
fn sua_nho(i: usize, f: impl FnOnce(&mut Canh)) {
    m().nho();
    sua(i, f)
}
fn nguoi_moi(noi: &str) -> NguoiDat {
    NguoiDat { dang: "dung".into(), mat: "vui".into(), noi: noi.into(), ..Default::default() }
}

/// `doi` là vừa chọn sang cảnh khác, cần cuộn tới thẻ của cảnh đó
pub fn ve(ui: &mut Ui, doi: bool) {
    let s = m().s;
    let da = s.da.xem();
    match da.canh.len() {
        0 => phu(ui, "Chưa có cảnh nào. Sang ngăn Nội dung để làm video, hoặc tự thêm cảnh ở đây."),
        n => phu(ui, format!("{n} cảnh, dài {}. Sửa lời xong app tự đọc lại câu đó.", phut(s.dai()))),
    };
    cach(ui, 14.0);
    for (i, c) in da.canh.iter().enumerate() {
        ui.push_id(i, |ui| {
            if s.chon.get() == i {
                let r = dang_mo(ui, &da, i, c);
                if doi {
                    ui.scroll_to_rect(r.expand(12.0), None);
                }
            } else {
                gon(ui, &da, i, c);
            }
        });
        cach(ui, 10.0);
    }
    if ui.add(Nut::moi("Thêm cảnh").voi("them").rong(ui.available_width())).clicked() {
        them(da.canh.len());
    }
}
fn them(sau: usize) {
    m().nho();
    m().sua(|d| {
        let nen = d.canh.get(sau.saturating_sub(1)).map(|c| c.boi_canh.clone()).unwrap_or_else(|| "phong_khach".into());
        d.canh.insert(
            sau.min(d.canh.len()),
            Canh {
                bo_cuc: "nhan_vat".into(),
                boi_canh: nen,
                may_quay: "vao".into(),
                nghi: 2.5,
                nguoi: vec![nguoi_moi("1")],
                ..Default::default()
            },
        );
    });
    chuyen(sau, 500);
}
/// Chọn một cảnh rồi đưa màn xem tới đó, sau khi mốc giờ đã tính lại
fn chuyen(i: usize, ms: i32) {
    m().s.chon.set(i);
    spawn_local(async move {
        cho(ms).await;
        if m().s.chon.get() == i {
            m().toi_canh(i)
        }
    });
}

/// Cảnh đang thu gọn: số, hai dòng lời, chấm báo giọng
fn gon(ui: &mut Ui, da: &DuAn, i: usize, c: &Canh) {
    let k = mau(ui);
    let w = ui.available_width();
    let loi = match (c.loi.trim(), c.chu.as_str()) {
        ("", "") => "(không lời)".to_string(),
        ("", t) => format!("(không lời) {t}"),
        (t, _) => t.to_string(),
    };
    let g = be_chu(ui, &loi, 16.0, Dam::Thuong, k.muc, w - 24.0 - 14.0 * 2.0 - 30.0, 2);
    let (r, re) = ui.allocate_exact_size(vec2(w, g.size().y + 24.0), Sense::click());
    re.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("Cảnh {}: {loi}", i + 1)));
    let v = if re.hovered() { k.mo } else { k.ke };
    ui.painter().rect(r, 8.0, k.giay, Stroke::new(1.0, v), StrokeKind::Inside);
    tieu_diem(ui, &re, r, 8.0);
    let so = be_chu(ui, &(i + 1).to_string(), 16.0, Dam::Het, k.mo, 30.0, 1);
    ui.painter().galley(Pos2::new(r.left() + 14.0, r.center().y - so.size().y / 2.0), so, k.mo);
    ui.painter().galley(Pos2::new(r.left() + 14.0 + 30.0, r.center().y - g.size().y / 2.0), g, k.muc);
    let cham = Pos2::new(r.right() - 18.0, r.center().y);
    match m().tt_giong(da, i) {
        Tt::Chua => {
            ui.painter().circle_stroke(cham, 4.0, Stroke::new(1.5, k.nhan));
            re.clone().on_hover_text("Chưa có giọng");
        }
        Tt::Dang => ve_quay(ui, cham, 5.0, k.chinh),
        Tt::Co => {
            ui.painter().circle_filled(cham, 4.5, k.chinh);
        }
        Tt::KhongLoi => {
            ui.painter().circle_filled(cham, 4.5, k.ke);
        }
    }
    if re.clicked() {
        m().s.chon.set(i);
        m().toi_canh(i);
    }
}

fn dang_mo(ui: &mut Ui, da: &DuAn, i: usize, c: &Canh) -> Rect {
    let k = mau(ui);
    let s = m().s;
    let khung = Frame::new().stroke(Stroke::new(2.0, k.chinh)).corner_radius(8.0).inner_margin(eframe::egui::Margin {
        left: 12,
        right: 12,
        top: 4,
        bottom: 12,
    });
    let r = khung.show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 10.0;
        dau_canh(ui, da.canh.len(), i);
        let mut t = c.loi.clone();
        let o = OChu::moi("Lời đọc").goi_y("Lời đọc của cảnh này. Để trống nếu cảnh không có lời.").dong(3);
        let o = o.ve(ui, ui.scope_id().with("loi"), &mut t);
        if o.vao {
            m().nho();
        }
        if o.doi {
            sua(i, |c| {
                c.loi = t;
                if c.am.starts_with("mau/") {
                    c.am.clear();
                }
            });
        }
        dong_giong(ui, da, i, c);
        hang_hinh(ui, i, c);
        doi(ui, |a, b| {
            let ds: Vec<_> = BO_CUC.iter().map(|b| (b.0, b.1)).collect();
            if let Some(v) = chon(a, "Cách bày", &ds, &c.bo_cuc) {
                sua_nho(i, |c| {
                    if matches!(v.as_str(), "nhan_vat" | "doi_thoai" | "dam_dong") && c.nguoi.is_empty() {
                        c.nguoi.push(nguoi_moi("1"));
                    }
                    c.bo_cuc = v
                });
            }
            if let Some(v) = chon(b, "Bối cảnh", boi_canh::DS, &c.boi_canh) {
                sua_nho(i, |c| c.boi_canh = v);
            }
        });
        doi(ui, |a, b| {
            chu_canh(a, "Chữ trên hình", i, &c.chu, |c, v| c.chu = v);
            chu_canh(b, "Từ tô nổi", i, &c.nhan, |c, v| c.nhan = v);
        });
        if c.bo_cuc == "so_lon" || !c.so.gt.is_empty() {
            doi(ui, |a, b| {
                chu_canh(a, "Con số", i, &c.so.gt, |c, v| c.so.gt = v);
                chu_canh(b, "Đơn vị", i, &c.so.dv, |c, v| c.so.dv = v);
            });
        }
        cac_nguoi(ui, da, i, c);
        them_dd(ui, "them", "Máy quay, tiếng động, giọng riêng", false, |ui| them_lua_chon(ui, da, i, c));
    });
    let _ = s;
    r.response.rect
}
/// Ô chữ một dòng của cảnh
fn chu_canh(ui: &mut Ui, nhan: &str, i: usize, gt: &str, f: fn(&mut Canh, String)) {
    let mut t = gt.to_string();
    let o = o_dong(ui, nhan, i, &mut t);
    if o.vao {
        m().nho();
    }
    if o.doi {
        sua(i, |c| f(c, t));
    }
}

fn dau_canh(ui: &mut Ui, n: usize, i: usize) {
    let k = mau(ui);
    let giay = m().s.moc.with(|v| v.get(i).map(|m| so_viet(m.dai as f64, 1))).unwrap_or_default();
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), 44.0),
        Layout::right_to_left(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let mut n_ = |net, ten: &str, bat: bool, a: &str| {
                if nut(ui, bat, Nut::net(net, ten).tron().nho()) {
                    viec(i, a);
                }
            };
            n_("xoa", "Xoá cảnh", true, "xoa");
            n_("chep", "Nhân đôi cảnh", true, "chep");
            n_("xuong", "Đưa cảnh xuống sau", i + 1 < n, "xuong");
            n_("len", "Đưa cảnh lên trước", i > 0, "len");
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let mut j = job(format!("Cảnh {}", i + 1), 17.0, Dam::Het, k.muc);
                j.append(&format!("{giay} giây"), 8.0, dang_chu(15.0, Dam::Thuong, k.mo));
                ui.add(Label::new(j).truncate());
            });
        },
    );
}
fn viec(i: usize, a: &str) {
    let k = m();
    k.nho();
    let n = k.s.da.with(|d| d.canh.len());
    let toi = match a {
        "len" if i > 0 => {
            k.sua(|d| d.canh.swap(i, i - 1));
            i - 1
        }
        "xuong" if i + 1 < n => {
            k.sua(|d| d.canh.swap(i, i + 1));
            i + 1
        }
        "chep" => {
            k.sua(|d| {
                let c = d.canh[i].clone();
                d.canh.insert(i + 1, c);
            });
            i + 1
        }
        "xoa" => {
            k.sua(|d| {
                d.canh.remove(i);
            });
            k.bao("Đã xoá cảnh. Bấm hoàn tác nếu lỡ tay");
            i.min(n.saturating_sub(2))
        }
        _ => i,
    };
    chuyen(toi, 450);
}

/// Tình trạng giọng đọc của cảnh và nút nghe
fn dong_giong(ui: &mut Ui, da: &DuAn, i: usize, c: &Canh) {
    let s = m().s;
    if m().tt_giong(da, i) == Tt::KhongLoi {
        let hien = |v: f64| format!("{} giây", so_viet(v, 1));
        let (vao, v) = truot(ui, "Cảnh dài", 1.0..=8.0, 0.5, c.nghi.max(1.0) as f64, hien);
        if vao {
            m().nho();
        }
        if let Some(v) = v {
            sua(i, |c| c.nghi = v as f32);
        }
        return;
    }
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        match m().tt_giong(da, i) {
            Tt::Co => {
                let ma = format!("canh{i}");
                let dang = s.nghe.with(|n| *n == ma);
                let n = if dang { Nut::moi("Dừng").voi("vuong") } else { Nut::moi("Nghe câu này").voi("loa") };
                if ui.add(n.nho()).clicked() {
                    if dang {
                        m().tat_nghe();
                    } else if let Some(c) = m().clip_canh(da, i) {
                        m().nghe_song(&ma, c.du.clone());
                    }
                }
            }
            Tt::Dang => dang_lam(ui, "Đang đọc câu này…"),
            _ => {
                if ui.add(Nut::moi("Đọc câu này").voi("loa").nho()).clicked() {
                    spawn_local(async move {
                        if let Err(e) = m().doc_canh(vec![i]).await {
                            m().loi(e)
                        }
                    });
                }
            }
        }
        if c.am.starts_with("kho/") {
            phu(ui, "giọng của bạn");
        }
    });
}

/// Các hình trong cảnh: bấm để đổi, có ô ghi nhãn và số
fn hang_hinh(ui: &mut Ui, i: usize, c: &Canh) {
    let s = m().s;
    let co_so = matches!(c.bo_cuc.as_str(), "bieu_do" | "duong_di" | "so_sanh");
    for (k, h) in c.hinh.iter().enumerate() {
        ui.push_id(("hinh", k), |ui| {
            ui.horizontal(|ui| {
                let w = ui.available_width() - 52.0 - 44.0 - 16.0 - if co_so { 100.0 } else { 0.0 };
                let ten = loi::hinh::ten(&h.e);
                let re = o_hinh(ui, &h.e, 52.0, &format!("Đổi hình {ten}"));
                if re.on_hover_text(ten).clicked() {
                    s.hop.set(Hop::ChonHinh(i, Some(k)));
                }
                let mut t = h.chu.clone();
                let o = OChu::moi("Nhãn dưới hình").goi_y("nhãn").rong(w).ve(ui, ui.scope_id().with("nhan"), &mut t);
                if o.vao {
                    m().nho();
                }
                if o.doi {
                    sua(i, |c| {
                        if let Some(h) = c.hinh.get_mut(k) {
                            h.chu = t
                        }
                    });
                }
                if co_so {
                    if let Some(v) = o_so(ui, ui.scope_id().with("so"), h.gt) {
                        sua_nho(i, |c| {
                            if let Some(h) = c.hinh.get_mut(k) {
                                h.gt = v
                            }
                        });
                    }
                }
                if ui.add(Nut::net("dong", "Bỏ hình này").tron()).clicked() {
                    sua_nho(i, |c| {
                        if k < c.hinh.len() {
                            c.hinh.remove(k);
                        }
                    });
                }
            });
        });
    }
    if c.hinh.len() < 6 && ui.add(Nut::moi("Thêm hình").voi("them").nho()).clicked() {
        s.hop.set(Hop::ChonHinh(i, None));
    }
}
/// Ô gõ số: chỉ nhận khi gõ xong, để đang gõ dở "1," không bị đổi
fn o_so(ui: &mut Ui, id: Id, gt: f32) -> Option<f32> {
    let gon = |v: f32| match v {
        0.0 => String::new(),
        v if v.fract() == 0.0 => format!("{v:.0}"),
        v => format!("{v}").replace('.', ","),
    };
    let nho = id.with("dang_go");
    let mut t = ui.data(|d| d.get_temp::<String>(nho)).unwrap_or_else(|| gon(gt));
    let o = OChu::moi("Số").goi_y("số").rong(92.0).ve(ui, id, &mut t);
    if o.re.has_focus() {
        ui.data_mut(|d| d.insert_temp(nho, t));
        return None;
    }
    let dang = ui.data(|d| d.get_temp::<String>(nho).is_some());
    ui.data_mut(|d| d.remove::<String>(nho));
    let v = loi::loi_van::doc_so(&t).unwrap_or(0.0);
    (dang && v != gt).then_some(v)
}

/// Nhân vật có mặt trong cảnh
fn cac_nguoi(ui: &mut Ui, da: &DuAn, i: usize, c: &Canh) {
    let dv = ds_rong("Nhân vật chính", da.nhan_vat.iter().map(|n| (n.ma.clone(), n.ten.clone())));
    for (k, p) in c.nguoi.iter().enumerate() {
        let dat = |f: fn(&mut NguoiDat, String), v: String| {
            sua_nho(i, |c| {
                if let Some(p) = c.nguoi.get_mut(k) {
                    f(p, v)
                }
            })
        };
        ui.push_id(("nguoi", k), |ui| {
            let co_ten = dv.len() > 1;
            let bo = |ui: &mut Ui| {
                if ui.add(Nut::net("dong", "Bỏ người này").tron()).clicked() {
                    sua_nho(i, |c| {
                        if k < c.nguoi.len() {
                            c.nguoi.remove(k);
                        }
                    });
                }
            };
            // có nhân vật đặt tên thì hàng trên chọn ai, hàng dưới chọn dáng và nét mặt
            if co_ten {
                hang_day(ui, |ui, w| {
                    cot(ui, w - 52.0, |ui| {
                        if let Some(v) = chon(ui, "Ai", &dv, &p.ai) {
                            dat(|p, v| p.ai = v, v);
                        }
                    });
                    bo(ui);
                });
            }
            hang_day(ui, |ui, w| {
                let w = (w - if co_ten { 8.0 } else { 60.0 }) / 2.0;
                cot(ui, w, |ui| {
                    if let Some(v) = chon(ui, "Đang làm gì", nguoi::TEN_DANG, &p.dang) {
                        dat(|p, v| p.dang = v, v);
                    }
                });
                cot(ui, w, |ui| {
                    if let Some(v) = chon(ui, "Nét mặt", nguoi::TEN_MAT, &p.mat) {
                        dat(|p, v| p.mat = v, v);
                    }
                });
                if !co_ten {
                    bo(ui);
                }
            });
        });
    }
    if c.nguoi.len() < 3 && ui.add(Nut::moi("Thêm người").voi("nguoi").nho()).clicked() {
        sua_nho(i, |c| {
            let noi = if c.nguoi.is_empty() { "1" } else { "" };
            c.nguoi.push(nguoi_moi(noi))
        });
    }
}
/// Hàng các ô có nhãn, đáy thẳng nhau
fn hang_day(ui: &mut Ui, f: impl FnOnce(&mut Ui, f32)) {
    let w = ui.available_width();
    ui.allocate_ui_with_layout(vec2(w, 73.0), Layout::left_to_right(Align::Max), |ui| f(ui, w));
}
fn cot(ui: &mut Ui, w: f32, f: impl FnOnce(&mut Ui)) {
    ui.allocate_ui_with_layout(vec2(w, 73.0), Layout::top_down(Align::Min), |ui| {
        ui.set_width(w);
        f(ui)
    });
}

/// Những lựa chọn ít dùng
fn them_lua_chon(ui: &mut Ui, da: &DuAn, i: usize, c: &Canh) {
    let s = m().s;
    let dau = c.tieng.split(',').next().unwrap_or("").split('@').next().unwrap_or("").trim();
    let tieng = ds_rong("Tự chọn theo cảnh", m().tieng_ten.borrow().iter().cloned());
    doi(ui, |a, b| {
        if let Some(v) = chon(a, "Máy quay", MAY_QUAY, &c.may_quay) {
            sua_nho(i, |c| c.may_quay = v);
        }
        if let Some(v) = chon(b, "Tiếng động", &tieng, dau) {
            sua_nho(i, |c| c.tieng = v);
        }
    });
    if !dau.is_empty() {
        let ma = format!("tieng{i}");
        let ten = if s.nghe.with(|n| *n == ma) { "Dừng" } else { "Nghe tiếng này" };
        if ui.add(Nut::moi(ten).voi("loa").nho()).clicked() {
            m().nghe_tep(ma, format!("tieng/{dau}.mp3"));
        }
    }
    let ai = ds_rong("Giọng chung của video", da.nhan_vat.iter().map(|n| (n.ma.clone(), n.ten.clone())));
    if let Some(v) = chon(ui, "Ai đọc câu này", &ai, &c.vai) {
        sua_nho(i, |c| c.vai = v);
    }
    if ui.add(Nut::moi("Dùng tệp giọng riêng cho cảnh này").voi("tai_len").nho()).clicked() {
        spawn_local(async move {
            let Some(p) = nhap::chon_tep(Loai::Tieng, false).await.pop() else { return };
            let r = async { m().tep_mot_canh(i, nhap::doc_tep(p, 200).await?.1).await }.await;
            if let Err(e) = r {
                m().loi(e)
            }
        });
    }
    if c.am.starts_with("kho/") {
        cat_giong(ui, i, c);
    }
}
/// Kéo lại chỗ cắt của tệp giọng khi app chia lệch
fn cat_giong(ui: &mut Ui, i: usize, c: &Canh) {
    let (a, b) = c.tep_am().map_or((0.0, 1.0), |(_, a, b)| (a, b));
    let dat = |a: f32, b: f32| {
        sua(i, |c| {
            if let Some((t, _, _)) = c.tep_am() {
                c.am = format!("{t}@{:.2}-{:.2}", a.max(0.0), b.max(a + 0.3));
            }
        })
    };
    phu(ui, "Đoạn giọng của cảnh này trong tệp. Nghe bị cụt hoặc lẫn câu khác thì chỉnh:");
    for (ten, da, db) in [("Bắt đầu", 0.2, 0.0), ("Kết thúc", 0.0, 0.2)] {
        ui.push_id(ten, |ui| {
            ui.horizontal(|ui| {
                let k = mau(ui).muc;
                let g = be_chu(ui, ten, 16.0, Dam::Thuong, k, 80.0, 1);
                let (r, _) = ui.allocate_exact_size(vec2(76.0, 38.0), Sense::hover());
                ui.painter().galley(Pos2::new(r.left(), r.center().y - g.size().y / 2.0), g, k);
                if ui.add(Nut::moi("Sớm hơn").nho()).clicked() {
                    dat(a - da, b - db);
                }
                if ui.add(Nut::moi("Muộn hơn").nho()).clicked() {
                    dat(a + da, b + db);
                }
            });
        });
    }
    if ui.add(Nut::moi("Bỏ, dùng giọng của app").nho()).clicked() {
        sua_nho(i, |c| c.am.clear());
    }
}
