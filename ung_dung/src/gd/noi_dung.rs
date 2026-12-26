//! Ngăn "Nội dung": gõ đề tài, đưa tư liệu, chọn định dạng rồi bấm làm.
use super::{chung::*, kho, lam};
use crate::{
    ai::CoAi,
    du_lieu as dl,
    may::{m, Hop},
    nen::spawn_local,
    nhap::{self, Loai},
};
use eframe::egui::{accesskit::Role, vec2, Frame, Id, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, WidgetInfo};
use loi::{canh::De, kieu};
use std::path::PathBuf;

pub fn ve(ui: &mut Ui) {
    if m().s.lam.with(|l| l.is_some()) {
        lam::ve(ui)
    } else {
        de_bai(ui)
    }
}

fn de_bai(ui: &mut Ui) {
    let s = m().s;
    let (de, da) = (s.de.xem(), s.da.xem());
    if let Some(x) = s.do_dang.xem().as_ref().as_ref().filter(|x| x.ma != da.ma) {
        lam_do(ui, &x.ten, &x.ma);
        cach(ui, 20.0);
    }
    dam(ui, "Video nói về gì?");
    let mut t = de.y.clone();
    let o = OChu::moi("Video nói về gì?").goi_y("Gõ một câu là đủ. Ví dụ: vì sao mèo hay gạt đồ xuống đất?");
    if o.dong(3).ve(ui, Id::unique("de"), &mut t).doi {
        m().sua_de(|d| d.y = t);
    }
    cach(ui, 20.0);
    tu_lieu(ui, &de);
    cach(ui, 12.0);
    if let Some(v) = tick(ui, "Tìm thêm thông tin trên mạng", de.tim) {
        m().sua_de(|d| {
            d.tim = v;
            d.moi &= v;
        });
    }
    if de.tim {
        ui.spacing_mut().item_spacing.y = 0.0;
        if let Some(v) = tick(ui, "Chỉ lấy chuyện trong 30 ngày qua", de.moi) {
            m().sua_de(|d| d.moi = v);
        }
        ui.spacing_mut().item_spacing.y = 8.0;
    }
    cach(ui, 20.0);
    dinh_dang(ui, &de);
    cach(ui, 24.0);
    dam(ui, "Kiểu hình");
    let k = kieu::lay(&da.kieu);
    if the_anh(ui, &format!("mau/{}.jpg", k.ma), k.ten, k.ta, "Đổi") {
        s.hop.set(Hop::KieuHinh);
    }
    if let Some(v) = tick(ui, "Để AI chọn kiểu hình hợp với đề tài", de.tu_chon_kieu) {
        m().sua_de(|d| d.tu_chon_kieu = v);
    }
    cach(ui, 20.0);
    dam(ui, "Thứ tiếng");
    if let Some(v) = chon_ngu(ui, &de.ngu) {
        m().sua_de(|d| d.ngu = v);
    }
    cach(ui, 24.0);
    dam(ui, "Khung hình");
    if let Some(v) = khung_hinh(ui, &da.khung) {
        m().nho();
        m().sua_vo(|d| d.khung = v);
    }
    cach(ui, 24.0);
    let dai: Vec<_> = dl::DAI.iter().map(|d| (d.0.to_string(), d.1)).collect();
    if let Some(n) = chon(ui, "Độ dài", &dai, &de.dai.to_string()).and_then(|v| v.parse().ok()) {
        m().sua_de(|d| d.dai = n);
    }
    cach(ui, 24.0);
    nhan_vat_chinh(ui, &de);
    chuyen_muc(ui, &de);
    cach(ui, 20.0);
    hoi_ai_khac(ui, &de);
}

/// Video đang làm dở lần trước
fn lam_do(ui: &mut Ui, ten: &str, ma: &str) {
    let k = mau(ui);
    Frame::new().fill(k.chon).corner_radius(8.0).inner_margin(12.0).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.set_width(ui.available_width() - 88.0);
                let mut j = job("Đang làm dở: ", 16.0, Dam::Vua, k.muc);
                j.append(ten, 0.0, dang_chu(16.0, Dam::Thuong, k.muc));
                ui.label(j);
            });
            if ui.add(Nut::moi("Mở lại").nho().rong(80.0)).clicked() {
                let ma = ma.to_string();
                m().s.do_dang.set(None);
                spawn_local(async move {
                    match crate::du_an::doc(&ma).await {
                        Ok(d) => m().mo_du_an(d),
                        Err(e) => m().loi(e),
                    }
                });
            }
        });
    });
}

