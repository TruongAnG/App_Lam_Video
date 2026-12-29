//! Các cửa sổ mở đè: kho kiểu hình theo từng repo, video đã lưu, lưu video, chọn hình, nguồn, thu âm.
use super::{cai_dat, chung::*, kho, nap_muc, noi_ai};
use crate::{
    ai, du_an, du_lieu as dl, he,
    mau::Mau as VideoMau,
    may::{m, Hop, The},
    nen::*,
    nhap::{self, Loai},
    xuat::{self, Buoc, TienDo},
};
use eframe::egui::{
    self, accesskit::Role, vec2, Color32, Frame, Id, Margin, Modal, Pos2, Rect, ScrollArea, Sense,
    Shadow, Stroke, StrokeKind, Ui, Vec2, WidgetInfo,
};
use loi::{canh::*, kieu, loi_van};
use std::path::PathBuf;

pub fn dong() {
    m().s.hop.set(Hop::Khong)
}
/// Cửa sổ con ở giữa màn hình. Trả về true khi người dùng đóng nó.
pub fn cua_so(ctx: &egui::Context, ten: &str, rong: f32, than: impl FnOnce(&mut Ui)) -> bool {
    cua_so_chan(ctx, ten, rong, than, None::<fn(&mut Ui)>)
}
/// Như trên, có thêm phần chân luôn nhìn thấy
pub fn cua_so_chan(
    ctx: &egui::Context,
    ten: &str,
    rong: f32,
    than: impl FnOnce(&mut Ui),
    chan: Option<impl FnOnce(&mut Ui)>,
) -> bool {
    let man = ctx.content_rect();
    let w = rong.min(man.width() - 32.0);
    let id = Id::unique(("cua_so", ten));
    let nen = if ctx.global_style().visuals.dark_mode { 0x1a201d } else { 0xffffff };
    let nen = Color32::from_rgb((nen >> 16) as u8, (nen >> 8) as u8, nen as u8);
    let bong = Shadow { offset: [0, 18], blur: 50, spread: 0, color: Color32::from_black_alpha(80) };
    let r = Modal::new(id)
        .backdrop_color(Color32::from_rgba_unmultiplied(8, 18, 13, 140))
        .frame(Frame::new().fill(nen).corner_radius(10.0).shadow(bong))
        .show(ctx, |ui| {
            let k = mau(ui);
            ui.set_width(w);
            // khung nổi của egui mặc định chỉ cao 400, phải nới ra cho vừa màn hình
            ui.set_max_height(man.height() - 32.0);
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut dong = false;
            let (d, _) = ui.allocate_exact_size(vec2(w, 58.0), Sense::hover());
            let g = be_chu(ui, ten, 20.0, Dam::Het, k.muc, w - 90.0, 1);
            let re = ui.interact(d.with_max_x(d.right() - 60.0), id.with("ten"), Sense::hover());
            re.widget_info(|| WidgetInfo::labeled(Role::Heading, true, ten));
            ui.painter().galley(Pos2::new(d.left() + 20.0, d.center().y - g.size().y / 2.0), g, k.muc);
            let o = Rect::from_min_size(Pos2::new(d.right() - 54.0, d.top() + 7.0), Vec2::splat(44.0));
            dong |= ui.put(o, Nut::net("dong", "Đóng").tron()).clicked();
            ui.painter().hline(d.x_range(), d.bottom(), Stroke::new(1.0, k.ke));
            // chiều cao phần chân của lần vẽ trước, để phần thân chừa chỗ
            let nho = id.with("chan");
            let cao = if chan.is_some() { ui.data(|x| x.get_temp::<f32>(nho)).unwrap_or(80.0) } else { 0.0 };
            ScrollArea::vertical()
                .id_salt(ten)
                .max_height((man.height() - 32.0 - 58.0 - cao).max(120.0))
                .auto_shrink([false, true])
                .content_margin(Margin { left: 20, right: 20, top: 18, bottom: 22 })
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 8.0;
                    than(ui)
                });
            if let Some(f) = chan {
                let y = ui.cursor().top();
                ui.painter().hline(d.x_range(), y, Stroke::new(1.0, k.ke));
                let r = Frame::new().inner_margin(Margin::symmetric(20, 14)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 8.0;
                    f(ui)
                });
                ui.data_mut(|x| x.insert_temp(nho, r.response.rect.height()));
            }
            dong
        });
    r.inner || r.should_close()
}

/// Những gì các cửa sổ con cần nhớ trong lúc đang mở
#[derive(Default)]
pub struct Cua {
    cu: Hop,
    /// thứ tiếng xem mẫu và repo đang lọc
    ngu: String,
    loc: u8,
    xoa: String,
    co: String,
    /// ô tìm hình, kết quả của câu đang tìm, gợi ý theo lời của cảnh
    q: String,
    kq: (String, Vec<(String, String)>),
    goi_y: Vec<(String, String)>,
    thu: Option<RwSignal<Thu>>,
    pub ai: noi_ai::NhoAi,
    pub cai: cai_dat::NhoCai,
}

