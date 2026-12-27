//! Cửa sổ của app: thanh đầu, năm ngăn bên trái, màn xem, dải phim. Mỗi ngăn là một tệp riêng.
mod cai_dat;
pub mod cai_go;
mod canh;
mod chung;
mod hop;
mod lam;
mod nhan_vat;
mod noi_ai;
mod noi_dung;
mod tieng;
mod tro_ly;
pub mod tu_do;
use crate::{
    ai::{self, CoAi, Noi},
    cap_nhat,
    doc_giong::Tt,
    du_an::Muc,
    hang, he,
    may::{m, Hop, May, The, S},
    nen::*,
};
use chung::*;
use eframe::egui::{
    self, accesskit::Role, vec2, Align, Color32, CornerRadius, CursorIcon, Id, Key, Layout, Modifiers, Order, Pos2,
    Rect, ScrollArea, Sense, Shadow, Stroke, StrokeKind, Ui, UiBuilder, Vec2, WidgetInfo,
};
use loi::nguoi::NhanVat;
pub use nhan_vat::NvMoi;
use std::{cell::RefCell, path::PathBuf, sync::Arc};

/// Danh sách video đã lưu: chưa mở, mở được, hoặc hỏng kèm lý do
type DsMuc = Option<Result<Vec<Muc>, String>>;
/// Những thứ nhiều ngăn cùng nhìn vào
#[derive(Clone, Copy)]
struct Kho {
    noi: RwSignal<Noi>,
    bo: RwSignal<Vec<NhanVat>>,
    muc: RwSignal<DsMuc>,
}
thread_local! { static KHO: RefCell<Option<Kho>> = const { RefCell::new(None) }; }
fn kho() -> Kho {
    KHO.with(|k| k.borrow().expect("giao diện chưa mở"))
}
/// Đọc lại danh sách video đã lưu
fn nap_muc() {
    let s = kho().muc;
    spawn_local(async move { s.set(Some(crate::du_an::ds().await)) });
}
/// Ảnh nhỏ trong cuộc trò chuyện
pub fn dat_anh_nho(k: &str, a: &image::RgbaImage) {
    if let Some(c) = ctx() {
        chung::dat_anh(&c, k, a);
    }
}

pub struct Xuong {
    s: S,
    cua: hop::Cua,
    /// chiều cao phần chân của lần vẽ trước
    cao_chan: f32,
    chon_cu: usize,
    nay_cu: usize,
    the_cu: Option<The>,
    /// đang hỏi có đóng app thật không vì còn lưu video dở
    hoi_dong: bool,
}
/// Mở máy, nạp kho hình và mở video mẫu đầu tiên
impl Xuong {
    pub fn moi(c: &egui::Context, a: Arc<hang::Ai>, it_ve: bool) -> Xuong {
        dat_ctx(c);
        dat_dang(c);
        dat_chu_de(c, nho("chu_de").as_deref().unwrap_or(""));
        let s = S::moi();
        ai::dat_tin(s.co_ai);
        let k = Kho { noi: RwSignal::new(Noi::default()), bo: RwSignal::new(vec![]), muc: RwSignal::new(None) };
        KHO.with(|x| *x.borrow_mut() = Some(k));
        let may = May::mo(s);
        may.it_ve.set(it_ve);
        ai::mo(a, k.noi);
        if let Some(u) = cap_nhat::may() {
            u.dat_tu_dong(cai_dat::tu_cap_nhat());
            let c = c.clone();
            u.khi_doi(move || c.request_repaint());
            u.chay_ngam();
        }
        spawn_local(async move {
            may.nap_mau().await;
            if let Err(e) = may.khoi_dong().await {
                may.loi(e);
                return;
            }
            let dau = may.s.mau.with(|v| v.first().map(|m| m.ma.clone()));
            if let Some(k) = dau.filter(|_| may.s.da.with(|d| d.canh.is_empty())) {
                if let Err(e) = may.mo_mau(&k, "vi", false).await {
                    may.loi(e);
                }
            }
        });
        spawn_local(async move {
            k.bo.set(crate::tro_ly::bo_nhan_vat().await);
            let v = crate::du_an::ds().await;
            if let (Some(c), Ok(v)) = (nho("mo_cuoi"), &v) {
                m().s.do_dang.set(v.iter().find(|x| x.ma == c).cloned());
            }
            k.muc.set(Some(v));
            // ảnh trong đề bài đang gõ dở lần trước
            let rieng = s.de.xem().anh.clone();
            if !rieng.is_empty() {
                m().nap_rieng(&loi::canh::DuAn { rieng, ..Default::default() }).await;
            }
        });
        Xuong {
            s,
            cua: Default::default(),
            cao_chan: 0.0,
            chon_cu: 0,
            nay_cu: 0,
            the_cu: None,
            hoi_dong: false,
        }
    }
    fn ve(&mut self, ui: &mut Ui) {
        let r = ui.max_rect();
        let k = mau(ui);
        ui.painter().rect_filled(r, 0.0, k.giay);
        nho_co_cua_so(ui.ctx());
        self.phim_tat(ui.ctx());
        self.tha_tep(ui);
        let dau = Rect::from_min_size(r.min, vec2(r.width(), 62.0));
        let cot = Rect::from_min_max(dau.left_bottom(), Pos2::new(r.left() + cot_rong(r.width()), r.bottom()));
        let man = Rect::from_min_max(cot.right_top(), r.max);
        self.o(ui, "dau", dau, |me, ui| me.dau(ui));
        self.o(ui, "cot", cot, |me, ui| me.cot(ui));
        self.o(ui, "man", man, |me, ui| me.man(ui));
        ui.painter().vline(cot.right(), cot.y_range(), Stroke::new(1.0, k.ke));
        ui.painter().hline(dau.x_range(), dau.bottom(), Stroke::new(1.0, k.ke));
        let ctx = ui.ctx().clone();
        hop::ve(&ctx, &mut self.cua);
        self.dong_app(&ctx);
        bao_tin(&ctx);
    }
    fn o(&mut self, ui: &mut Ui, ten: &str, r: Rect, f: impl FnOnce(&mut Self, &mut Ui)) {
        let b = UiBuilder::new().id_salt(ten).max_rect(r).layout(Layout::top_down(Align::Min));
        ui.scope_builder(b, |ui| {
            ui.set_clip_rect(r.intersect(ui.clip_rect()));
            f(self, ui)
        });
    }