/// Thẻ có ảnh, tên, một dòng tả và chữ "Đổi"
pub fn the_anh(ui: &mut Ui, anh: &str, ten: &str, ta: &str, nut: &str) -> bool {
    let k = mau(ui);
    let w = ui.available_width();
    let chu_w = w - 62.0 - 12.0 * 3.0 - 44.0;
    let a = be_chu(ui, ten, 16.0, Dam::Vua, k.muc, chu_w, 1);
    let mut j = job(ta, 14.5, Dam::Thuong, k.mo);
    j.wrap.max_width = chu_w;
    j.wrap.max_rows = 3;
    let b = ui.painter().layout_job(j);
    let cao = (a.size().y + b.size().y + 16.0).max(94.0);
    let (r, re) = ui.allocate_exact_size(vec2(w, cao), Sense::click());
    re.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("{nut} kiểu hình: {ten}")));
    let v = if re.hovered() { k.mo } else { k.ke };
    ui.painter().rect(r, 8.0, k.giay, Stroke::new(1.0, v), StrokeKind::Inside);
    tieu_diem(ui, &re, r, 8.0);
    let o = Rect::from_min_size(Pos2::new(r.left() + 8.0, r.center().y - 39.0), vec2(62.0, 78.0));
    ui.painter().rect_filled(o, 5.0, k.ke2);
    if let Some(t) = anh_tep(ui, anh) {
        dan(ui, t.id(), uv_day(t.resolution_vec2(), o.size()), o, 5);
    }
    let y = r.center().y - (a.size().y + b.size().y) / 2.0;
    let x = o.right() + 12.0;
    let cao_a = a.size().y;
    ui.painter().galley(Pos2::new(x, y), a, k.muc);
    ui.painter().galley(Pos2::new(x, y + cao_a), b, k.mo);
    let g = be_chu(ui, nut, 16.0, Dam::Vua, k.chinh, 60.0, 1);
    ui.painter().galley(Pos2::new(r.right() - 14.0 - g.size().x, r.center().y - g.size().y / 2.0), g, k.chinh);
    re.clicked()
}

/// Thả hoặc chọn tệp chữ, ảnh làm tư liệu cho video sắp làm
pub fn nhan_tep(ds: Vec<PathBuf>) {
    spawn_local(async move {
        for p in ds {
            let r = if Loai::Anh.hop(&p) {
                m().them_anh(p).await.map(|h| m().sua_de(|d| d.anh.push(h)))
            } else {
                nhap::doc_chu(p).await.map(|t| {
                    m().sua_de(|d| {
                        if !d.tu_lieu.trim().is_empty() {
                            d.tu_lieu.push_str("\n\n");
                        }
                        d.tu_lieu.push_str(t.trim());
                    })
                })
            };
            if let Err(e) = r {
                m().loi(e);
            }
        }
    })
}
/// Tư liệu người dùng đưa: chữ, tệp, ảnh
fn tu_lieu(ui: &mut Ui, de: &De) {
    let co = |t: &str| t.split_whitespace().count();
    let ghi = match (co(&de.tu_lieu), de.anh.len()) {
        (0, 0) => "không bắt buộc".to_string(),
        (n, 0) => format!("{n} chữ"),
        (0, a) => format!("{a} ảnh"),
        (n, a) => format!("{n} chữ, {a} ảnh"),
    };
    let mo = !de.tu_lieu.trim().is_empty() || !de.anh.is_empty();
    gap(ui, "tu_lieu", "Tư liệu của bạn", &ghi, mo, |ui| {
        let mut t = de.tu_lieu.clone();
        let o = OChu::moi("Tư liệu của bạn")
            .goi_y("Dán bài viết, ghi chú, kịch bản có sẵn, kết quả tìm được, hoặc link để AI tự mở đọc…");
        if o.dong(6).ve(ui, Id::unique("tu_lieu"), &mut t).doi {
            m().sua_de(|d| d.tu_lieu = t);
        }
        if ui.add(Nut::moi("Chọn tệp chữ hoặc ảnh").nho().voi("tai_len")).clicked() {
            spawn_local(async { nhan_tep(nhap::chon_tep(Loai::ChuAnh, true).await) });
        }
        phu(ui, "Hoặc thả thẳng tệp vào cửa sổ này. Nhận txt, md, srt, png, jpg, webp.");
        if !de.anh.is_empty() {
            hang(ui, |ui| {
                for a in &de.anh {
                    let t = hinh_nho(ui, &a.ma, 84.0).map(|t| (t, vec2(1.0, 1.0)));
                    if anh_bo(ui, t, 84.0, &format!("Bỏ ảnh {}", a.ten)) {
                        let ma = a.ma.clone();
                        m().sua_de(|d| d.anh.retain(|x| x.ma != ma));
                    }
                }
            });
        }
        if !de.tu_lieu.trim().is_empty() {
            cach(ui, 12.0);
            dam(ui, "Dùng tư liệu này thế nào?");
            let ds = [("viet_lai", "Viết lại cho hay"), ("giu", "Giữ nguyên lời"), ("y", "Chỉ lấy ý")];
            if let Some(v) = chia(ui, "Cách dùng tư liệu", &ds, &de.cach) {
                m().sua_de(|d| d.cach = v);
            }
        }
    });
}