pub fn ve(ctx: &egui::Context, c: &mut Cua) {
    let s = m().s;
    let h = s.hop.get();
    if c.cu != h {
        if c.cu == Hop::ThuAm {
            spawn_local(async {
                nhap::dung_thu(false).await;
            });
        }
        let vua = Cua { cu: h.clone(), ngu: "vi".into(), co: "1080".into(), ..Default::default() };
        *c = vua;
        match h {
            Hop::Video => nap_muc(),
            Hop::Xuat => {
                s.da.with(|d| xuat::bo_neu_cu(d, s.xuat));
                m().xem_noi_luu();
            }
            Hop::CaiDat => m().xem_noi_luu(),
            Hop::ChonHinh(i, _) => c.goi_y = goi_y(&s.da.with(|d| d.canh.get(i).map(|c| c.loi.clone()).unwrap_or_default())),
            _ => {}
        }
    }
    let da_dong = match h {
        Hop::Khong => return,
        Hop::KieuHinh => cua_so(ctx, "Kiểu hình", 1120.0, |ui| kieu_hinh(ui, c)),
        Hop::GiayPhep => cua_so(ctx, "Nguồn và giấy phép", 720.0, giay_phep),
        Hop::Video => cua_so(ctx, "Video của tôi", 1120.0, |ui| video_cua_toi(ui, c)),
        Hop::Xuat => cua_so(ctx, "Lưu video", 560.0, |ui| luu_video(ui, c)),
        Hop::ChonHinh(i, k) => {
            let ten = if k.is_some() { "Đổi hình" } else { "Thêm hình" };
            cua_so(ctx, ten, 1120.0, |ui| chon_hinh(ui, c, i, k))
        }
        Hop::Nguon => cua_so(ctx, "Nguồn tư liệu", 560.0, nguon),
        Hop::ThuAm => thu_am(ctx, c),
        Hop::NoiAi => cua_so(ctx, "AI của app", 720.0, |ui| noi_ai::ve(ui, &mut c.ai)),
        Hop::CaiDat => cua_so(ctx, "Cài đặt", 560.0, |ui| cai_dat::ve(ui, &mut c.cai)),
    };
    // bấm trong cửa sổ có thể đã mở cửa sổ khác, khi đó giữ cái mới
    if da_dong && s.hop.get() == h {
        dong();
    }
}

/// Ảnh tỉ lệ 3:4 trên đầu một thẻ mẫu. Trả về true khi bấm vào ảnh.
fn anh_mau(ui: &mut Ui, tep: &str, nhan: &str, dang: bool) -> bool {
    let k = mau(ui);
    let w = ui.available_width();
    let (r, re) = ui.allocate_exact_size(vec2(w, w * 4.0 / 3.0), Sense::click());
    re.widget_info(|| WidgetInfo::labeled(Role::Button, true, nhan));
    ui.painter().rect_filled(r, 6.0, k.ke2);
    if let Some(t) = anh_tep(ui, tep) {
        dan(ui, t.id(), uv_day(t.resolution_vec2(), r.size()), r, 6);
    }
    let v = if dang { Stroke::new(3.0, k.chinh) } else { Stroke::new(1.0, if re.hovered() { k.mo } else { k.ke }) };
    ui.painter().rect_stroke(r, 6.0, v, StrokeKind::Outside);
    tieu_diem(ui, &re, r, 6.0);
    re.clicked()
}
fn ten_ta(ui: &mut Ui, ten: &str, ta: &str) {
    ui.spacing_mut().item_spacing.y = 4.0;
    ui.add_space(4.0);
    dam(ui, ten);
    let k = mau(ui).mo;
    ui.add(egui::Label::new(job(ta, 14.5, Dam::Thuong, k)).wrap());
    ui.spacing_mut().item_spacing.y = 6.0;
    ui.add_space(4.0);
}