    // ---------- phím tắt, thả tệp, đóng app ----------
    /// Phím cách: phát, dừng. Ctrl+Z: hoàn tác. Bỏ qua khi đang gõ chữ hoặc đang mở cửa sổ con.
    fn phim_tat(&self, ctx: &egui::Context) {
        if ctx.text_edit_focused() || self.s.hop.with(|h| *h != Hop::Khong) || egui::Popup::is_any_open(ctx) {
            return;
        }
        let an = |mo, k| ctx.input_mut(|i| i.consume_key(mo, k));
        if an(Modifiers::NONE, Key::Space) {
            m().phat_dung();
        }
        if an(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z) || an(Modifiers::COMMAND, Key::Y) {
            m().lam_lai();
        } else if an(Modifiers::COMMAND, Key::Z) {
            m().hoan_tac();
        }
        // mũi tên để dành cho thanh trượt, dãy ngăn khi chúng đang được chọn
        if ctx.memory(|x| x.focused().is_none()) {
            let d = ctx.input(|i| i.key_pressed(Key::ArrowRight) as i32 - i.key_pressed(Key::ArrowLeft) as i32);
            if d != 0 {
                m().toi(self.s.t.get() + d as f64);
            }
        }
    }
    /// Thả tệp vào cửa sổ: ngăn nào đang mở thì ngăn đó nhận
    fn tha_tep(&mut self, ui: &Ui) {
        let (tren, tha) = ui.input(|i| {
            let t: Vec<PathBuf> = i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect();
            (!i.raw.hovered_files.is_empty(), t)
        });
        let loi = match (self.s.hop.get(), self.s.the.get()) {
            (Hop::ChonHinh(..), _) => "Thả ảnh vào đây để đặt vào cảnh",
            (Hop::Khong, The::NoiDung) => "Thả tệp chữ hoặc ảnh vào đây để làm tư liệu",
            (Hop::Khong, The::NhanVat) => "Thả ảnh vào đây để AI vẽ lại thành nhân vật",
            (Hop::Khong, The::Tieng) => "Thả tệp giọng vào đây",
            (Hop::Khong, The::TroLy) => "Thả ảnh vào đây để gửi cho trợ lý",
            _ => "",
        };
        if tren && !loi.is_empty() {
            let r = ui.ctx().content_rect();
            let p = ui.ctx().layer_painter(egui::LayerId::new(Order::Tooltip, Id::unique("tha")));
            p.rect_filled(r, 0.0, Color32::from_rgba_unmultiplied(8, 40, 28, 190));
            let khung = r.shrink(26.0);
            p.rect_stroke(khung, 14.0, Stroke::new(3.0, Color32::WHITE), StrokeKind::Inside);
            p.text(r.center(), egui::Align2::CENTER_CENTER, loi, phong(26.0, Dam::Het), Color32::WHITE);
        }
        if tha.is_empty() {
            return;
        }
        match (self.s.hop.get(), self.s.the.get()) {
            (Hop::ChonHinh(i, k), _) => hop::dung_anh(i, k, tha),
            (Hop::Khong, The::NoiDung) => noi_dung::nhan_tep(tha),
            (Hop::Khong, The::NhanVat) => nhan_vat::nhan_anh(tha),
            (Hop::Khong, The::Tieng) => tieng::nhan_giong(tha),
            (Hop::Khong, The::TroLy) => tro_ly::nhan_anh(tha),
            _ => m().loi("Đóng cửa sổ nhỏ này trước rồi thả tệp vào ngăn cần dùng"),
        }
    }
    /// Đang lưu video mà bấm đóng app thì hỏi lại
    fn dong_app(&mut self, ctx: &egui::Context) {
        let dang = self.s.xuat.with(|x| x.as_ref().is_some_and(|x| x.tep.is_none() && x.loi.is_none()));
        if ctx.input(|i| i.viewport().close_requested()) && dang {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.hoi_dong = true;
        }
        if !self.hoi_dong {
            return;
        }
        let dong = hop::cua_so(ctx, "Video đang lưu dở", 480.0, |ui| {
            chu(ui, "Đóng app bây giờ thì phải lưu lại video này từ đầu.");
            cach(ui, 16.0);
            hang(ui, |ui| {
                if nut(ui, true, Nut::moi("Chờ lưu xong").chinh()) {
                    self.hoi_dong = false;
                    he::thoi_tat();
                }
                if nut(ui, true, Nut::moi("Vẫn đóng")) {
                    crate::xuat::huy();
                    self.s.xuat.set(None);
                    self.hoi_dong = false;
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
        });
        if dong {
            self.hoi_dong = false;
            he::thoi_tat();
        }
    }

    // ---------- thanh đầu ----------
    fn dau(&mut self, ui: &mut Ui) {
        let (s, k) = (self.s, mau(ui));
        let da = s.da.xem();
        let r = ui.max_rect().shrink2(vec2(18.0, 0.0));
        let hep = r.width() < 1230.0;
        let mut phai = r;
        ui.scope_builder(UiBuilder::new().max_rect(r).layout(Layout::right_to_left(Align::Center)), |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            if nut(ui, !da.canh.is_empty(), Nut::moi("Lưu video").chinh()) {
                m().dung();
                s.hop.set(Hop::Xuat);
            }
            ui.add_space(4.0);
            if let cap_nhat::Tt::San(ban) = cap_nhat::trang_thai() {
                let r = ui.add(Nut::moi("Dùng bản mới").voi("tai"));
                let loi = format!("Bản {ban} đã tải xong. Bấm để app đóng rồi mở lại bằng bản mới, video đang làm vẫn còn.");
                if r.on_hover_text(loi).clicked() {
                    he::tat_roi_mo(ui.ctx(), &[]);
                }
            }
            if ui.add(Nut::net("chinh", "Cài đặt").tron()).clicked() {
                s.hop.set(Hop::CaiDat);
            }
            let (lui, toi) = s.lui.get();
            if nut(ui, toi > 0, Nut::net("toi", "Làm lại").tron()) {
                m().lam_lai();
            }
            if nut(ui, lui > 0, Nut::net("lui", "Hoàn tác").tron()) {
                m().hoan_tac();
            }
            let n = |net, ten: &str| if hep { Nut::net(net, ten).tron() } else { Nut::moi(ten).voi(net).tron() };
            if ui.add(n("thu_muc", "Video của tôi")).clicked() {
                s.hop.set(Hop::Video);
            }
            if ui.add(n("luoi", "Kiểu hình")).clicked() {
                s.hop.set(Hop::KieuHinh);
            }
            let ten = match s.co_ai.get() {
                CoAi::Co { .. } => format!("AI: {}", ngan(&ai::ten(), 20)),
                CoAi::ChuaRo => "Đang tìm AI…".to_string(),
                CoAi::Khong => "Tìm AI".to_string(),
            };
            let r = ui.add(Nut::moi(ten).voi("ai").tron().nhan("AI của app"));
            if r.on_hover_text("Xem app đang dùng AI nào, tìm thêm AI miễn phí").clicked() {
                s.hop.set(Hop::NoiAi);
            }
            phai.max.x = ui.min_rect().left();
        });
        ui.scope_builder(UiBuilder::new().max_rect(phai).layout(Layout::left_to_right(Align::Center)), |ui| {
            tua_mot(ui, crate::TEN, 21.0);
            ui.add_space(10.0);
            let w = (phai.right() - ui.cursor().left() - 96.0).clamp(80.0, 340.0);
            let mut t = da.ten.clone();
            let o = OChu::moi("Tên video").goi_y("Tên video").tran().rong(w).ve(ui, Id::unique("ten_video"), &mut t);
            if o.vao {
                m().nho();
            }
            if o.doi {
                m().sua(|d| d.ten = t);
            }
            let tt = if !crate::du_an::cua_toi(&da.ma) {
                "Video mẫu"
            } else if s.luu.get() {
                "Đã lưu"
            } else {
                "Đang lưu…"
            };
            let g = be_chu(ui, tt, 15.0, Dam::Thuong, k.mo, 90.0, 1);
            let (r, re) = ui.allocate_exact_size(g.size(), Sense::hover());
            re.widget_info(|| WidgetInfo::labeled(Role::Label, true, tt));
            ui.painter().galley(r.min, g, k.mo);
        });
    }

    // ---------- cột trái ----------
    fn cot(&mut self, ui: &mut Ui) {
        let s = self.s;
        ui.spacing_mut().item_spacing.y = 0.0;
        thanh_the(ui, s);
        let the = s.the.get();
        if self.the_cu != Some(the) {
            self.the_cu = Some(the);
            if the == The::NoiDung {
                nap_muc();
            }
        }
        let co_chan = matches!(the, The::NoiDung | The::TroLy);
        let r = ui.available_rect_before_wrap();
        let chan = if co_chan { self.cao_chan } else { 0.0 };
        let tren = Rect::from_min_max(r.min, Pos2::new(r.right(), r.bottom() - chan));
        let chon = s.chon.get();
        let doi_canh = std::mem::replace(&mut self.chon_cu, chon) != chon;
        ui.scope_builder(UiBuilder::new().max_rect(tren).id_salt("cuon"), |ui| {
            ScrollArea::vertical()
                .id_salt(format!("{the:?}"))
                .auto_shrink(false)
                .stick_to_bottom(the == The::TroLy)
                .content_margin(egui::Margin { left: 20, right: 20, top: 20, bottom: 28 })
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 8.0;
                    match the {
                        The::NoiDung => noi_dung::ve(ui),
                        The::Canh => canh::ve(ui, doi_canh),
                        The::NhanVat => nhan_vat::ve(ui),
                        The::Tieng => tieng::ve(ui),
                        The::TroLy => tro_ly::ve(ui),
                    }
                });
        });
        if co_chan {
            let k = mau(ui);
            let duoi = Rect::from_min_max(Pos2::new(r.left(), r.bottom() - chan), r.max);
            ui.painter().hline(duoi.x_range(), duoi.top(), Stroke::new(1.0, k.ke));
            let o = Rect::from_min_size(duoi.min + vec2(20.0, 14.0), vec2(duoi.width() - 40.0, 400.0));
            let c = ui.scope_builder(UiBuilder::new().max_rect(o).id_salt("chan"), |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                match the {
                    The::NoiDung => noi_dung::chan(ui),
                    _ => tro_ly::o_gui(ui),
                }
            });
            let cao = c.response.rect.height() + 28.0;
            if (cao - self.cao_chan).abs() > 0.5 {
                self.cao_chan = cao;
                ui.ctx().request_discard("phần chân đổi chiều cao");
            }
        }
    }

    // ---------- màn xem ----------
    fn man(&mut self, ui: &mut Ui) {
        let (s, k) = (self.s, mau(ui));
        ui.spacing_mut().item_spacing.y = 0.0;
        let r = ui.max_rect();
        let da = s.da.xem();
        let moc = s.moc.xem();
        let t = s.t.get();
        let nay = s.canh_luc(t);
        // đứng yên thì cảnh đang xem cũng là cảnh đang sửa
        let doi_nay = std::mem::replace(&mut self.nay_cu, nay) != nay;
        if doi_nay && !s.chay.get() && s.chon.get() != nay {
            s.chon.set(nay);
        }
        let ngang = da.khung == "16:9";
        let thap = r.height() < 640.0;
        let o_nho = match (ngang, thap) {
            (true, false) => vec2(156.0, 88.0),
            (true, true) => vec2(114.0, 64.0),
            (false, false) => vec2(104.0, 104.0),
            (false, true) => vec2(64.0, 64.0),
        };
        let cao_phim = o_nho.y + if thap { 26.0 } else { 26.0 + 6.0 + 38.0 };
        let phim = Rect::from_min_max(Pos2::new(r.left(), r.bottom() - cao_phim), r.max);
        let dieu = Rect::from_min_max(Pos2::new(r.left(), phim.top() - 68.0), Pos2::new(r.right(), phim.top()));
        let nhac = self.dong_nhac(ui, &da);
        let cao_nhac = if nhac.is_some() { 54.0 } else { 0.0 };
        let o_nhac = Rect::from_min_max(Pos2::new(r.left(), dieu.top() - cao_nhac), dieu.right_top());
        let mat = Rect::from_min_max(r.min, o_nhac.right_top());
        ve_mat(ui, mat, &da);
        if let Some(n) = nhac {
            ui.painter().hline(o_nhac.x_range(), o_nhac.top(), Stroke::new(1.0, k.ke2));
            let b = UiBuilder::new().max_rect(o_nhac.shrink2(vec2(18.0, 8.0))).id_salt("nhac");
            ui.scope_builder(b.layout(Layout::left_to_right(Align::Center)), |ui| ve_nhac(ui, n));
        }
        ui.painter().hline(dieu.x_range(), dieu.top(), Stroke::new(1.0, k.ke));
        dieu_khien(ui, dieu, s, &moc, t, da.canh.len());
        ui.painter().hline(phim.x_range(), phim.top(), Stroke::new(1.0, k.ke2));
        let b = UiBuilder::new().max_rect(phim).id_salt("phim").layout(Layout::left_to_right(Align::Min));
        ui.scope_builder(b, |ui| dai_phim(ui, s, &da, nay, doi_nay, o_nho, !thap));
    }
    /// Dòng nhỏ dưới màn xem: đang đọc giọng, thiếu giọng
    fn dong_nhac(&self, _: &Ui, da: &loi::canh::DuAn) -> Option<Nhac> {
        let s = self.s;
        if let Some((ten, p)) = s.tai.get() {
            return Some(Nhac::Tai(ten, p));
        }
        let n = da.canh.len();
        let may = m();
        let (mut chua, mut doc, mut mo) = (0, 0, false);
        for i in 0..n {
            match may.tt_giong(da, i) {
                Tt::Chua => chua += 1,
                Tt::Dang => {
                    chua += 1;
                    // lời thu sẵn đang mở chỉ mất một thoáng, không cần báo
                    if da.canh[i].am.is_empty() {
                        doc += 1
                    } else {
                        mo = true
                    }
                }
                _ => {}
            }
        }
        if doc > 0 {
            Some(Nhac::Doc(chua))
        } else if chua > 0 && !mo && s.san.get() {
            Some(Nhac::Chua(chua, chua == n))
        } else {
            None
        }
    }
}
enum Nhac {
    Tai(String, f64),
    Doc(usize),
    Chua(usize, bool),
}
fn ve_nhac(ui: &mut Ui, n: Nhac) {
    ui.spacing_mut().item_spacing.x = 14.0;
    let ten = match &n {
        Nhac::Tai(t, _) => t.clone(),
        Nhac::Doc(c) => format!("Đang đọc giọng, còn {c} câu"),
        Nhac::Chua(_, true) => "Video này chưa có giọng đọc".into(),
        Nhac::Chua(c, _) => format!("{c} câu chưa có giọng đọc"),
    };
    let g = be_chu(ui, &ten, 16.0, Dam::Thuong, mau(ui).muc, ui.available_width(), 1);
    let (r, re) = ui.allocate_exact_size(g.size(), Sense::hover());
    re.widget_info(|| WidgetInfo::labeled(Role::Label, true, &ten));
    ui.painter().galley(r.min, g, mau(ui).muc);
    match n {
        Nhac::Tai(_, p) => tien(ui, p),
        Nhac::Doc(_) => {
            ui.scope(|ui| {
                ui.set_max_width(ui.available_width() - 90.0);
                tien(ui, -1.0);
            });
            if ui.add(Nut::moi("Dừng").nho()).clicked() {
                m().dung_doc();
            }
        }
        Nhac::Chua(..) => {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(Nut::moi("Đọc giọng").nho()).clicked() {
                    m().doc_het();
                }
            });
        }
    }
}
/// Mặt bàn cắt giấy và hình của video nằm giữa
fn ve_mat(ui: &mut Ui, r: Rect, da: &loi::canh::DuAn) {
    let k = mau(ui);
    let p = ui.painter().with_clip_rect(r);
    p.rect_filled(r, 0.0, k.mat);
    let g = r.center();
    for (buoc, m) in [(24.0, k.mat3), (120.0, k.mat2)] {
        let n = (r.width() / 2.0 / buoc) as i32;
        for i in -n..=n {
            p.vline(p.round_to_pixel_center(g.x + i as f32 * buoc), r.y_range(), Stroke::new(1.0, m));
        }
        let n = (r.height() / 2.0 / buoc) as i32;
        for i in -n..=n {
            p.hline(r.x_range(), p.round_to_pixel_center(g.y + i as f32 * buoc), Stroke::new(1.0, m));
        }
    }
    let (w, h) = da.co(540);
    let o = r.shrink(22.0);
    let ty = (o.width() / w as f32).min(o.height() / h as f32).max(0.05);
    let v = Rect::from_center_size(g, vec2(w as f32 * ty, h as f32 * ty));
    let bong = Shadow { offset: [0, 10], blur: 34, spread: 0, color: Color32::from_black_alpha(97) };
    p.add(bong.as_shape(v, 4.0));
    p.rect_filled(v, 4.0, Color32::from_rgb(12, 42, 34));
    let may = m();
    if let Some(t) = &*may.man.borrow() {
        // vừa đổi khung mà khung hình mới chưa tới thì giữ đúng tỉ lệ của khung hình cũ
        let c = t.resolution_vec2();
        let z = (v.width() / c.x).min(v.height() / c.y);
        dan(ui, t.id(), UV, Rect::from_center_size(v.center(), c * z), 4);
    }
    let re = ui.interact(v, Id::unique("man_hinh"), Sense::click());
    re.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Hình của video"));
    if re.clicked() {
        may.phat_dung();
    }
    if !may.s.san.get() {
        let t = p.layout_no_wrap("Đang mở kho hình…".into(), phong(16.0, Dam::Thuong), Color32::from_rgb(234, 245, 239));
        let o = Rect::from_center_size(g, t.size() + vec2(32.0, 18.0));
        p.rect_filled(o, 8.0, Color32::from_black_alpha(115));
        p.galley(o.min + vec2(16.0, 9.0), t, Color32::WHITE);
    }
}
/// Nút phát, thanh thời gian chia theo cảnh, đồng hồ
fn dieu_khien(ui: &mut Ui, r: Rect, s: S, moc: &[loi::canh::Moc], t: f64, so: usize) {
    let k = mau(ui);
    let r = r.shrink2(vec2(18.0, 0.0));
    let o = Rect::from_center_size(Pos2::new(r.left() + 24.0, r.center().y), Vec2::splat(48.0));
    let bat = so > 0;
    let re = ui.interact(o, Id::unique("phat"), if bat { Sense::click() } else { Sense::hover() });
    let (chay, doi) = (s.chay.get(), s.doi_phat.get());
    re.widget_info(|| WidgetInfo::labeled(Role::Button, bat, if chay { "Dừng" } else { "Phát" }));
    let nen = if re.hovered() && bat { k.chinh2 } else { k.chinh };
    ui.painter().circle_filled(o.center(), 24.0, if bat { nen } else { k.ke });
    if doi {
        ve_quay(ui, o.center(), 9.0, k.tren);
    } else {
        net(ui, if chay { "tam_dung" } else { "phat" }, Rect::from_center_size(o.center(), Vec2::splat(20.0)), k.tren);
    }
    tieu_diem(ui, &re, o, 24.0);
    if re.clicked() {
        m().phat_dung();
    }
    let dai = s.dai();
    let gio_ = format!("{} / {}", phut(t.min(dai)), phut(dai));
    let g = be_chu(ui, &gio_, 15.0, Dam::Thuong, k.mo, 200.0, 1);
    // chừa chỗ đều nhau để thanh không nhảy khi chữ số đổi
    let rong = be_chu(ui, &format!("{0} / {0}", "00:00"), 15.0, Dam::Thuong, k.mo, 200.0, 1).size().x.max(g.size().x);
    ui.painter().galley(Pos2::new(r.right() - g.size().x, r.center().y - g.size().y / 2.0), g, k.mo);
    let thanh = Rect::from_min_max(
        Pos2::new(o.right() + 14.0, r.center().y - 22.0),
        Pos2::new(r.right() - rong - 14.0, r.center().y + 22.0),
    );
    let re = ui.interact(thanh, Id::unique("thanh_gio"), Sense::click_and_drag()).on_hover_cursor(CursorIcon::PointingHand);
    re.widget_info(|| WidgetInfo::slider(true, t, "Vị trí đang xem"));
    if moc.is_empty() || dai <= 0.0 {
        ui.painter().rect_filled(Rect::from_center_size(thanh.center(), vec2(thanh.width(), 8.0)), 2.0, k.ke);
        return;
    }
    let khe = if moc.len() > 60 { 1.0 } else { 3.0 };
    let w = thanh.width() - khe * (moc.len() - 1) as f32;
    let mut x = thanh.left();
    let tro = re.interact_pointer_pos().map(|p| p.x);
    let mut toi = None;
    for m in moc {
        let rong = (w * m.dai / dai as f32).max(1.0);
        let o = Rect::from_min_size(Pos2::new(x, thanh.center().y - 4.0), vec2(rong, 8.0));
        let day = ((t as f32 - m.dau) / m.dai.max(0.01)).clamp(0.0, 1.0);
        ui.painter().rect_filled(o, 2.0, k.ke);
        if day > 0.0 {
            ui.painter().rect_filled(Rect::from_min_size(o.min, vec2(rong * day, 8.0)), 2.0, k.chinh);
        }
        if let Some(p) = tro.filter(|p| *p >= x - khe) {
            toi = Some(m.dau + ((p - x) / rong).clamp(0.0, 1.0) * m.dai);
        }
        x += rong + khe;
    }
    if tro.is_some() {
        m().toi(toi.unwrap_or(0.0) as f64);
    }
    tieu_diem(ui, &re, thanh, 4.0);
    if re.has_focus() {
        ui.memory_mut(|x| {
            x.set_focus_lock_filter(re.id, egui::EventFilter { horizontal_arrows: true, ..Default::default() })
        });
        let d = ui.input(|i| i.key_pressed(Key::ArrowRight) as i32 - i.key_pressed(Key::ArrowLeft) as i32);
        if d != 0 {
            m().toi(t + d as f64);
        }
    }
}
/// Dải hình nhỏ của các cảnh
fn dai_phim(ui: &mut Ui, s: S, da: &loi::canh::DuAn, nay: usize, doi: bool, o: Vec2, co_chu: bool) {
    let k = mau(ui);
    let may = m();
    ScrollArea::horizontal()
        .id_salt("dai_phim")
        .auto_shrink(false)
        .content_margin(egui::Margin { left: 18, right: 18, top: 12, bottom: 14 })
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            for (i, c) in da.canh.iter().enumerate() {
                let cao = o.y + if co_chu { 44.0 } else { 0.0 };
                let (r, re) = ui.allocate_exact_size(vec2(o.x, cao), Sense::click());
                let dang = i == nay;
                let loi = if c.loi.is_empty() { "(không lời)" } else { &c.loi };
                re.widget_info(|| WidgetInfo::selected(Role::Button, true, dang, format!("Cảnh {}: {loi}", i + 1)));
                if dang && doi {
                    ui.scroll_to_rect(r.expand2(vec2(60.0, 0.0)), None);
                }
                if re.clicked() {
                    s.chon.set(i);
                    may.toi_canh(i);
                }
                if !ui.is_rect_visible(r) {
                    continue;
                }
                let a = Rect::from_min_size(r.min, o);
                ui.painter().rect_filled(a, 5.0, k.ke2);
                if let Some((_, t)) = may.thu.borrow().get(&i) {
                    dan(ui, t.id(), uv_day(t.resolution_vec2(), a.size()), a, 5);
                }
                let v = if dang { Stroke::new(3.0, k.chinh) } else { Stroke::new(1.0, k.ke) };
                ui.painter().rect_stroke(a, 5.0, v, StrokeKind::Outside);
                if co_chu {
                    let (d, mau_) = if dang { (Dam::Vua, k.muc) } else { (Dam::Thuong, k.mo) };
                    let mut j = job(loi, 13.5, d, mau_);
                    j.wrap.max_width = o.x;
                    j.wrap.max_rows = 2;
                    j.sections.iter_mut().for_each(|s| s.format.line_height = Some(18.0));
                    let g = ui.painter().layout_job(j);
                    ui.painter().galley(Pos2::new(r.left(), a.bottom() + 6.0), g, mau_);
                }
            }
        });
}
fn cot_rong(w: f32) -> f32 {
    if w < 1180.0 {
        392.0
    } else {
        432.0
    }
}
/// Chữ dài quá thì cắt, thêm ba chấm
fn ngan(t: &str, n: usize) -> String {
    if t.chars().count() <= n {
        t.into()
    } else {
        t.chars().take(n - 1).chain(['…']).collect()
    }
}
/// Tựa một dòng, không bẻ
fn tua_mot(ui: &mut Ui, t: &str, co: f32) {
    let k = mau(ui).muc;
    let g = be_chu(ui, t, co, Dam::Het, k, f32::INFINITY, 1);
    let (r, re) = ui.allocate_exact_size(g.size(), Sense::hover());
    re.widget_info(|| WidgetInfo::labeled(Role::Heading, true, t));
    ui.painter().galley(r.min, g, k);
}
/// Chủ đề: theo máy, sáng, tối
fn dat_chu_de(c: &egui::Context, t: &str) {
    c.set_theme(match t {
        "sang" => egui::ThemePreference::Light,
        "toi" => egui::ThemePreference::Dark,
        _ => egui::ThemePreference::System,
    });
}

