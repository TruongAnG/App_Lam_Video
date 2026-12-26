//! Ngăn "Tiếng": thứ tiếng, giọng đọc, giọng của bạn, nhạc nền, tiếng động.
use super::{chung::*, noi_dung::chon_ngu};
use crate::{
    du_lieu as dl,
    may::{m, Hop},
    nen::spawn_local,
    nhap::{self, Loai},
};
use eframe::egui::{accesskit::Role, vec2, Frame, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo};
use std::{cell::Cell, path::PathBuf};

/// Đổi giọng, tốc độ, cao độ: lời thu sẵn của video mẫu không còn hợp nên bỏ đi
fn doi_giong(f: impl FnOnce(&mut loi::canh::DuAn)) {
    m().sua_vo(|d| {
        f(d);
        for c in &mut d.canh {
            if c.am.starts_with("mau/") {
                c.am.clear();
            }
        }
    })
}

pub fn ve(ui: &mut Ui) {
    let s = m().s;
    let da = s.da.xem();
    dam(ui, "Video này nói tiếng gì?");
    if let Some(v) = chon_ngu(ui, &da.ngu) {
        spawn_local(m().doi_ngu(v));
    }
    phu(ui, "Đổi ở đây thì lời đọc và mọi chữ trên hình đều được dịch theo.");
    cach(ui, 24.0);
    if da.canh.iter().any(|c| c.am.starts_with("kho/")) {
        Frame::new().fill(mau(ui).chon).corner_radius(8.0).inner_margin(12.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            chu(ui, "Video đang dùng giọng của bạn.");
            if ui.add(Nut::moi("Dùng giọng của app").nho()).clicked() {
                m().bo_giong_rieng();
            }
        });
        cach(ui, 20.0);
    }
    dam(ui, "Giọng đọc");
    let chon_ = {
        let c = if da.giong.is_empty() { dl::giong_cua_kieu(&da.kieu, &da.ngu) } else { &da.giong };
        dl::giong(c, &da.ngu).ma
    };
    luoi(ui, dl::ds_giong(&da.ngu), 180.0, vec2(8.0, 8.0), |ui, _, g| {
        let ma = format!("giong:{}:{}", da.ngu, g.ma);
        let (nghe, bam) = mot_tieng(ui, &ma, &format!("giọng {}", g.ten), g.ten, g.ta, g.ma == chon_);
        if nghe {
            nghe_giong(g, &da.ngu, ma);
        }
        if bam {
            m().nho();
            doi_giong(|d| d.giong = g.ma.into());
        }
    });
    cach(ui, 12.0);
    let keo = |ui: &mut Ui, nhan: &str, r, buoc, gt: f32, hien: fn(f64) -> String, f: &dyn Fn(f32)| {
        let (vao, v) = truot(ui, nhan, r, buoc, gt as f64, hien);
        if vao {
            m().nho();
        }
        if let Some(v) = v {
            f(v as f32);
        }
    };
    ui.spacing_mut().item_spacing.y = 0.0;
    keo(ui, "Tốc độ đọc", 0.8..=1.4, 0.05, da.toc_do, |v| format!("{} lần", so_viet(v, 2)), &|v| {
        doi_giong(|d| d.toc_do = v)
    });
    let cao = |v: f64| match v {
        0.0 => "gốc".into(),
        v => format!("{}{}", if v > 0.0 { "+" } else { "−" }, so_viet(v.abs(), 1)),
    };
    keo(ui, "Cao thấp", -4.0..=4.0, 0.5, da.cao_do, cao, &|v| doi_giong(|d| d.cao_do = v));
    ui.spacing_mut().item_spacing.y = 8.0;
    cach(ui, 20.0);
    giong_cua_ban(ui);
    cach(ui, 24.0);
    dam(ui, "Nhạc nền");
    let nhac: Vec<(String, String)> = ds_rong("Không nhạc", m().ten_nhac());
    luoi(ui, &nhac, 180.0, vec2(8.0, 8.0), |ui, _, (k, ten)| {
        let ma = if k.is_empty() { String::new() } else { format!("nhac:{k}") };
        let (nghe, bam) = mot_tieng(ui, &ma, &format!("nhạc {ten}"), ten, "", da.nhac == *k);
        if nghe {
            m().nghe_tep(ma, format!("nhac/{k}.mp3"));
        }
        if bam {
            m().nho();
            m().sua_vo(|d| d.nhac = k.clone());
        }
    });
    cach(ui, 12.0);
    ui.spacing_mut().item_spacing.y = 0.0;
    let pt = |v: f64| format!("{:.0}%", v * 100.0);
    keo(ui, "Nhạc to nhỏ", 0.0..=1.0, 0.05, da.nhac_to, pt, &|v| m().sua_vo(|d| d.nhac_to = v));
    keo(ui, "Tiếng động", 0.0..=1.0, 0.05, da.tieng_to, pt, &|v| m().sua_vo(|d| d.tieng_to = v));
    ui.spacing_mut().item_spacing.y = 8.0;
    cach(ui, 14.0);
    if let Some(v) = tick(ui, "Hiện chữ chạy theo lời đọc", da.phu_de) {
        m().nho();
        m().sua_vo(|d| d.phu_de = v);
    }
    phu(
        ui,
        "Nhạc và tiếng động trong app dùng thoải mái, kể cả video kiếm tiền: nhạc do app tự soạn, tiếng động thuộc loại CC0.",
    );
}