// ---------- kiểu hình ----------
fn xem_mau(ma: &str, ngu: &str) {
    dong();
    let (ma, n) = (ma.to_string(), ngu.to_string());
    spawn_local(async move {
        if let Err(e) = m().mo_mau(&ma, &n, true).await {
            m().loi(e)
        }
    })
}
fn kieu_hinh(ui: &mut Ui, c: &mut Cua) {
    let s = m().s;
    let nay = s.da.with(|d| d.kieu.clone());
    let v = s.mau.xem();
    let ten_repo: Vec<_> = std::iter::once((0u8, format!("Tất cả ({})", kieu::KIEU.len())))
        .chain(kieu::REPO.iter().map(|r| (r.0, r.1.replace("-skills", "").replace("-skill", ""))))
        .collect();
    hang(ui, |ui| {
        for (so, ten) in &ten_repo {
            if ui.add(Nut::moi(ten).o(c.loc == *so)).clicked() {
                c.loc = *so;
            }
        }
    });
    cach(ui, 14.0);
    ui.horizontal(|ui| {
        ui.set_min_height(46.0);
        chu(ui, "Xem mẫu bằng");
        ui.add_space(6.0);
        ui.allocate_ui(vec2(300.0f32.min(ui.available_width()), 46.0), |ui| {
            let ten: Vec<_> = dl::NGU[..3].iter().map(|n| (n.0, n.1.replace("Tiếng ", ""))).collect();
            let ds: Vec<_> = ten.iter().map(|x| (x.0, x.1.as_str())).collect();
            if let Some(x) = chia(ui, "Thứ tiếng của video mẫu", &ds, &c.ngu) {
                c.ngu = x;
            }
        });
    });
    for r in kieu::REPO.iter().filter(|r| c.loc == 0 || c.loc == r.0) {
        let (so, ten, tg, gp, ta) = *r;
        cach(ui, 26.0);
        let k = mau(ui);
        let mut j = job(format!("{so}. {ten}"), 17.0, Dam::Het, k.muc);
        j.append(&format!("{tg}, giấy phép {gp}"), 10.0, dang_chu(14.5, Dam::Thuong, k.mo));
        ui.add(egui::Label::new(j).wrap());
        phu(ui, if so == 8 {
            "Repo này là danh sách link tới hơn 700 skill khác, không có hình để vẽ. App lấy các thể loại trong danh sách làm khung nội dung sẵn."
        } else {
            ta
        });
        cach(ui, 14.0);
        if so == 8 {
            let ds: Vec<&VideoMau> = v.iter().filter(|x| x.repo == 8).collect();
            luoi(ui, &ds, 172.0, vec2(16.0, 22.0), |ui, _, x| the_loai(ui, x, &c.ngu));
            continue;
        }
        let ds: Vec<_> = kieu::KIEU.iter().filter(|k| k.repo == so).collect();
        luoi(ui, &ds, 172.0, vec2(16.0, 22.0), |ui, _, k| {
            let dang = nay == k.ma;
            let mau_ = v.iter().find(|x| x.kieu == k.ma && x.repo != 8);
            let bam = anh_mau(ui, &format!("mau/{}.jpg", k.ma), &format!("Xem mẫu kiểu {}", k.ten), dang);
            ten_ta(ui, k.ten, k.ta);
            let w = ui.available_width();
            if let Some(x) = mau_ {
                let khac = !x.ngu.contains(&c.ngu);
                let ten = if khac { "Xem mẫu (tiếng Việt)" } else { "Xem mẫu" };
                if ui.add(Nut::moi(ten).nho().rong(w)).clicked() || bam {
                    xem_mau(&x.ma, &c.ngu);
                }
            }
            if ui.add(Nut::moi(if dang { "Đang dùng" } else { "Dùng kiểu này" }).nho().rong(w)).clicked() {
                m().nho();
                m().sua_vo(|d| d.kieu = k.ma.into());
                dong();
                if k.ma == "tin_30" {
                    m().sua_de(|d| {
                        d.tim = true;
                        d.moi = true
                    });
                    m().bao("Đã chọn. AI sẽ chỉ tìm chuyện trong 30 ngày qua");
                } else {
                    m().bao("Đã đổi kiểu hình");
                }
            }
        });
    }
    cach(ui, 20.0);
    if ui.add(Nut::moi("Nguồn và giấy phép").nho()).clicked() {
        s.hop.set(Hop::GiayPhep);
    }
}
/// Khung nội dung sẵn, lấy theo thể loại trong danh sách của repo số 8
fn the_loai(ui: &mut Ui, x: &VideoMau, ngu: &str) {
    let bam = anh_mau(ui, &format!("mau/{}.jpg", x.ma), &format!("Xem mẫu {}", x.ten), false);
    ten_ta(ui, &x.ten, &x.ta);
    let w = ui.available_width();
    if ui.add(Nut::moi("Xem mẫu").nho().rong(w)).clicked() || bam {
        xem_mau(&x.ma, ngu);
    }
    if ui.add(Nut::moi("Dùng khung này").nho().rong(w)).clicked() {
        m().sua_de(|d| d.dinh_dang = x.dinh_dang.clone());
        m().sua_vo(|d| d.kieu = x.kieu.clone());
        m().s.lam.set(None);
        m().s.the.set(The::NoiDung);
        dong();
        m().bao("Đã chọn khung này. Giờ gõ đề tài rồi bấm Làm video");
    }
}
/// Hình, phông chữ, giọng, tiếng động lấy từ đâu và theo giấy phép nào
/// Bẻ một dòng dài thành nhiều dòng, mỗi dòng nhiều nhất `n` chữ cái, chỉ bẻ ở dấu cách
fn be_dong(mut l: &str, n: usize) -> Vec<&str> {
    let mut v = vec![];
    while let Some((cuoi, _)) = l.char_indices().nth(n) {
        let Some(cat) = l[..cuoi].rfind(' ').filter(|c| !l[..*c].trim().is_empty()) else { break };
        v.push(&l[..cat]);
        l = &l[cat + 1..];
    }
    v.push(l);
    v
}
#[test]
fn be_dong_dai() {
    assert_eq!(be_dong("một hai ba bốn", 8), ["một hai", "ba bốn"]);
    assert_eq!(be_dong("", 8), [""]);
    assert_eq!(be_dong("  dài_không_có_dấu_cách", 8), ["  dài_không_có_dấu_cách"]);
}
fn giay_phep(ui: &mut Ui) {
    static DONG: std::sync::OnceLock<Vec<&str>> = std::sync::OnceLock::new();
    let ds = DONG.get_or_init(|| crate::GIAY_PHEP.lines().flat_map(|l| be_dong(l, 84)).collect());
    let k = mau(ui).muc;
    ui.spacing_mut().item_spacing.y = 0.0;
    // tệp này dài cả vạn dòng nên chỉ dàn những dòng đang nhìn thấy
    let cao = 22.0;
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), cao * ds.len() as f32), Sense::hover());
    let nhin = ui.clip_rect();
    let dau = ((nhin.top() - r.top()) / cao).max(0.0) as usize;
    let so = (nhin.height() / cao) as usize + 2;
    for (i, l) in ds.iter().enumerate().skip(dau).take(so) {
        let g = be_chu(ui, l, 14.0, Dam::Thuong, k, r.width(), 1);
        ui.painter().galley(Pos2::new(r.left(), r.top() + i as f32 * cao), g, k);
    }
}