/// Nhớ cỡ cửa sổ cho lần mở sau. Đang mở to hết cỡ thì giữ lại cỡ trước đó.
fn nho_co_cua_so(ctx: &egui::Context) {
    let (khung, to, an) = ctx.input(|i| {
        let v = i.viewport();
        (v.inner_rect, v.maximized.unwrap_or(false), v.minimized.unwrap_or(false))
    });
    let Some(khung) = khung.filter(|k| !an && k.width() > 300.0 && k.height() > 300.0) else { return };
    let co = if to {
        nho("cua_so").and_then(|t| crate::man_hinh::doc(&t)).map_or(vec2(1440.0, 900.0), |c| c.0)
    } else {
        khung.size() * ctx.zoom_factor()
    };
    ghi_nho("cua_so", &crate::man_hinh::viet(co, to));
}

const THE: [(The, &str); 5] = [
    (The::NoiDung, "Nội dung"),
    (The::Canh, "Từng cảnh"),
    (The::NhanVat, "Nhân vật"),
    (The::Tieng, "Tiếng"),
    (The::TroLy, "Trợ lý"),
];
fn thanh_the(ui: &mut Ui, s: S) {
    let k = mau(ui);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 50.0), Sense::hover());
    ui.painter().hline(r.x_range(), r.bottom(), Stroke::new(1.0, k.ke));
    let trong = r.shrink2(vec2(8.0, 0.0));
    // tên dài thì ngăn rộng hơn, để khoảng hở giữa các tên bằng nhau
    let rong = THE.map(|(_, ten)| be_chu(ui, ten, 15.0, Dam::Vua, k.muc, f32::INFINITY, 1).size().x);
    let le = (trong.width() - rong.iter().sum::<f32>()) / THE.len() as f32;
    let mut x = trong.left();
    for (i, (t, ten)) in THE.iter().enumerate() {
        let o = Rect::from_min_size(Pos2::new(x, trong.top()), vec2(rong[i] + le, r.height()));
        x = o.right();
        let re = ui.interact(o, Id::unique(("the", i)), Sense::click());
        let dang = s.the.get() == *t;
        re.widget_info(|| WidgetInfo::selected(Role::Tab, true, dang, ten));
        let mau_ = if dang || re.hovered() { k.muc } else { k.mo };
        chu_giua(ui, o, ten, phong(15.0, Dam::Vua), mau_);
        if dang {
            let g = Rect::from_min_max(Pos2::new(o.left(), o.bottom() - 3.0), o.max);
            ui.painter().rect_filled(g, 0.0, k.chinh);
        }
        tieu_diem(ui, &re, o.shrink(4.0), 4.0);
        if re.has_focus() {
            let d = ui.input(|x| x.key_pressed(Key::ArrowRight) as i32 - x.key_pressed(Key::ArrowLeft) as i32);
            if d != 0 {
                let j = (i as i32 + d).rem_euclid(THE.len() as i32) as usize;
                s.the.set(THE[j].0);
                ui.memory_mut(|x| x.request_focus(Id::unique(("the", j))));
            }
        }
        if re.clicked() {
            s.the.set(*t);
        }
    }
}