/// Bảy định dạng dùng chung, vài công thức lấy từ các repo, và lựa chọn để AI tự chọn
fn dinh_dang(ui: &mut Ui, de: &De) {
    let chon_ = |ui: &mut Ui, ds: &[(&str, &str)]| {
        if let Some(v) = chon_nho(ui, ds, &de.dinh_dang) {
            m().sua_de(|d| d.dinh_dang = v);
        }
    };
    dam(ui, "Định dạng");
    let ds: Vec<_> = std::iter::once(("", "Để AI chọn")).chain(dl::DINH_DANG.iter().map(|d| (d.ma, d.ten))).collect();
    chon_(ui, &ds);
    let them: Vec<_> = dl::DINH_DANG_THEM.iter().map(|d| (d.ma, d.ten)).collect();
    them_dd(ui, "cong_thuc", "Công thức khác", them.iter().any(|x| x.0 == de.dinh_dang), |ui| chon_(ui, &them));
    let ta = match dl::dinh_dang(&de.dinh_dang) {
        None => "AI đọc đề tài, chọn định dạng hợp nhất và nói rõ vì sao. Bạn đổi lại lúc nào cũng được.".into(),
        Some(x) => format!("{}. Ví dụ: {}", x.muc_tieu, x.vi_du),
    };
    phu(ui, ta);
}

pub fn khung_hinh(ui: &mut Ui, gt: &str) -> Option<String> {
    let ds: Vec<_> = dl::KHUNG.iter().map(|k| (k.0, k.1)).collect();
    let r = chia(ui, "Khung hình", &ds, gt);
    if let Some(k) = dl::KHUNG.iter().find(|k| k.0 == gt) {
        phu(ui, format!("Hợp với {}", k.2));
    }
    r
}

/// Ba thứ tiếng chính thành nút, các thứ tiếng khác nằm trong ô chọn
pub fn chon_ngu(ui: &mut Ui, gt: &str) -> Option<String> {
    let ds: Vec<_> = dl::NGU[..3].iter().map(|n| (n.0, n.1)).collect();
    let mut r = chia(ui, "Thứ tiếng", &ds, gt);
    let khac = &dl::NGU[3..];
    let ds = ds_rong("Không", khac.iter().map(|n| (n.0.to_string(), n.1.to_string())));
    let dang = if khac.iter().any(|n| n.0 == gt) { gt } else { "" };
    if let Some(v) = chon(ui, "Tiếng khác", &ds, dang) {
        r = Some(if v.is_empty() { "vi".into() } else { v });
    }
    r
}

/// Nhân vật người dùng muốn dùng cho video sắp làm
fn nhan_vat_chinh(ui: &mut Ui, de: &De) {
    let bo = kho().bo.xem();
    if bo.is_empty() && de.nv.is_empty() {
        return;
    }
    dam(ui, "Nhân vật");
    hang(ui, |ui| {
        if ui.add(Nut::moi("Để AI chọn").o(de.nv.is_empty())).clicked() {
            m().sua_de(|d| d.nv.clear());
        }
        for n in bo.iter() {
            let co = de.nv.iter().any(|x| x.ma == n.ma);
            if ui.add(Nut::moi(&n.ten).o(co)).clicked() {
                m().sua_de(|d| {
                    if co {
                        d.nv.retain(|x| x.ma != n.ma)
                    } else {
                        d.nv.push(n.clone())
                    }
                });
            }
        }
    });
    cach(ui, 24.0);
}