// ---------- video của tôi ----------
fn video_cua_toi(ui: &mut Ui, c: &mut Cua) {
    let s = m().s;
    if ui.add(Nut::moi("Làm video mới").voi("them").chinh()).clicked() {
        m().sua_de(|d| {
            *d = De {
                ngu: d.ngu.clone(),
                dai: d.dai,
                chuyen_muc: d.chuyen_muc.clone(),
                tu_chon_kieu: d.tu_chon_kieu,
                ..Default::default()
            }
        });
        s.lam.set(None);
        s.the.set(The::NoiDung);
        dong();
    }
    cach(ui, 18.0);
    let v = kho().muc.xem();
    match v.as_ref() {
        None => {
            phu(ui, "Đang mở…");
        }
        Some(Err(e)) => {
            chu_loi(ui, format!("Chưa mở được danh sách: {e}"));
            if ui.add(Nut::moi("Thử lại")).clicked() {
                nap_muc();
            }
        }
        Some(Ok(v)) if v.is_empty() => {
            phu(ui, "Chưa có video nào. Video bạn làm hoặc sửa sẽ tự lưu ở đây.");
        }
        Some(Ok(v)) => luoi(ui, v, 172.0, vec2(16.0, 22.0), |ui, _, x| {
            let dang = s.da.with(|d| d.ma == x.ma);
            let hinh = if x.hinh.is_empty() { format!("mau/{}.jpg", x.kieu) } else { x.hinh.clone() };
            let bam = anh_mau(ui, &hinh, &format!("Mở {}", x.ten), dang);
            let cm = if x.chuyen_muc.is_empty() { String::new() } else { format!(", {}", x.chuyen_muc) };
            ten_ta(ui, &x.ten, &format!("{}, dài {}{cm}", ngay(x.luc), phut(x.giay)));
            let w = ui.available_width();
            if ui.add(Nut::moi("Mở").nho().rong(w)).clicked() || bam {
                let ma = x.ma.clone();
                spawn_local(async move {
                    match du_an::doc(&ma).await {
                        Ok(d) => {
                            m().mo_du_an(d);
                            dong()
                        }
                        Err(e) => m().loi(e),
                    }
                });
            }
            let hoi = c.xoa == x.ma;
            if ui.add(Nut::moi(if hoi { "Bấm lần nữa để xoá hẳn" } else { "Xoá" }).nho().rong(w)).clicked() {
                if !hoi {
                    c.xoa = x.ma.clone();
                    return;
                }
                c.xoa.clear();
                let ma = x.ma.clone();
                spawn_local(async move {
                    match du_an::xoa(&ma).await {
                        Ok(()) => nap_muc(),
                        Err(e) => m().loi(e),
                    }
                });
            }
        }),
    }
}
/// Ngày theo giờ của máy, từ mốc mili giây
fn ngay(t: f64) -> String {
    let (n, th, d) = ngay_may(t);
    format!("{d}/{th}/{n}")
}