/// Một giọng hoặc một bản nhạc: nút nghe thử và ô chọn. `ma` rỗng thì không có gì để nghe.
fn mot_tieng(ui: &mut Ui, ma: &str, nghe_gi: &str, ten: &str, ta: &str, dang: bool) -> (bool, bool) {
    let k = mau(ui);
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 50.0), Sense::hover());
    let id = ui.scope_id().with(("tieng", nghe_gi));
    let re = ui.interact(r, id.with("chon"), Sense::click());
    re.widget_info(|| WidgetInfo::selected(Role::Button, true, dang, if ta.is_empty() { ten.into() } else { format!("{ten}, {ta}") }));
    let v = if dang { k.chinh } else if re.hovered() { k.mo } else { k.ke };
    ui.painter().rect(r, 8.0, if dang { k.chon } else { k.giay }, Stroke::new(1.0, v), StrokeKind::Inside);
    tieu_diem(ui, &re, r, 8.0);
    let mut nghe = false;
    let mut x = r.left() + 14.0;
    if !ma.is_empty() {
        let o = Rect::from_min_size(r.min + vec2(4.0, 4.0), Vec2::splat(42.0));
        let phat = m().s.nghe.with(|n| n == ma);
        let rn = ui.interact(o, id.with("nghe"), Sense::click());
        let nhan = if phat { "Dừng nghe".to_string() } else { format!("Nghe thử {nghe_gi}") };
        rn.widget_info(|| WidgetInfo::labeled(Role::Button, true, &nhan));
        if rn.hovered() {
            ui.painter().rect_filled(o, 6.0, k.ke2);
        }
        let n = if phat { "vuong" } else { "phat" };
        net(ui, n, Rect::from_center_size(o.center(), Vec2::splat(18.0)), if phat { k.chinh } else { k.muc });
        tieu_diem(ui, &rn, o, 6.0);
        nghe = rn.on_hover_text(nhan).clicked();
        x = o.right() + 6.0;
    }
    let rong = r.right() - x - 8.0;
    let a = be_chu(ui, ten, 15.0, Dam::Vua, k.muc, rong, 1);
    if ta.is_empty() {
        ui.painter().galley(Pos2::new(x, r.center().y - a.size().y / 2.0), a, k.muc);
    } else {
        let mut j = job(ta, 13.5, Dam::Thuong, k.mo);
        j.wrap.max_width = rong;
        j.wrap.max_rows = 1;
        j.wrap.break_anywhere = true;
        j.sections.iter_mut().for_each(|s| s.format.line_height = Some(18.0));
        let b = ui.painter().layout_job(j);
        ui.painter().galley(Pos2::new(x, r.top() + 5.0), a, k.muc);
        ui.painter().galley(Pos2::new(x, r.top() + 26.0), b, k.mo);
    }
    (nghe, re.clicked())
}
fn nghe_giong(g: &'static dl::GiongDoc, ngu: &str, ma: String) {
    // ba thứ tiếng chính có câu mẫu thu sẵn, tiếng khác thì đọc thử bằng bộ giọng
    if matches!(ngu, "vi" | "en" | "zh") {
        m().nghe_tep(ma, format!("giong/thu/{ngu}_{}.mp3", g.ma));
        return;
    }
    let s = m().s;
    if s.nghe.with(|x| *x == ma) {
        m().tat_nghe();
        return;
    }
    s.nghe.set(ma.clone());
    let ngu = ngu.to_string();
    spawn_local(async move {
        match m().thu_giong(g, ngu.clone(), dl::cau_thu(&ngu).into()).await {
            Ok(x) => m().nghe_song(&ma, x),
            Err(e) => {
                s.nghe.set(String::new());
                m().loi(e)
            }
        }
    });
}

thread_local! { static BAN: Cell<bool> = const { Cell::new(false) }; }
/// Chia tệp giọng người dùng đưa vào cho từng cảnh
pub fn nhan_giong(mut ds: Vec<PathBuf>) {
    ds.retain(|p| Loai::Tieng.hop(p));
    if ds.is_empty() {
        m().loi("Cần tệp âm thanh: mp3, wav, m4a, ogg hoặc flac");
        return;
    }
    if BAN.replace(true) {
        return;
    }
    ds.sort();
    spawn_local(async move {
        let r = async {
            let mut v = vec![];
            for p in ds {
                v.push(nhap::doc_tep(p, 200).await?);
            }
            m().nhap_giong(v).await
        }
        .await;
        BAN.set(false);
        match r {
            Ok(t) => m().bao(t),
            Err(e) => m().loi(e),
        }
    })
}
/// Giọng thu ở nơi khác hoặc tự thu
fn giong_cua_ban(ui: &mut Ui) {
    gap(ui, "giong_ban", "Giọng của bạn", "tệp có sẵn hoặc tự thu", true, |ui| {
        phu(
            ui,
            "Có giọng làm ở ElevenLabs, CapCut, Vbee, FPT.AI hay giọng tự thu? Đưa tệp vào, app tự chia cho từng cảnh và khớp miệng nhân vật. Chỉ dùng giọng bạn có quyền dùng.",
        );
        cach(ui, 12.0);
        hang(ui, |ui| {
            let ban = BAN.get();
            let ten = if ban { "Đang chia giọng…" } else { "Đưa tệp giọng vào" };
            if nut(ui, !ban, Nut::moi(ten).voi("tai_len").nho()) {
                spawn_local(async {
                    let v = nhap::chon_tep(Loai::Tieng, true).await;
                    if !v.is_empty() {
                        nhan_giong(v)
                    }
                });
            }
            if ui.add(Nut::moi("Tự thu").voi("mic").nho()).clicked() {
                m().s.hop.set(Hop::ThuAm);
            }
        });
    });
}