/// Chuyên mục: app nhớ định dạng của các video trước để không lặp lại
fn chuyen_muc(ui: &mut Ui, de: &De) {
    let muc = kho().muc.xem();
    let cu: &[crate::du_an::Muc] = muc.as_ref().as_ref().and_then(|r| r.as_ref().ok()).map_or(&[], |v| v);
    dam(ui, "Chuyên mục (không bắt buộc)");
    let mut t = de.chuyen_muc.clone();
    let o = OChu::moi("Chuyên mục").goi_y("Ví dụ: Chuyện tiền bạc").ve(ui, Id::unique("chuyen_muc"), &mut t);
    if o.doi {
        m().sua_de(|d| d.chuyen_muc = t);
    }
    let gon = |t: &str| t.trim().to_lowercase();
    let c = gon(&de.chuyen_muc);
    // các chuyên mục đã dùng, bấm một cái là điền
    let mut ten: Vec<&str> = vec![];
    for x in cu {
        let t = x.chuyen_muc.trim();
        if !t.is_empty() && gon(t) != c && !ten.contains(&t) && ten.len() < 5 {
            ten.push(t);
        }
    }
    if !ten.is_empty() {
        let ds: Vec<_> = ten.iter().map(|t| (*t, *t)).collect();
        if let Some(v) = chon_nho(ui, &ds, "") {
            m().sua_de(|d| d.chuyen_muc = v);
        }
    }
    let gan: Vec<String> = cu
        .iter()
        .filter(|x| !c.is_empty() && gon(&x.chuyen_muc) == c)
        .take(3)
        .map(|x| format!("«{}» ({})", x.ten, dl::dinh_dang(&x.dinh_dang).map_or("tự do", |d| d.ten)))
        .collect();
    if gan.is_empty() {
        phu(ui, "Ghi cùng một tên cho các video cùng loại, AI sẽ đổi cách kể để không lặp lại.");
    } else {
        phu(ui, format!("Gần đây: {}. AI sẽ tránh lặp lại định dạng.", gan.join(", ")));
    }
}

/// Mang câu hỏi sang AI khác, dán câu trả lời về
fn hoi_ai_khac(ui: &mut Ui, de: &De) {
    let co = !de.y_khac.trim().is_empty();
    let ghi = if co { "đã có ý kiến" } else { "ChatGPT, Gemini, Grok…" };
    gap(ui, "ai_khac", "Hỏi thêm AI khác", ghi, co, |ui| {
        phu(
            ui,
            "Chép lời nhờ này, dán sang AI bạn hay dùng, rồi dán câu trả lời vào ô dưới. Tổ AI trong app sẽ đọc và chọn ý hay.",
        );
        if ui.add(Nut::moi("Chép lời nhờ").nho().voi("chep")).clicked() {
            ui.ctx().copy_text(crate::to_ai::loi_nho(de, &de.ngu));
            m().bao("Đã chép. Dán sang AI khác là được");
        }
        let mut t = de.y_khac.clone();
        let o = OChu::moi("Câu trả lời của AI khác").goi_y("Dán câu trả lời vào đây");
        if o.dong(4).ve(ui, Id::unique("y_khac"), &mut t).doi {
            m().sua_de(|d| d.y_khac = t);
        }
    });
}

/// Nút làm việc chính, luôn nằm dưới cùng
pub fn chan(ui: &mut Ui) {
    let s = m().s;
    let w = ui.available_width();
    let (dang, chay) = s.lam.with(|l| (l.is_some(), l.as_ref().is_some_and(|l| l.chay)));
    if chay {
        if ui.add(Nut::moi("Dừng lại").to().rong(w)).clicked() {
            m().dung_lam();
        }
        return;
    }
    if dang {
        if ui.add(Nut::moi("Sửa đề bài, làm video khác").to().rong(w)).clicked() {
            s.lam.set(None);
        }
        return;
    }
    let co = s.de.with(|d| !d.y.trim().is_empty() || !d.tu_lieu.trim().is_empty());
    match s.co_ai.get() {
        CoAi::Khong => {
            if ui.add(Nut::moi("Tìm AI để làm video").chinh().to().rong(w)).clicked() {
                s.hop.set(Hop::NoiAi);
            }
            giua(ui, "Chưa có AI nào trả lời. Xem lại mạng, hoặc tải AI về chạy trong máy.");
        }
        c => {
            let ten = if c == CoAi::ChuaRo { "Đang tìm AI miễn phí…" } else { "Làm video" };
            if nut(ui, co && c != CoAi::ChuaRo, Nut::moi(ten).chinh().to().rong(w)) {
                spawn_local(m().lam_video(0));
            }
        }
    }
    if nut(ui, co, Nut::moi("Dựng nhanh, không dùng AI").lien_ket().nho().rong(w)) {
        m().dung_nhanh();
    }
}