// ---------- lưu video ----------
fn phu_de() {
    let s = m().s;
    let (da, moc) = (s.da.xem(), s.moc.xem());
    let t = srt(&da, &moc);
    spawn_local(async move {
        match nhap::luu_tep(&xuat::ten_tep(&da.ten), "srt", "Phụ đề SRT", t.into_bytes()).await {
            Ok(Some(_)) => m().bao("Đã lưu phụ đề"),
            Ok(None) => {}
            Err(e) => m().loi(e),
        }
    })
}
fn luu_video(ui: &mut Ui, c: &mut Cua) {
    let s = m().s;
    let td = s.xuat;
    let w = ui.available_width();
    let t = td.xem();
    let Some(t) = t.as_ref() else {
        let da = s.da.xem();
        let ten = if da.ten.is_empty() { "Video chưa đặt tên" } else { &da.ten };
        chu(ui, format!("«{ten}», dài {}.", phut(s.dai())));
        cach(ui, 18.0);
        dam(ui, "Độ nét");
        if let Some(v) = chia(ui, "Độ nét", &[("1080", "Full HD"), ("720", "HD, xong nhanh hơn")], &c.co) {
            c.co = v;
        }
        let n: i32 = c.co.parse().unwrap_or(1080);
        let (rw, rh) = da.co(n);
        phu(ui, format!("Tệp MP4 {rw} × {rh}, đăng thẳng lên TikTok, YouTube, Facebook được."));
        cach(ui, 18.0);
        cai_dat::noi_luu(ui, "Lưu vào", Some(xuat::nang_nhat(&da, n, s.dai())));
        let chua = m().chua_doc(&da).len();
        if chua > 0 {
            phu(ui, format!("{chua} câu chưa có giọng, app sẽ đọc nốt trước khi lưu."));
        }
        cach(ui, 18.0);
        if ui.add(Nut::moi("Bắt đầu").chinh().to().rong(w)).clicked() {
            spawn_local(async move { m().xuat(n, td).await });
        }
        if ui.add(Nut::moi("Chỉ lấy phụ đề (.srt)").lien_ket().rong(w)).clicked() {
            phu_de();
        }
        return;
    };
    if let Some(e) = &t.loi {
        chu_loi(ui, e.as_str());
        cach(ui, 18.0);
        // hỏng vì ổ đầy, ổ đã rút ra hay thư mục không cho ghi thì đổi chỗ ngay tại đây được
        cai_dat::noi_luu(ui, "Lưu vào", None);
        cach(ui, 18.0);
        if ui.add(Nut::moi("Thử lại").rong(w)).clicked() {
            td.set(None);
            m().xem_noi_luu();
        }
        return;
    }
    match &t.tep {
        Some(p) => da_luu(ui, t, p.clone()),
        None => dang_luu(ui, t),
    }
}
/// Video đã nằm trong máy: mở xem, mở thư mục, chép ra chỗ khác
fn da_luu(ui: &mut Ui, t: &TienDo, p: PathBuf) {
    let k = mau(ui);
    let w = ui.available_width();
    // hình đầu của video để nhận ra ngay
    let may = m();
    let hinh = may.man.borrow().as_ref().map(|t| (t.id(), t.resolution_vec2()));
    if let Some((id, c)) = hinh {
        let cao = (w * c.y / c.x).min(300.0);
        let (r, re) = ui.allocate_exact_size(vec2(w, cao), Sense::click());
        re.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Mở xem video"));
        ui.painter().rect_filled(r, 8.0, Color32::from_rgb(12, 42, 34));
        dan(ui, id, UV, Rect::from_center_size(r.center(), vec2(cao * c.x / c.y, cao)), 4);
        ui.painter().circle_filled(r.center(), 30.0, Color32::from_black_alpha(150));
        net(ui, "phat", Rect::from_center_size(r.center(), Vec2::splat(26.0)), Color32::WHITE);
        if re.clicked() {
            he::mo_tep(&p);
        }
        cach(ui, 14.0);
    }
    da_xong(ui, &format!("Đã lưu vào máy, {} MB", so_viet(t.mb, 1)), 17.0);
    ui.add(egui::Label::new(job(p.display().to_string(), 15.0, Dam::Thuong, k.mo)).wrap().selectable(true));
    cach(ui, 14.0);
    if ui.add(Nut::moi("Mở xem").voi("phat").chinh().to().rong(w)).clicked() && !he::mo_tep(&p) {
        m().loi("Không mở được tệp. Có thể tệp đã bị dời đi");
    }
    hang(ui, |ui| {
        if ui.add(Nut::moi("Mở thư mục").voi("thu_muc")).clicked() {
            he::mo_noi_chua(&p);
        }
        if ui.add(Nut::moi("Lưu chỗ khác…")).clicked() {
            let p = p.clone();
            spawn_local(async move {
                let ten = p.file_stem().unwrap_or_default().to_string_lossy().into_owned();
                let Some(q) = nhap::chon_cho_luu(&ten, "mp4", "Video MP4").await else { return };
                match lam_nen(move || std::fs::copy(p, q).map_err(|e| e.to_string())).await.and_then(|r| r) {
                    Ok(_) => m().bao("Đã chép thêm một bản"),
                    Err(e) => m().loi(format!("Chưa chép được: {e}")),
                }
            });
        }
        if ui.add(Nut::moi("Lưu phụ đề")).clicked() {
            phu_de();
        }
        if ui.add(Nut::moi("Làm bản khác")).clicked() {
            m().s.xuat.set(None);
            m().xem_noi_luu();
        }
    });
}
fn dang_luu(ui: &mut Ui, t: &TienDo) {
    let ds = [
        (Buoc::Giong, "Đọc giọng"),
        (Buoc::Tieng, "Trộn tiếng"),
        (Buoc::Hinh, "Vẽ từng khung hình"),
        (Buoc::Goi, "Đóng gói"),
    ];
    let k = mau(ui);
    let i = ds.iter().position(|b| b.0 == t.buoc).unwrap_or(0);
    for (n, (b, ten)) in ds.iter().enumerate() {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let (r, _) = ui.allocate_exact_size(vec2(20.0, 24.0), Sense::hover());
            if n < i {
                ui.painter().circle_filled(r.center(), 10.0, k.chinh);
                net(ui, "xong", Rect::from_center_size(r.center(), Vec2::splat(13.0)), k.tren);
            } else {
                ui.painter().circle_stroke(r.center(), 9.0, Stroke::new(2.0, k.ke));
                if n == i {
                    ve_quay(ui, r.center(), 9.0, k.chinh);
                }
            }
            ui.vertical(|ui| {
                ui.add(egui::Label::new(job(*ten, 16.0, Dam::Vua, if n > i { k.mo } else { k.muc })));
                if n == i && matches!(b, Buoc::Hinh | Buoc::Giong) {
                    tien(ui, t.xong);
                    let con = t.con.map_or(String::new(), |c| {
                        let c = c.ceil();
                        if c > 90.0 {
                            format!(", còn chừng {:.0} phút", (c / 60.0).ceil())
                        } else {
                            format!(", còn chừng {c:.0} giây")
                        }
                    });
                    phu(ui, format!("{:.0}%{con}", t.xong * 100.0));
                }
            });
        });
        ui.add_space(6.0);
    }
    phu(ui, "Bạn thu nhỏ cửa sổ hoặc làm việc khác được, đừng đóng app là được.");
    cach(ui, 16.0);
    if ui.add(Nut::moi("Dừng").rong(ui.available_width())).clicked() {
        xuat::huy();
        m().s.xuat.set(None);
    }
}
/// Phụ đề theo đúng mốc giờ của video
pub fn srt(da: &DuAn, moc: &[Moc]) -> String {
    let g = |t: f32| {
        let ms = (t.max(0.0) * 1000.0) as u32;
        format!("{:02}:{:02}:{:02},{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
    };
    let mut o = String::new();
    let mut n = 0;
    for (c, m) in da.canh.iter().zip(moc) {
        if c.loi.trim().is_empty() {
            continue;
        }
        let het = m.tu.last().map_or(m.dai, |t| t.b);
        n += 1;
        o.push_str(&format!("{n}\n{} --> {}\n{}\n\n", g(m.dau), g(m.dau + het), c.loi.trim()));
    }
    o
}

// ---------- chọn hình ----------
/// Hình hợp với lời của cảnh, thêm vài hình hay dùng khi lời quá ngắn
fn goi_y(loi_: &str) -> Vec<(String, String)> {
    let tra = loi_van::Tra::moi();
    let mut v = tra.hop(loi_, 12);
    let them = |v: &mut Vec<(String, String)>, k: &str, n: usize| {
        for (e, t) in loi::hinh::tim(k, n) {
            if !v.iter().any(|x| x.0 == e) {
                v.push((e, t));
            }
        }
    };
    for (_, k) in v.clone() {
        them(&mut v, &k, 4);
    }
    if v.len() < 8 {
        for k in ["mặt cười", "nhà", "cây", "tim", "ngôi sao", "mặt trời", "sách", "điện thoại", "xe", "tiền"] {
            them(&mut v, k, 2);
        }
    }
    v.truncate(40);
    v.into_iter().map(|(e, _)| (e.clone(), loi::hinh::ten(&e))).collect()
}
fn dat_hinh(canh: usize, vi_tri: Option<usize>, e: String) {
    m().nho();
    m().sua(|d| {
        if let Some(c) = d.canh.get_mut(canh) {
            match vi_tri {
                Some(k) if k < c.hinh.len() => c.hinh[k].e = e,
                _ => c.hinh.push(HinhDat { e, ..Default::default() }),
            }
            if c.bo_cuc == "chu_lon" && c.hinh.len() > 1 {
                c.bo_cuc = "nhieu_hinh".into();
            }
        }
    });
    dong();
}
fn dat_rieng(canh: usize, vi_tri: Option<usize>, h: HinhRieng, anh: bool) {
    let ma = h.ma.clone();
    m().sua(|d| {
        if !d.rieng.iter().any(|r| r.ma == h.ma) {
            d.rieng.push(h);
        }
        if let Some(c) = d.canh.get_mut(canh).filter(|c| anh && c.hinh.is_empty()) {
            c.bo_cuc = "anh".into();
        }
    });
    dat_hinh(canh, vi_tri, ma)
}
/// Ảnh người dùng chọn hoặc thả vào cửa sổ chọn hình
pub fn dung_anh(canh: usize, vi_tri: Option<usize>, ds: Vec<PathBuf>) {
    let Some(p) = ds.into_iter().find(|p| Loai::Anh.hop(p)) else {
        m().loi("Cần ảnh png, jpg hoặc webp");
        return;
    };
    spawn_local(async move {
        match m().them_anh(p).await {
            Ok(h) => dat_rieng(canh, vi_tri, h, true),
            Err(e) => m().loi(e),
        }
    });
}
thread_local! { static DANG_VE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
fn chon_hinh(ui: &mut Ui, c: &mut Cua, canh: usize, vi_tri: Option<usize>) {
    let s = m().s;
    let id = Id::unique("tim_hinh");
    let vua = c.kq.0.is_empty() && c.q.is_empty() && ui.data(|d| d.get_temp::<(usize, Option<usize>)>(id)).is_none();
    let o = OChu::moi("Tìm hình")
        .goi_y("Tìm trong 1.842 hình: con mèo, tô phở, xe máy, cờ Việt Nam…")
        .ve(ui, id, &mut c.q);
    if vua && ui.memory(|x| x.focused().is_none()) {
        o.re.request_focus();
    }
    let q = c.q.trim().to_string();
    if c.kq.0 != q {
        c.kq = (q.clone(), if q.is_empty() { vec![] } else { loi::hinh::tim(&q, 80) });
    }
    cach(ui, 12.0);
    hang(ui, |ui| {
        if matches!(ai::co_ai(), ai::CoAi::Co { .. }) {
            let dang = DANG_VE.get();
            let ten = match () {
                _ if dang => "Đang vẽ…".into(),
                _ if q.is_empty() => "Gõ tên rồi nhờ AI vẽ".into(),
                _ => format!("Nhờ AI vẽ «{}»", q.chars().take(24).collect::<String>()),
            };
            if nut(ui, !dang && !q.is_empty(), Nut::moi(ten).voi("but").nho()) {
                DANG_VE.set(true);
                let t = q.clone();
                spawn_local(async move {
                    let r = m().ve_hinh(&t).await;
                    DANG_VE.set(false);
                    match r {
                        Ok(h) if m().s.hop.get() == Hop::ChonHinh(canh, vi_tri) => dat_rieng(canh, vi_tri, h, false),
                        Ok(h) => m().sua(|d| d.rieng.push(h)),
                        Err(e) => m().loi(e.chu),
                    }
                });
            }
        }
        if ui.add(Nut::moi("Dùng ảnh của tôi").voi("tai_len").nho()).clicked() {
            spawn_local(async move {
                let v = nhap::chon_tep(Loai::Anh, false).await;
                if !v.is_empty() {
                    dung_anh(canh, vi_tri, v)
                }
            });
        }
    });
    let bang = |ui: &mut Ui, muoi: &str, v: &[(String, String)]| {
        ui.push_id(muoi, |ui| {
            luoi(ui, v, 76.0, vec2(8.0, 8.0), |ui, _, (e, t)| {
                let w = ui.available_width();
                if o_hinh(ui, e, w, t).on_hover_text(t).clicked() {
                    dat_hinh(canh, vi_tri, e.clone());
                }
            })
        });
    };
    let r: Vec<_> = s.da.with(|d| d.rieng.iter().map(|r| (r.ma.clone(), r.ten.clone())).collect());
    if !r.is_empty() {
        cach(ui, 18.0);
        tua(ui, "Hình riêng của video này", 17.0);
        bang(ui, "rieng", &r);
    }
    cach(ui, 18.0);
    if q.is_empty() {
        tua(ui, "Gợi ý theo lời của cảnh", 17.0);
        bang(ui, "goi_y", &c.goi_y);
    } else if c.kq.1.is_empty() {
        phu(ui, "Không có hình nào khớp. Thử từ khác, hoặc nhờ AI vẽ.");
    } else {
        bang(ui, &q, &c.kq.1);
    }
}

// ---------- nguồn ----------
fn nguon(ui: &mut Ui) {
    let s = m().s;
    let v = s
        .lam
        .with(|l| l.as_ref().map(|l| l.nguon.clone()).filter(|v| !v.is_empty()))
        .unwrap_or_else(|| s.da.with(|d| d.nguon.clone()));
    if v.is_empty() {
        phu(ui, "Video này không dùng tư liệu tìm trên mạng.");
        return;
    }
    phu(
        ui,
        "Các trang tổ AI đã dựa vào. Bạn nên mở vài trang để tự kiểm lại, và có thể dán vào phần mô tả khi đăng.",
    );
    cach(ui, 12.0);
    for (a, u) in &v {
        if u.starts_with("https://") {
            lien_ket(ui, a, u);
        } else {
            chu(ui, format!("{a} {u}"));
        }
    }
    cach(ui, 16.0);
    if ui.add(Nut::moi("Chép tất cả").voi("chep")).clicked() {
        ui.ctx().copy_text(v.iter().map(|(a, u)| format!("{a}: {u}")).collect::<Vec<_>>().join("\n"));
        m().bao("Đã chép");
    }
}

// ---------- thu âm ----------
#[derive(Clone, Default)]
enum Thu {
    #[default]
    Chua,
    /// mở micro từ lúc nào
    Dang(f64),
    Chia,
    Loi(String),
}
fn thu_am(ctx: &egui::Context, c: &mut Cua) -> bool {
    let tt = *c.thu.get_or_insert_with(|| RwSignal::new(Thu::Chua));
    let da = m().s.da.xem();
    let bai: Vec<&str> = da.canh.iter().map(|c| c.loi.trim()).filter(|l| !l.is_empty()).collect();
    let bat = move || {
        m().dung();
        m().tat_nghe();
        spawn_local(async move {
            tt.set(match nhap::bat_dau_thu().await {
                Ok(()) => Thu::Dang(gio()),
                Err(e) => Thu::Loi(e),
            })
        })
    };
    let xong = move || {
        tt.set(Thu::Chia);
        spawn_local(async move {
            let r = match nhap::dung_thu(true).await {
                Some(x) => m().dat_giong(vec![x]).await,
                None => Err("Chưa thu được gì".into()),
            };
            match r {
                Ok(t) => {
                    dong();
                    m().bao(t)
                }
                Err(e) => tt.set(Thu::Loi(e)),
            }
        })
    };
    let than = |ui: &mut Ui| {
        phu(ui, "Đọc một mạch từ đầu tới cuối, nghỉ một nhịp giữa các câu. App tự chia cho từng cảnh.");
        cach(ui, 14.0);
        if bai.is_empty() {
            chu(ui, "Video này chưa có lời để đọc.");
        }
        let k = mau(ui);
        for (i, l) in bai.iter().enumerate() {
            ui.horizontal_top(|ui| {
                let g = be_chu(ui, &format!("{}.", i + 1), 16.0, Dam::Thuong, k.mo, 40.0, 1);
                let (r, _) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::hover());
                ui.painter().galley(Pos2::new(r.left(), r.top() + 3.0), g, k.mo);
                ui.vertical(|ui| {
                    let mut j = job(*l, 20.0, Dam::Thuong, k.muc);
                    j.sections.iter_mut().for_each(|s| s.format.line_height = Some(32.0));
                    ui.add(egui::Label::new(j).wrap());
                });
            });
        }
    };
    let chan = |ui: &mut Ui| {
        let w = ui.available_width();
        match &*tt.xem() {
            t @ (Thu::Chua | Thu::Loi(_)) => {
                if let Thu::Loi(e) = t {
                    chu_loi(ui, e.as_str());
                }
                if nut(ui, !bai.is_empty(), Nut::moi("Bắt đầu thu").voi("mic").chinh().rong(w)) {
                    bat();
                }
            }
            Thu::Dang(t0) => {
                ui.horizontal(|ui| {
                    let k = mau(ui);
                    let (r, re) = ui.allocate_exact_size(vec2(150.0, 44.0), Sense::hover());
                    let gio_ = phut((gio() - t0) / 1000.0);
                    re.widget_info(|| WidgetInfo::labeled(Role::Status, true, format!("Đang thu {gio_}")));
                    ui.painter().circle_filled(Pos2::new(r.left() + 8.0, r.center().y), 6.0, k.nhan);
                    let g = be_chu(ui, &gio_, 17.0, Dam::Vua, k.muc, 80.0, 1);
                    ui.painter().galley(Pos2::new(r.left() + 22.0, r.center().y - g.size().y / 2.0), g, k.muc);
                    // vạch cho thấy micro có nghe được gì không
                    let to = nhap::muc_thu().unwrap_or(0.0).sqrt().clamp(0.02, 1.0);
                    let o = Rect::from_min_size(Pos2::new(r.left() + 74.0, r.center().y - 4.0), vec2(70.0, 8.0));
                    ui.painter().rect_filled(o, 4.0, k.ke);
                    ui.painter().rect_filled(o.with_max_x(o.left() + o.width() * to), 4.0, k.chinh);
                    if ui.add(Nut::moi("Xong, dùng bản này").chinh()).clicked() {
                        xong();
                    }
                    if ui.add(Nut::moi("Bỏ, thu lại")).clicked() {
                        tt.set(Thu::Chua);
                        spawn_local(async {
                            nhap::dung_thu(false).await;
                        });
                    }
                });
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(60));
            }
            Thu::Chia => dang_lam(ui, "Đang chia giọng cho từng cảnh…"),
        }
    };
    cua_so_chan(ctx, "Tự thu giọng", 720.0, than, Some(chan))
}