/// Dòng báo ở cuối màn hình, nằm trên mọi cửa sổ con
fn bao_tin(ctx: &egui::Context) {
    let s = m().s;
    let Some(b) = s.bao.get() else { return };
    let r = egui::Area::new(Id::unique("bao_tin"))
        .order(Order::Tooltip)
        .anchor(egui::Align2::CENTER_BOTTOM, vec2(0.0, -22.0))
        .show(ctx, |ui| {
            let k = mau(ui);
            let nen = if b.loi { k.nhan } else { k.muc };
            let f = egui::Frame::new().fill(nen).corner_radius(CornerRadius::same(8));
            f.inner_margin(egui::Margin { left: 18, right: 6, top: 6, bottom: 6 }).show(ui, |ui| {
                ui.horizontal(|ui| {
                    let mut j = job(b.chu.as_str(), 16.0, Dam::Thuong, k.giay);
                    j.wrap.max_width = (ctx.content_rect().width() - 100.0).min(580.0);
                    let g = ui.painter().layout_job(j);
                    let (r, re) = ui.allocate_exact_size(vec2(g.size().x, g.size().y.max(38.0)), Sense::hover());
                    re.widget_info(|| WidgetInfo::labeled(Role::Label, true, &b.chu));
                    ui.painter().galley(Pos2::new(r.left(), r.center().y - g.size().y / 2.0), g, k.giay);
                    let (o, re) = ui.allocate_exact_size(Vec2::splat(38.0), Sense::click());
                    re.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Đóng lời báo"));
                    if re.hovered() {
                        ui.painter().rect_filled(o, 8.0, k.giay.gamma_multiply(0.2));
                    }
                    net(ui, "dong", Rect::from_center_size(o.center(), Vec2::splat(18.0)), k.giay);
                    re.clicked()
                })
                .inner
            })
            .inner
        });
    if r.inner {
        s.bao.set(None);
    }
}

impl eframe::App for Xuong {
    fn logic(&mut self, _: &egui::Context, _: &mut eframe::Frame) {
        chay_viec();
    }
    fn ui(&mut self, ui: &mut Ui, f: &mut eframe::Frame) {
        let t = std::time::Instant::now();
        self.ve(ui);
        // việc vừa bấm được chạy ngay, khỏi chờ nhịp sau
        chay_viec();
        tu_do::dem_khung(t.elapsed(), f.info().cpu_usage);
    }
    fn on_exit(&mut self) {
        if he::sap_xoa() {
            return;
        }
        m().luu_ngay();
        ghi_nho_ngay();
    }
}
