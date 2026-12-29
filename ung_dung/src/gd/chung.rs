//! Mảnh ghép nhỏ dùng khắp giao diện: màu, chữ, nét vẽ của nút, nút chia, ô chọn, thanh trượt, ô gõ chữ, hình thu nhỏ.
use crate::nen::{spawn_local, tai_mang, ve_lai};
pub use crate::viet::{phut, so_viet};
use eframe::egui::{
    self, accesskit::Role, epaint::text::TextFormat, text::LayoutJob, vec2, Align, Align2, Color32, ColorImage,
    CornerRadius, CursorIcon, FontData, FontDefinitions, FontFamily, FontId, Frame, Id, Key, Label, Layout, Margin,
    Popup, PopupCloseBehavior, Pos2, Rect, Response, RichText, ScrollArea, Sense, Shadow, Stroke, StrokeKind, TextEdit,
    TextStyle, TextureHandle, TextureId, TextureOptions, Ui, UiBuilder, Vec2, Widget, WidgetInfo,
};
use std::{
    cell::RefCell,
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Arc,
};

// ---------- màu ----------
/// Bảng màu của xưởng: một màu nhấn, nét mảnh, chữ rõ. Mặt bàn xanh là tấm lót cắt giấy.
pub struct Mau {
    pub giay: Color32,
    pub muc: Color32,
    pub mo: Color32,
    pub ke: Color32,
    pub ke2: Color32,
    pub chinh: Color32,
    pub chinh2: Color32,
    pub tren: Color32,
    pub nhan: Color32,
    pub mat: Color32,
    pub mat2: Color32,
    pub mat3: Color32,
    pub chon: Color32,
}
const fn c(x: u32) -> Color32 {
    Color32::from_rgb((x >> 16) as u8, (x >> 8) as u8, x as u8)
}
static SANG: Mau = Mau {
    giay: c(0xffffff),
    muc: c(0x17201c),
    mo: c(0x56625c),
    ke: c(0xcfd6d1),
    ke2: c(0xe3e7e3),
    chinh: c(0x0e6a4c),
    chinh2: c(0x0a5039),
    tren: c(0xffffff),
    nhan: c(0xc2331a),
    mat: c(0x1d5a49),
    mat2: c(0x2b6b59),
    mat3: c(0x235f4e),
    chon: c(0xe4f1ea),
};
static TOI: Mau = Mau {
    giay: c(0x1a201d),
    muc: c(0xeaefec),
    mo: c(0xa3afa9),
    ke: c(0x36403b),
    ke2: c(0x28302c),
    chinh: c(0x37b387),
    chinh2: c(0x58c79e),
    tren: c(0x06251a),
    nhan: c(0xff8167),
    mat: c(0x12362c),
    mat2: c(0x1d4a3d),
    mat3: c(0x164034),
    chon: c(0x1d3a2f),
};
pub fn mau(ui: &Ui) -> &'static Mau {
    if ui.visuals().dark_mode {
        &TOI
    } else {
        &SANG
    }
}

// ---------- chữ ----------
/// Độ đậm của chữ: thường, đậm vừa cho nút và nhãn, đậm hẳn cho tựa
#[derive(Clone, Copy, PartialEq)]
pub enum Dam {
    Thuong,
    Vua,
    Het,
}
pub fn phong(co: f32, d: Dam) -> FontId {
    let ho = match d {
        Dam::Thuong => return FontId::proportional(co),
        Dam::Vua => "vua",
        Dam::Het => "het",
    };
    FontId::new(co, FontFamily::Name(ho.into()))
}
/// Đặt phông và dáng chung cho cả app
pub fn dat_dang(ctx: &egui::Context) {
    ctx.options_mut(|o| o.fallback_theme = egui::Theme::Light);
    let mut f = FontDefinitions::empty();
    let ds: [(&str, &'static [u8]); 3] = [
        ("bvp400", include_bytes!("../../../phong/bvp400.ttf")),
        ("bvp600", include_bytes!("../../../phong/bvp600.ttf")),
        ("bvp800", include_bytes!("../../../phong/bvp800.ttf")),
    ];
    let dat = |f: &mut FontDefinitions, k: &str, d: FontData| f.font_data.insert(k.into(), Arc::new(d));
    for (k, b) in ds {
        dat(&mut f, k, FontData::from_static(b));
    }
    // chữ Trung lấy từ phông đi kèm app, chỉ tốn chỗ khi thật sự có
    let trung = std::fs::read(crate::nen::noi_kho().join("chu_ve/noto_sc.ttf")).ok();
    let co = trung.is_some();
    if let Some(b) = trung {
        dat(&mut f, "sc", FontData::from_owned(b));
    }
    let ho = |k: &str| {
        let mut v = vec![k.to_string()];
        if co {
            v.push("sc".into());
        }
        v
    };
    f.families.insert(FontFamily::Proportional, ho("bvp400"));
    f.families.insert(FontFamily::Monospace, ho("bvp400"));
    f.families.insert(FontFamily::Name("vua".into()), ho("bvp600"));
    f.families.insert(FontFamily::Name("het".into()), ho("bvp800"));
    ctx.set_fonts(f);

    for (chu_de, m) in [(egui::Theme::Light, &SANG), (egui::Theme::Dark, &TOI)] {
        let mut s = egui::Style { visuals: chu_de.default_visuals(), ..Default::default() };
        s.text_styles = [
            (TextStyle::Small, FontId::proportional(15.0)),
            (TextStyle::Body, FontId::proportional(16.0)),
            (TextStyle::Button, phong(16.0, Dam::Vua)),
            (TextStyle::Heading, phong(21.0, Dam::Het)),
            (TextStyle::Monospace, FontId::monospace(15.0)),
        ]
        .into();
        s.spacing.item_spacing = vec2(8.0, 8.0);
        s.spacing.button_padding = vec2(16.0, 8.0);
        s.spacing.interact_size = vec2(38.0, 38.0);
        s.spacing.scroll.floating = true;
        s.spacing.scroll.floating_width = 5.0;
        s.spacing.scroll.bar_width = 11.0;
        s.spacing.scroll.foreground_color = true;
        s.spacing.tooltip_width = 320.0;
        s.interaction.selectable_labels = false;
        s.interaction.tooltip_delay = 0.45;
        s.explanation_tooltips = false;
        s.animation_time = 0.1;
        let v = &mut s.visuals;
        v.override_text_color = Some(m.muc);
        v.weak_text_color = Some(m.mo);
        v.panel_fill = m.giay;
        v.window_fill = m.giay;
        v.extreme_bg_color = m.giay;
        v.text_edit_bg_color = Some(m.giay);
        v.faint_bg_color = m.ke2;
        v.window_stroke = Stroke::new(1.0, m.ke);
        v.window_corner_radius = CornerRadius::same(10);
        v.menu_corner_radius = CornerRadius::same(8);
        v.popup_shadow = Shadow { offset: [0, 6], blur: 20, spread: 0, color: Color32::from_black_alpha(50) };
        v.hyperlink_color = m.chinh;
        v.selection.bg_fill = m.chinh.gamma_multiply(if v.dark_mode { 0.55 } else { 0.28 });
        v.selection.stroke = Stroke::new(1.0, m.chinh);
        v.error_fg_color = m.nhan;
        v.warn_fg_color = m.nhan;
        v.interact_cursor = Some(CursorIcon::PointingHand);
        for w in [
            &mut v.widgets.noninteractive,
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
            &mut v.widgets.open,
        ] {
            w.bg_fill = m.giay;
            w.weak_bg_fill = m.giay;
            w.bg_stroke = Stroke::new(1.0, m.ke);
            w.fg_stroke = Stroke::new(1.0, m.muc);
            w.corner_radius = CornerRadius::same(8);
            w.expansion = 0.0;
        }
        v.widgets.hovered.bg_stroke.color = m.mo;
        v.widgets.active.bg_stroke.color = m.mo;
        // tay nắm thanh cuộn lấy màu nét chữ của ô
        v.widgets.inactive.fg_stroke.color = m.mo;
        ctx.set_style_of(chu_de, s);
    }
}
pub fn kho_chu(co: f32) -> f32 {
    (co * 1.5).round()
}
pub fn dang_chu(co: f32, d: Dam, mau: Color32) -> TextFormat {
    TextFormat { font_id: phong(co, d), color: mau, line_height: Some(kho_chu(co)), ..Default::default() }
}
pub fn job(t: impl Into<String>, co: f32, d: Dam, mau: Color32) -> LayoutJob {
    LayoutJob::simple_format(t.into(), dang_chu(co, d, mau))
}
/// Đoạn chữ thường, tự xuống dòng
pub fn chu(ui: &mut Ui, t: impl Into<String>) -> Response {
    let m = mau(ui).muc;
    ui.add(Label::new(job(t, 16.0, Dam::Thuong, m)).wrap())
}
/// Chữ phụ: nhỏ hơn và nhạt hơn
pub fn phu(ui: &mut Ui, t: impl Into<String>) -> Response {
    let m = mau(ui).mo;
    ui.add(Label::new(job(t, 15.0, Dam::Thuong, m)).wrap())
}
pub fn dam(ui: &mut Ui, t: impl Into<String>) -> Response {
    let m = mau(ui).muc;
    ui.add(Label::new(job(t, 16.0, Dam::Vua, m)).wrap())
}
pub fn tua(ui: &mut Ui, t: impl Into<String>, co: f32) -> Response {
    let m = mau(ui).muc;
    ui.add(Label::new(job(t, co, Dam::Het, m)).wrap())
}
/// Lời báo hỏng, màu đỏ
pub fn chu_loi(ui: &mut Ui, t: impl Into<String>) -> Response {
    let m = mau(ui).nhan;
    ui.add(Label::new(job(t, 16.0, Dam::Thuong, m)).wrap())
}
/// Đường dẫn mở bằng trình duyệt của máy
pub fn lien_ket(ui: &mut Ui, ten: &str, link: &str) -> Response {
    let m = mau(ui).chinh;
    let mut d = dang_chu(16.0, Dam::Thuong, m);
    d.underline = Stroke::new(1.0, m);
    let r = ui.add(Label::new(LayoutJob::simple_format(ten.into(), d)).wrap().sense(Sense::click()));
    r.widget_info(|| WidgetInfo::labeled(Role::Link, true, ten));
    if r.clicked() {
        crate::he::mo_ngoai(link);
    }
    r.on_hover_cursor(CursorIcon::PointingHand)
}
/// Bẻ chữ trong một khung, tối đa `dong` dòng, dài quá thì ba chấm
pub fn be_chu(ui: &Ui, t: &str, co: f32, d: Dam, mau: Color32, rong: f32, dong: usize) -> Arc<egui::Galley> {
    let mut j = job(t, co, d, mau);
    j.wrap.max_width = rong;
    j.wrap.max_rows = dong;
    j.wrap.break_anywhere = dong == 1;
    ui.painter().layout_job(j)
}
/// Khoảng cách tính cả khe đã có sẵn giữa hai dòng
pub fn cach(ui: &mut Ui, px: f32) {
    ui.add_space(px - ui.spacing().item_spacing.y);
}

// ---------- nét vẽ ----------
/// Nét vẽ của nút bấm, khung 24x24
fn duong(ten: &str) -> &'static str {
    match ten {
        "phat" => "M7.5 4.8v14.4L19 12z",
        "tam_dung" => "M8.5 5v14M15.5 5v14",
        "lui" => "M9 14 4 9l5-5M4 9h10a6 6 0 0 1 0 12h-3",
        "toi" => "M15 14l5-5-5-5M20 9H10a6 6 0 0 0 0 12h3",
        "len" => "M6 14l6-6 6 6",
        "xuong" => "M6 10l6 6 6-6",
        "xoa" => "M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v5M14 11v5",
        "chep" => "M9 9h11v11H9zM15 9V4H4v11h5",
        "them" => "M12 5v14M5 12h14",
        "dong" => "M6 6l12 12M18 6L6 18",
        "tai" => "M12 4v11M7 11l5 5 5-5M5 20h14",
        "tim" => "M10.5 17a6.5 6.5 0 1 0 0-13 6.5 6.5 0 0 0 0 13zM15.5 15.5L20 20",
        "loa" => "M4 9.5v5h3.5L12 18V6L7.5 9.5zM15.5 9a4 4 0 0 1 0 6M18 6.5a8 8 0 0 1 0 11",
        "mic" => "M12 14a3 3 0 0 0 3-3V6a3 3 0 0 0-6 0v5a3 3 0 0 0 3 3zM6 11a6 6 0 0 0 12 0M12 17v4M9 21h6",
        "tai_len" => "M12 16V4M7 9l5-5 5 5M4 16v4h16v-4",
        "tai_ve" => "M12 4v12M7 11l5 5 5-5M4 16v4h16v-4",
        "luoi" => "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z",
        "thu_muc" => "M3.5 6h6l2 2.5h9V19h-17z",
        "gui" => "M12 19V5M6 11l6-6 6 6",
        "anh" => "M4 5h16v14H4zM4 16l5-5 4 4 2.5-2.5L20 17M15.5 9.5h.01",
        "but" => "M4 20l1-4L16.5 4.5l3 3L8 19zM14 7l3 3",
        "nguoi" => "M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM5 20a7 7 0 0 1 14 0",
        "xoay" => "M20 11a8 8 0 1 0-2.3 6M20 5v6h-6",
        "vuong" => "M7 7h10v10H7z",
        "nguon" => "M10 14a4 4 0 0 0 6 .4l3-3a4 4 0 0 0-5.6-5.7L12 7M14 10a4 4 0 0 0-6-.4l-3 3a4 4 0 0 0 5.6 5.7L12 17",
        "xong" => "M5 12.5l4.5 4.5L19 7.5",
        "chinh" => "M4 7h9M17 7h3M4 17h3M11 17h9M15 4.5v5M9 14.5v5",
        "mo_ra" => "M14 4h6v6M20 4l-9 9M18 14v6H4V6h6",
        "ai" => "M12 4v3M12 17v3M4 12h3M17 12h3M6.5 6.5l2 2M15.5 15.5l2 2M6.5 17.5l2-2M15.5 8.5l2-2M12 10a2 2 0 1 0 0 4 2 2 0 0 0 0-4z",
        _ => "",
    }
}
thread_local! {
    static NET: RefCell<HashMap<(&'static str, u32), TextureHandle>> = Default::default();
    static HINH: RefCell<HashMap<(String, u32), TextureHandle>> = Default::default();
    static ANH: RefCell<HashMap<String, Option<TextureHandle>>> = Default::default();
}
/// Vẽ một nét biểu tượng vào khung, đúng số điểm ảnh của màn hình nên không bị nhoè
pub fn net(ui: &Ui, ten: &'static str, r: Rect, mau: Color32) {
    let px = ((r.width() * ui.pixels_per_point()).round() as u32).max(8);
    let tex = NET.with(|n| {
        let mut n = n.borrow_mut();
        if n.len() > 200 {
            n.clear();
        }
        n.entry((ten, px)).or_insert_with(|| ve_net(ui.ctx(), ten, px)).id()
    });
    ui.painter().image(tex, r, UV, mau);
}
fn ve_net(ctx: &egui::Context, ten: &'static str, px: u32) -> TextureHandle {
    use tiny_skia::*;
    let mut p = Pixmap::new(px, px).expect("cỡ biểu tượng");
    if let Some(d) = loi::hinh::doc_duong(duong(ten)) {
        let t = Transform::from_scale(px as f32 / 24.0, px as f32 / 24.0);
        let mut son = Paint::default();
        son.set_color(Color::WHITE);
        son.anti_alias = true;
        if matches!(ten, "phat" | "vuong") {
            p.fill_path(&d, &son, FillRule::Winding, t, None);
        }
        let n = Stroke { width: 1.8, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
        p.stroke_path(&d, &son, &n, t, None);
    }
    let a = ColorImage::from_rgba_premultiplied([px as usize; 2], p.data());
    ctx.load_texture(ten, a, TextureOptions::LINEAR)
}
pub const UV: Rect = Rect { min: Pos2 { x: 0.0, y: 0.0 }, max: Pos2 { x: 1.0, y: 1.0 } };
/// Phần giữa của ảnh vừa khít khung, giống object-fit: cover
pub fn uv_day(co: Vec2, khung: Vec2) -> Rect {
    let (a, b) = (co.x / co.y.max(1.0), khung.x / khung.y.max(1.0));
    let (w, h) = if a > b { (b / a, 1.0) } else { (1.0, a / b) };
    Rect::from_center_size(Pos2::new(0.5, 0.5), vec2(w, h))
}
/// Ảnh bo góc, lấp đầy khung
pub fn dan(ui: &Ui, id: TextureId, uv: Rect, r: Rect, bo: u8) {
    let mut s = egui::epaint::RectShape::filled(r, CornerRadius::same(bo), Color32::WHITE);
    s = s.with_texture(id, uv);
    ui.painter().add(s);
}

/// Hình trong kho, vẽ dần từng ít để cửa sổ không khựng. `None` là chưa tới lượt.
pub fn hinh_nho(ui: &Ui, ma: &str, co: f32) -> Option<TextureId> {
    let px = ((co * ui.pixels_per_point()).round() as u32).clamp(16, 1200);
    HINH.with(|h| {
        let mut h = h.borrow_mut();
        let k = (ma.to_string(), px);
        if let Some(t) = h.get(&k) {
            return Some(t.id());
        }
        // mỗi nhịp chỉ vẽ chừng 5 phần nghìn giây
        let ds = Id::unique("han_ve_hinh");
        let nhip = ui.ctx().cumulative_pass_nr();
        let (n, dung) = ui.data(|d| d.get_temp::<(u64, f32)>(ds)).unwrap_or((0, 0.0));
        let dung = if n == nhip { dung } else { 0.0 };
        if dung > 5.0 {
            ve_lai();
            return None;
        }
        let q = std::time::Instant::now();
        let b = loi::hinh::nho(ma, px as i32)?;
        if h.len() > 900 {
            h.clear();
        }
        let a = ColorImage::from_rgba_premultiplied([px as usize; 2], &b);
        let t = ui.ctx().load_texture("hinh", a, TextureOptions::LINEAR);
        let id = t.id();
        h.insert(k, t);
        ui.data_mut(|d| d.insert_temp(ds, (nhip, dung + q.elapsed().as_secs_f32() * 1000.0)));
        Some(id)
    })
}
/// Ảnh từ tệp của app (đường dẫn trong thư mục `kho`) hoặc tệp trên đĩa; mở ở luồng khác
pub fn anh_tep(ui: &Ui, duong: &str) -> Option<TextureHandle> {
    let co = ANH.with(|a| a.borrow().get(duong).cloned());
    if let Some(x) = co {
        return x;
    }
    ANH.with(|a| {
        let mut a = a.borrow_mut();
        if a.len() > 300 {
            a.retain(|_, t| t.is_none());
        }
        a.insert(duong.into(), None);
    });
    let (d, ctx) = (duong.to_string(), ui.ctx().clone());
    spawn_local(async move {
        let r = if PathBuf::from(&d).is_absolute() {
            let p = PathBuf::from(&d);
            crate::nen::lam_nen(move || std::fs::read(p).map_err(|e| e.to_string())).await.and_then(|r| r)
        } else {
            tai_mang(&d).await
        };
        let Ok(b) = r else { return };
        if let Ok(Ok(a)) = crate::nen::lam_nen(move || crate::nhap::mo_anh(&b, 1080)).await {
            dat_anh(&ctx, &d, &a);
            ve_lai();
        }
    });
    None
}
pub fn dat_anh(ctx: &egui::Context, k: &str, a: &image::RgbaImage) {
    let i = ColorImage::from_rgba_unmultiplied([a.width() as usize, a.height() as usize], a.as_raw());
    let t = ctx.load_texture(k, i, TextureOptions::LINEAR);
    ANH.with(|x| x.borrow_mut().insert(k.into(), Some(t)));
}

// ---------- nút ----------
#[derive(Clone, Copy, PartialEq)]
enum Kieu {
    Vien,
    Chinh,
    Tron,
    LienKet,
    /// nút xoá hẳn một thứ: chữ đỏ, bấm vào mới thành nền đỏ
    Xoa,
    /// ô chọn trong một nhóm
    O(bool),
}
pub struct Nut {
    chu: String,
    net: Option<&'static str>,
    kieu: Kieu,
    cao: f32,
    co: f32,
    rong: Option<f32>,
    nhan: Option<String>,
}
impl Nut {
    pub fn moi(chu: impl Into<String>) -> Nut {
        Nut {
            chu: chu.into(),
            net: None,
            kieu: Kieu::Vien,
            cao: 44.0,
            co: 16.0,
            rong: None,
            nhan: None,
        }
    }
    /// Nút chỉ có biểu tượng; `nhan` để máy đọc màn hình và lời nhắc khi rê chuột
    pub fn net(ten: &'static str, nhan: impl Into<String>) -> Nut {
        Nut { net: Some(ten), nhan: Some(nhan.into()), ..Nut::moi("") }
    }
    pub fn voi(mut self, net: &'static str) -> Nut {
        self.net = Some(net);
        self
    }
    pub fn chinh(mut self) -> Nut {
        self.kieu = Kieu::Chinh;
        self
    }
    pub fn tron(mut self) -> Nut {
        self.kieu = Kieu::Tron;
        self
    }
    pub fn lien_ket(mut self) -> Nut {
        self.kieu = Kieu::LienKet;
        self
    }
    /// Nút làm mất hẳn một thứ của người dùng
    pub fn xoa(mut self) -> Nut {
        self.kieu = Kieu::Xoa;
        self
    }
    /// Nút trong một nhóm chọn một
    pub fn o(mut self, dang: bool) -> Nut {
        self.kieu = Kieu::O(dang);
        (self.cao, self.co) = (40.0, 15.0);
        self
    }
    pub fn nho(mut self) -> Nut {
        (self.cao, self.co) = (38.0, 15.0);
        self
    }
    /// Nút làm việc chính ở cuối ngăn
    pub fn to(mut self) -> Nut {
        (self.cao, self.co) = (52.0, 18.0);
        self
    }
    pub fn rong(mut self, w: f32) -> Nut {
        self.rong = Some(w);
        self
    }
    pub fn nhan(mut self, t: impl Into<String>) -> Nut {
        self.nhan = Some(t.into());
        self
    }
}
impl Widget for Nut {
    fn ui(self, ui: &mut Ui) -> Response {
        let m = mau(ui);
        let le = match self.kieu {
            _ if self.chu.is_empty() => 0.0,
            Kieu::O(_) => 13.0,
            _ if self.co < 16.0 => 12.0,
            _ => 16.0,
        };
        let net_co = if self.co < 16.0 { 18.0 } else { 20.0 };
        let khe = if self.net.is_some() && !self.chu.is_empty() { net_co + 8.0 } else { 0.0 };
        let toi_da = self.rong.unwrap_or(ui.available_width().max(60.0)) - le * 2.0 - khe;
        let g = (!self.chu.is_empty())
            .then(|| be_chu(ui, &self.chu, self.co, Dam::Vua, Color32::PLACEHOLDER, toi_da.max(20.0), 1));
        let rong_chu = g.as_ref().map_or(0.0, |g| g.size().x);
        let w = self.rong.unwrap_or(if self.chu.is_empty() { self.cao } else { rong_chu + khe + le * 2.0 });
        let (r, re) = ui.allocate_exact_size(vec2(w, self.cao), Sense::click());
        let nhan = self.nhan.clone().unwrap_or_else(|| self.chu.clone());
        re.widget_info(|| match self.kieu {
            Kieu::O(d) => WidgetInfo::selected(Role::Button, ui.is_enabled(), d, &nhan),
            _ => WidgetInfo::labeled(Role::Button, ui.is_enabled(), &nhan),
        });
        if ui.is_rect_visible(r) {
            let (re_, nhan_) = (re.hovered() || re.has_focus(), re.is_pointer_button_down_on());
            let (nen, vien, mut chu) = match self.kieu {
                Kieu::Chinh => {
                    let n = if re_ || nhan_ { m.chinh2 } else { m.chinh };
                    (n, n, m.tren)
                }
                Kieu::O(true) => (m.chinh, m.chinh, m.tren),
                Kieu::O(false) => (m.giay, if re_ { m.mo } else { m.ke }, if re_ { m.muc } else { m.mo }),
                Kieu::Vien => (if nhan_ { m.ke2 } else { m.giay }, if re_ { m.mo } else { m.ke }, m.muc),
                Kieu::Tron => (
                    if re_ { m.ke2 } else { Color32::TRANSPARENT },
                    Color32::TRANSPARENT,
                    m.muc,
                ),
                Kieu::LienKet => (Color32::TRANSPARENT, Color32::TRANSPARENT, m.chinh),
                Kieu::Xoa if re_ || nhan_ => (m.nhan, m.nhan, m.giay),
                Kieu::Xoa => (m.giay, m.nhan, m.nhan),
            };
            if self.kieu == Kieu::LienKet && re_ {
                chu = m.chinh2;
            }
            ui.painter().rect(r, 8.0, nen, Stroke::new(1.0, vien), StrokeKind::Inside);
            tieu_diem(ui, &re, r, 8.0);
            let tong = rong_chu + khe;
            let x = if tong > r.width() - le * 2.0 { r.left() + le } else { r.center().x - tong / 2.0 };
            if let Some(n) = self.net {
                let x = if self.chu.is_empty() { r.center().x - net_co / 2.0 } else { x };
                net(ui, n, Rect::from_min_size(Pos2::new(x, r.center().y - net_co / 2.0), Vec2::splat(net_co)), chu);
            }
            if let Some(g) = g {
                ui.painter().galley(Pos2::new(x + khe, r.center().y - g.size().y / 2.0), g, chu);
            }
        }
        if self.chu.is_empty() {
            re.on_hover_text(nhan)
        } else {
            re
        }
    }
}
/// Viền xanh khi đi tới bằng bàn phím
pub fn tieu_diem(ui: &Ui, re: &Response, r: Rect, bo: f32) {
    if re.has_focus() && re.focused_via().is_some_and(|f| f != egui::FocusDirection::None) {
        ui.painter().rect_stroke(r.expand(2.0), bo + 2.0, Stroke::new(3.0, mau(ui).chinh), StrokeKind::Outside);
    }
}
/// Nút có thể đang tắt. Trả về true khi vừa bấm.
pub fn nut(ui: &mut Ui, bat: bool, n: Nut) -> bool {
    ui.add_enabled(bat, n).clicked()
}
/// Các mảnh xếp ngang, hết chỗ thì xuống hàng
pub fn hang<R>(ui: &mut Ui, f: impl FnOnce(&mut Ui) -> R) -> R {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        f(ui)
    })
    .inner
}

/// Hàng nút chọn một, chia đều chiều ngang. Có tên dài thì nút đó rộng hơn, vẫn chật thì chữ nhỏ lại chút.
pub fn chia(ui: &mut Ui, nhan: &str, ds: &[(&str, &str)], chon: &str) -> Option<String> {
    let m = mau(ui);
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 46.0), Sense::hover());
    let mut ra = None;
    let bo = 8.0;
    ui.painter().rect(r, bo, m.giay, Stroke::new(1.0, m.ke), StrokeKind::Inside);
    let n = ds.len().max(1) as f32;
    let do_chu = |co: f32| ds.iter().map(|x| be_chu(ui, x.1, co, Dam::Vua, m.muc, f32::INFINITY, 1).size().x).collect::<Vec<_>>();
    let (mut co, mut chu) = (16.0, do_chu(16.0));
    if chu.iter().sum::<f32>() + 20.0 * n > w {
        (co, chu) = (15.0, do_chu(15.0));
    }
    let deu = chu.iter().all(|c| c + 16.0 <= w / n);
    let le = (w - chu.iter().sum::<f32>()) / n;
    let mut x = r.left();
    ui.push_id(nhan, |ui| {
        for (i, (ma, ten)) in ds.iter().enumerate() {
            let o = Rect::from_min_size(Pos2::new(x, r.top()), vec2(if deu { w / n } else { chu[i] + le }, r.height()));
            x = o.right();
            let re = ui.interact(o, ui.scope_id().with(ma), Sense::click());
            let dang = *ma == chon;
            re.widget_info(|| WidgetInfo::selected(Role::Button, ui.is_enabled(), dang, ten));
            if dang {
                let k = |co: bool| if co { bo as u8 } else { 0 };
                let (a, b) = (k(i == 0), k(i + 1 == ds.len()));
                ui.painter().rect_filled(o, CornerRadius { nw: a, sw: a, ne: b, se: b }, m.chinh);
            } else if i > 0 && ds[i - 1].0 != chon {
                ui.painter().vline(o.left(), o.top() + 1.0..=o.bottom() - 1.0, Stroke::new(1.0, m.ke));
            }
            let mau_ = if dang { m.tren } else if re.hovered() { m.muc } else { m.mo };
            let mut j = job(*ten, co, Dam::Vua, mau_);
            j.wrap.max_width = o.width() - 8.0;
            j.halign = Align::Center;
            // chữ dài thì bẻ hai dòng, dòng khít lại
            j.sections.iter_mut().for_each(|s| s.format.line_height = Some(20.0));
            let g = ui.painter().layout_job(j);
            ui.painter().galley(Pos2::new(o.center().x, o.center().y - g.size().y / 2.0), g, mau_);
            tieu_diem(ui, &re, o, bo);
            if re.clicked() && !dang {
                ra = Some(ma.to_string());
            }
        }
    });
    ra
}

/// Nhóm nút xếp nhiều hàng, chọn một
pub fn chon_nho(ui: &mut Ui, ds: &[(&str, &str)], chon: &str) -> Option<String> {
    hang(ui, |ui| {
        let mut ra = None;
        for (ma, ten) in ds {
            if ui.add(Nut::moi(*ten).o(*ma == chon)).clicked() {
                ra = Some(ma.to_string());
            }
        }
        ra
    })
}

/// Ô chọn có nhãn: bấm thì xổ danh sách
pub fn chon<A: AsRef<str>, B: AsRef<str>>(ui: &mut Ui, nhan: &str, ds: &[(A, B)], gt: &str) -> Option<String> {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        if !nhan.is_empty() {
            phu(ui, nhan);
        }
        chon_tran(ui, nhan, ds, gt)
    })
    .inner
}
fn chon_tran<A: AsRef<str>, B: AsRef<str>>(ui: &mut Ui, nhan: &str, ds: &[(A, B)], gt: &str) -> Option<String> {
    let m = mau(ui);
    let w = ui.available_width();
    let ten = ds.iter().find(|x| x.0.as_ref() == gt).map_or("", |x| x.1.as_ref());
    let (r, re) = ui.allocate_exact_size(vec2(w, 46.0), Sense::click());
    re.widget_info(|| {
        let mut i = WidgetInfo::labeled(Role::ComboBox, ui.is_enabled(), nhan);
        i.current_text_value = Some(ten.into());
        i
    });
    let v = if re.hovered() || re.has_focus() { m.mo } else { m.ke };
    ui.painter().rect(r, 8.0, m.giay, Stroke::new(1.0, v), StrokeKind::Inside);
    tieu_diem(ui, &re, r, 8.0);
    let g = be_chu(ui, ten, 16.0, Dam::Thuong, m.muc, w - 46.0, 1);
    ui.painter().galley(Pos2::new(r.left() + 13.0, r.center().y - g.size().y / 2.0), g, m.muc);
    net(ui, "xuong", Rect::from_center_size(Pos2::new(r.right() - 20.0, r.center().y), Vec2::splat(16.0)), m.mo);
    let khung = Frame::new()
        .fill(m.giay)
        .stroke(Stroke::new(1.0, m.ke))
        .corner_radius(8.0)
        .inner_margin(4.0)
        .shadow(ui.visuals().popup_shadow);
    let vua_mo = !Popup::is_id_open(ui.ctx(), Popup::default_response_id(&re)) || re.clicked();
    Popup::from_toggle_button_response(&re)
        .close_behavior(PopupCloseBehavior::CloseOnClick)
        .width(w.max(170.0) - 10.0)
        .frame(khung)
        .gap(4.0)
        .show(|ui| {
            let mut ra = None;
            ui.spacing_mut().item_spacing.y = 0.0;
            ScrollArea::vertical().max_height(330.0).show(ui, |ui| {
                for (a, b) in ds {
                    let dang = a.as_ref() == gt;
                    let (r, re) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
                    re.widget_info(|| WidgetInfo::selected(Role::ListBoxOption, true, dang, b.as_ref()));
                    if dang && vua_mo {
                        re.scroll_to_me(Some(Align::Center));
                    }
                    if ui.is_rect_visible(r) {
                        let nen = if dang { m.chon } else if re.hovered() || re.has_focus() { m.ke2 } else { m.giay };
                        ui.painter().rect_filled(r, 6.0, nen);
                        let d = if dang { Dam::Vua } else { Dam::Thuong };
                        let g = be_chu(ui, b.as_ref(), 16.0, d, m.muc, r.width() - 20.0, 1);
                        ui.painter().galley(Pos2::new(r.left() + 10.0, r.center().y - g.size().y / 2.0), g, m.muc);
                    }
                    if re.clicked() {
                        ra = Some(a.as_ref().to_string());
                    }
                }
            });
            ra
        })
        .and_then(|r| r.inner)
}
/// Thêm một dòng đầu với mã rỗng
pub fn ds_rong(ten: &str, v: impl IntoIterator<Item = (String, String)>) -> Vec<(String, String)> {
    std::iter::once((String::new(), ten.to_string())).chain(v).collect()
}
/// Hai mảnh đứng cạnh nhau, mỗi mảnh một nửa
pub fn doi<R>(ui: &mut Ui, f: impl FnOnce(&mut Ui, &mut Ui) -> R) -> R {
    ui.spacing_mut().item_spacing.x = 10.0;
    let r = ui.columns(2, |c| {
        let (a, b) = c.split_at_mut(1);
        f(&mut a[0], &mut b[0])
    });
    ui.spacing_mut().item_spacing.x = 8.0;
    r
}

/// Thanh trượt có nhãn và số. Trả về (vừa bắt đầu kéo, giá trị mới).
pub fn truot(
    ui: &mut Ui,
    nhan: &str,
    khoang: std::ops::RangeInclusive<f64>,
    buoc: f64,
    gt: f64,
    hien: impl Fn(f64) -> String,
) -> (bool, Option<f64>) {
    let m = mau(ui);
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 44.0), Sense::hover());
    let trai = if nhan.is_empty() { 0.0 } else { 126.0f32.min(w * 0.36) };
    let g = be_chu(ui, nhan, 16.0, Dam::Thuong, m.muc, trai, 1);
    ui.painter().galley(Pos2::new(r.left(), r.center().y - g.size().y / 2.0), g, m.muc);
    let ray = Rect::from_min_max(Pos2::new(r.left() + trai + 9.0, r.top()), Pos2::new(r.right() - 84.0 - 9.0, r.bottom()));
    let re = ui.interact(ray.expand2(vec2(9.0, 0.0)), ui.scope_id().with(("truot", nhan)), Sense::click_and_drag());
    let (a, b) = (*khoang.start(), *khoang.end());
    let tron = |v: f64| ((v / buoc).round() * buoc).clamp(a, b);
    let mut moi = None;
    if let Some(p) = re.interact_pointer_pos() {
        let v = tron(a + ((p.x - ray.left()) / ray.width()).clamp(0.0, 1.0) as f64 * (b - a));
        if (v - gt).abs() > buoc * 0.1 {
            moi = Some(v);
        }
    }
    let mut phim = false;
    if re.has_focus() {
        let d = ui.input(|i| {
            (i.key_pressed(Key::ArrowRight) as i32 - i.key_pressed(Key::ArrowLeft) as i32) as f64 * buoc
        });
        ui.memory_mut(|x| {
            x.set_focus_lock_filter(re.id, egui::EventFilter { horizontal_arrows: true, ..Default::default() })
        });
        if d != 0.0 && tron(gt + d) != gt {
            moi = Some(tron(gt + d));
            phim = true;
        }
    }
    let v = moi.unwrap_or(gt);
    re.widget_info(|| WidgetInfo::slider(ui.is_enabled(), v, nhan));
    let x = ray.left() + ((v - a) / (b - a)).clamp(0.0, 1.0) as f32 * ray.width();
    let y = r.center().y;
    let thanh = |x0: f32, x1: f32| Rect::from_min_max(Pos2::new(x0, y - 3.0), Pos2::new(x1, y + 3.0));
    ui.painter().rect_filled(thanh(ray.left(), ray.right()), 3.0, m.ke);
    ui.painter().rect_filled(thanh(ray.left(), x), 3.0, m.chinh);
    let to = if re.hovered() || re.dragged() { 9.5 } else { 8.5 };
    ui.painter().circle_filled(Pos2::new(x, y), to, m.chinh);
    tieu_diem(ui, &re, Rect::from_center_size(Pos2::new(x, y), Vec2::splat(18.0)), 9.0);
    let g = be_chu(ui, &hien(v), 15.0, Dam::Thuong, m.mo, 78.0, 1);
    ui.painter().galley(Pos2::new(r.right() - g.size().x, y - g.size().y / 2.0), g, m.mo);
    (re.drag_started() || re.is_pointer_button_down_on() && ui.input(|i| i.pointer.any_pressed()) || phim, moi)
}

/// Ô đánh dấu. Trả về giá trị mới khi vừa đổi.
pub fn tick(ui: &mut Ui, nhan: &str, gt: bool) -> Option<bool> {
    let m = mau(ui);
    let w = ui.available_width();
    let g = {
        let mut j = job(nhan, 16.0, Dam::Thuong, m.muc);
        j.wrap.max_width = w - 30.0;
        ui.painter().layout_job(j)
    };
    let (r, re) = ui.allocate_exact_size(vec2(30.0 + g.size().x, g.size().y.max(28.0) + 10.0), Sense::click());
    re.widget_info(|| WidgetInfo::selected(Role::CheckBox, ui.is_enabled(), gt, nhan));
    let o = Rect::from_min_size(Pos2::new(r.left(), r.center().y - 10.0), Vec2::splat(20.0));
    if gt {
        ui.painter().rect_filled(o, 4.0, m.chinh);
        net(ui, "xong", o.shrink(2.0), m.tren);
    } else {
        let v = if re.hovered() { m.muc } else { m.mo };
        ui.painter().rect(o, 4.0, m.giay, Stroke::new(1.5, v), StrokeKind::Inside);
    }
    tieu_diem(ui, &re, o, 4.0);
    ui.painter().galley(Pos2::new(r.left() + 30.0, r.center().y - g.size().y / 2.0), g, m.muc);
    re.clicked().then_some(!gt)
}

// ---------- ô gõ chữ ----------
pub struct OChu<'a> {
    nhan: &'a str,
    goi_y: &'a str,
    dong: usize,
    co: f32,
    dam: bool,
    kin: bool,
    tran: bool,
    khong_vien: bool,
    cao: Option<f32>,
    rong: Option<f32>,
}
/// Người dùng vừa làm gì với ô chữ
pub struct KqChu {
    pub vao: bool,
    pub doi: bool,
    /// vừa nhấn Enter trong ô một dòng
    pub enter: bool,
    pub re: Response,
}
impl<'a> OChu<'a> {
    pub fn moi(nhan: &'a str) -> OChu<'a> {
        OChu { nhan, goi_y: "", dong: 1, co: 16.0, dam: false, kin: false, tran: false, khong_vien: false, cao: None, rong: None }
    }
    pub fn goi_y(mut self, t: &'a str) -> Self {
        self.goi_y = t;
        self
    }
    pub fn dong(mut self, n: usize) -> Self {
        self.dong = n;
        self
    }
    /// Che chữ, dùng cho khoá
    pub fn kin(mut self) -> Self {
        self.kin = true;
        self
    }
    /// Không viền tới khi rê chuột vào, dùng cho tên video
    pub fn tran(mut self) -> Self {
        (self.tran, self.dam) = (true, true);
        self
    }
    /// Nằm sẵn trong một khung khác nên không vẽ viền riêng
    pub fn khong_vien(mut self) -> Self {
        self.khong_vien = true;
        self
    }
    /// Cao tối đa bấy nhiêu, dài hơn thì cuộn ở trong
    pub fn cao(mut self, h: f32) -> Self {
        self.cao = Some(h);
        self
    }
    pub fn rong(mut self, w: f32) -> Self {
        self.rong = Some(w);
        self
    }
    pub fn ve(self, ui: &mut Ui, id: Id, t: &mut String) -> KqChu {
        let m = mau(ui);
        let w = self.rong.unwrap_or(ui.available_width());
        let f = phong(self.co, if self.dam { Dam::Vua } else { Dam::Thuong });
        let dang = ui.memory(|x| x.has_focus(id));
        // viền của lần vẽ trước cho biết đang rê chuột vào hay không
        let re_ = ui.ctx().read_response(id).is_some_and(|r| r.hovered());
        let v = if self.khong_vien {
            Stroke::NONE
        } else if dang {
            Stroke::new(2.0, m.chinh)
        } else if re_ {
            Stroke::new(1.0, m.mo)
        } else if self.tran {
            Stroke::NONE
        } else {
            Stroke::new(1.0, m.ke)
        };
        let nen = if self.tran && !dang { Color32::TRANSPARENT } else { m.giay };
        let khung = Frame::new().fill(nen).corner_radius(8.0).inner_margin(Margin::symmetric(13, 10));
        let dong = self.dong;
        let lh = kho_chu(self.co);
        let mut trai = |ui: &Ui, s: &dyn egui::TextBuffer, rong: f32| {
            let mut j = LayoutJob::default();
            let mut d = TextFormat { font_id: f.clone(), color: m.muc, ..Default::default() };
            if dong > 1 {
                d.line_height = Some(lh);
            }
            j.append(s.as_str(), 0.0, d);
            j.wrap.max_width = if dong > 1 { rong } else { f32::INFINITY };
            ui.painter().layout_job(j)
        };
        let goi_y = RichText::new(self.goi_y).color(m.mo).font(phong(self.co, Dam::Thuong));
        let mut e = if dong > 1 { TextEdit::multiline(t) } else { TextEdit::singleline(t) };
        e = e
            .id(id)
            .hint_text(goi_y)
            .desired_width(w)
            .frame(khung);
        if dong > 1 {
            e = e.desired_rows(dong).min_size(vec2(w, lh * dong as f32 + 20.0)).layouter(&mut trai);
        } else {
            e = e.font(phong(self.co, if self.dam { Dam::Vua } else { Dam::Thuong })).min_size(vec2(w, 46.0));
            e = e.align(Align2::LEFT_CENTER).password(self.kin);
        }
        let o = match self.cao {
            Some(h) => {
                let b = Rect::from_min_size(ui.cursor().min, vec2(w, h));
                ui.allocate_ui(b.size(), |ui| {
                    ScrollArea::vertical().id_salt(id).max_height(h).min_scrolled_height(h).show(ui, |ui| e.show(ui)).inner
                })
                .inner
            }
            None => e.show(ui),
        };
        let re = o.response.response.clone();
        re.clone().accessible_name(self.nhan);
        ui.painter().rect_stroke(re.rect, 8.0, v, StrokeKind::Inside);
        let enter = dong == 1 && re.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        KqChu { vao: re.gained_focus(), doi: re.changed(), enter, re }
    }
}
/// Ô chữ một dòng có nhãn ở trên
pub fn o_dong(ui: &mut Ui, nhan: &str, muoi: impl std::hash::Hash + std::fmt::Debug, t: &mut String) -> KqChu {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        phu(ui, nhan);
        let id = ui.scope_id().with(("o", nhan, format!("{muoi:?}")));
        OChu::moi(nhan).ve(ui, id, t)
    })
    .inner
}

// ---------- khung và tiến độ ----------
pub fn khung(m: &Mau) -> Frame {
    Frame::new().stroke(Stroke::new(1.0, m.ke)).corner_radius(8.0).inner_margin(14.0)
}
/// Ngăn gấp mở có viền. `phu_` là dòng nhỏ bên phải.
pub fn gap(ui: &mut Ui, ma: &str, ten: &str, phu_: &str, mo_san: bool, f: impl FnOnce(&mut Ui)) {
    let m = mau(ui);
    let id = ui.scope_id().with(("gap", ma));
    let mut mo = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(mo_san);
    Frame::new().stroke(Stroke::new(1.0, m.ke)).corner_radius(8.0).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let (r, re) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::click());
        re.widget_info(|| WidgetInfo::selected(Role::Button, true, mo, ten));
        if re.clicked() {
            mo = !mo;
            ui.data_mut(|d| d.insert_temp(id, mo));
        }
        tieu_diem(ui, &re, r.shrink(2.0), 6.0);
        let g = be_chu(ui, ten, 16.0, Dam::Vua, m.muc, r.width() - 50.0, 1);
        let x = r.left() + 14.0 + g.size().x + 12.0;
        ui.painter().galley(Pos2::new(r.left() + 14.0, r.center().y - g.size().y / 2.0), g, m.muc);
        let n = if mo { "len" } else { "xuong" };
        net(ui, n, Rect::from_center_size(Pos2::new(r.right() - 22.0, r.center().y), Vec2::splat(16.0)), m.mo);
        let g = be_chu(ui, phu_, 15.0, Dam::Thuong, m.mo, (r.right() - 38.0 - x).max(10.0), 1);
        ui.painter().galley(Pos2::new(r.right() - 38.0 - g.size().x, r.center().y - g.size().y / 2.0), g, m.mo);
        if mo {
            Frame::new().inner_margin(Margin { left: 14, right: 14, top: 2, bottom: 16 }).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                ui.push_id(ma, |ui| f(ui));
            });
        }
    });
}
/// Dòng bấm để mở thêm, không có khung
pub fn them_dd(ui: &mut Ui, ma: &str, ten: &str, mo_san: bool, f: impl FnOnce(&mut Ui)) {
    let m = mau(ui);
    let id = ui.scope_id().with(("them", ma));
    let mut mo = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(mo_san);
    let g = be_chu(ui, ten, 15.0, Dam::Vua, m.chinh, ui.available_width() - 24.0, 1);
    let (r, re) = ui.allocate_exact_size(vec2(g.size().x + 24.0, 36.0), Sense::click());
    re.widget_info(|| WidgetInfo::selected(Role::Button, true, mo, ten));
    let n = if mo { "len" } else { "xuong" };
    net(ui, n, Rect::from_center_size(Pos2::new(r.left() + 8.0, r.center().y), Vec2::splat(15.0)), m.chinh);
    ui.painter().galley(Pos2::new(r.left() + 24.0, r.center().y - g.size().y / 2.0), g, m.chinh);
    tieu_diem(ui, &re, r, 6.0);
    if re.clicked() {
        mo = !mo;
        ui.data_mut(|d| d.insert_temp(id, mo));
    }
    if mo {
        ui.push_id(ma, |ui| f(ui));
    }
}
/// Vòng quay báo đang làm
pub fn quay(ui: &mut Ui, co: f32) {
    let (r, _) = ui.allocate_exact_size(Vec2::splat(co), Sense::hover());
    ve_quay(ui, r.center(), co / 2.0 - 1.0, mau(ui).chinh);
}
pub fn ve_quay(ui: &Ui, t: Pos2, r: f32, mau: Color32) {
    let a = ui.input(|i| i.time) as f32 * std::f32::consts::TAU;
    let d: Vec<Pos2> = (0..=20).map(|i| t + r * Vec2::angled(a + i as f32 / 20.0 * 4.6)).collect();
    ui.painter().line(d, Stroke::new(2.0, mau));
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
}
/// Thanh tiến độ; số âm là chưa biết còn bao lâu
pub fn tien(ui: &mut Ui, p: f64) {
    let w = ui.available_width().max(60.0);
    let (r, re) = ui.allocate_exact_size(vec2(w, 8.0), Sense::hover());
    re.widget_info(|| {
        let mut i = WidgetInfo::new(Role::ProgressIndicator);
        i.value = Some(p.max(0.0));
        i
    });
    let m = mau(ui);
    ui.painter().rect_filled(r, 4.0, m.ke);
    if p >= 0.0 {
        let x = r.width() * p.min(1.0) as f32;
        ui.painter().rect_filled(Rect::from_min_size(r.min, vec2(x, r.height())), 4.0, m.chinh);
    } else {
        let t = ui.input(|i| i.time) as f32;
        let x = (t * 0.6).fract() * 1.35 - 0.35;
        let a = Rect::from_min_size(r.min + vec2(x * r.width(), 0.0), vec2(0.35 * r.width(), r.height()));
        ui.painter().rect_filled(a.intersect(r), 4.0, m.chinh);
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
    }
}
/// Vòng quay kèm một câu
pub fn dang_lam(ui: &mut Ui, t: impl Into<String>) {
    ui.horizontal(|ui| {
        quay(ui, 18.0);
        phu(ui, t);
    });
}
/// Ô hiện một thư mục kèm nút để đổi, bấm vào ô cũng là đổi. Trả về true khi người dùng muốn chọn chỗ khác.
/// `nhan` nói thư mục này để làm gì, dành cho trình đọc màn hình.
pub fn chon_duong(ui: &mut Ui, nhan: &str, p: &Path, ten_nut: &str, bat: bool) -> bool {
    const NUT: f32 = 166.0;
    ui.horizontal(|ui| {
        let w = ui.available_width() - NUT - ui.spacing().item_spacing.x;
        let bam = o_duong(ui, nhan, p, w);
        (nut(ui, bat, Nut::moi(ten_nut).rong(NUT)) || bam) && bat
    })
    .inner
}
/// Đường dẫn dài thì bớt khúc giữa, vẫn thấy ổ đĩa và thư mục cuối
fn o_duong(ui: &mut Ui, nhan: &str, p: &Path, w: f32) -> bool {
    let k = mau(ui);
    let day = p.display().to_string();
    let (r, re) = ui.allocate_exact_size(vec2(w, 44.0), Sense::click());
    re.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), format!("{nhan} {day}")));
    ui.painter().rect(r, 8.0, k.giay, Stroke::new(1.0, if re.hovered() { k.mo } else { k.ke }), StrokeKind::Inside);
    tieu_diem(ui, &re, r, 8.0);
    let khuc: Vec<&str> = day.split(['\\', '/']).collect();
    let s = std::path::MAIN_SEPARATOR;
    let rut = (2..khuc.len()).map(|i| format!("{}{s}…{s}{}", khuc[0], khuc[i..].join(std::path::MAIN_SEPARATOR_STR)));
    let g = std::iter::once(day.clone())
        .chain(rut)
        .map(|t| be_chu(ui, &t, 15.0, Dam::Thuong, k.muc, f32::INFINITY, 1))
        .find(|g| g.size().x <= w - 26.0)
        .unwrap_or_else(|| be_chu(ui, &day, 15.0, Dam::Thuong, k.muc, w - 26.0, 1));
    ui.painter().galley(Pos2::new(r.left() + 13.0, r.center().y - g.size().y / 2.0), g, k.muc);
    re.on_hover_text(day).on_hover_cursor(CursorIcon::PointingHand).clicked()
}
/// Dòng có dấu tích xanh ở đầu
pub fn da_xong(ui: &mut Ui, t: &str, co: f32) {
    ui.horizontal_top(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(18.0, kho_chu(co)), Sense::hover());
        net(ui, "xong", Rect::from_center_size(r.center(), Vec2::splat(18.0)), mau(ui).chinh);
        let m = mau(ui).muc;
        ui.add(Label::new(job(t, co, Dam::Thuong, m)).wrap());
    });
}
/// Lưới các ô rộng bằng nhau, ít nhất `rong` điểm mỗi ô; mỗi hàng cao bằng ô cao nhất
pub fn luoi<'a, T>(ui: &mut Ui, ds: &'a [T], rong: f32, khe: Vec2, mut f: impl FnMut(&mut Ui, usize, &'a T)) {
    let w = ui.available_width();
    let cot = (((w + khe.x) / (rong + khe.x)).floor() as usize).max(1);
    let o = (w - khe.x * (cot - 1) as f32) / cot as f32;
    let goc = ui.scope_id().with("luoi");
    for (h, dong) in ds.chunks(cot).enumerate() {
        let dau = ui.cursor().min;
        // hàng ở ngoài tầm nhìn thì chỉ chừa đúng chỗ như lần trước
        let nho = goc.with((h, cot, ds.len()));
        let cao_cu = ui.data(|d| d.get_temp::<f32>(nho));
        if let Some(c) = cao_cu {
            let r = Rect::from_min_size(dau, vec2(w, c));
            if !ui.is_rect_visible(r.expand(400.0)) {
                ui.allocate_rect(r, Sense::hover());
                cach(ui, khe.y);
                continue;
            }
        }
        let mut cao = 0.0f32;
        for (i, x) in dong.iter().enumerate() {
            let r = Rect::from_min_size(dau + vec2((o + khe.x) * i as f32, 0.0), vec2(o, f32::INFINITY));
            let k = h * cot + i;
            let b = UiBuilder::new().id_salt((goc, k)).max_rect(r).layout(Layout::top_down(Align::Min));
            let mut con = ui.new_child(b);
            con.set_width(o);
            f(&mut con, k, x);
            cao = cao.max(con.min_rect().height());
        }
        ui.data_mut(|d| d.insert_temp(nho, cao));
        ui.allocate_rect(Rect::from_min_size(dau, vec2(w, cao)), Sense::hover());
        cach(ui, khe.y);
    }
}
/// Ô vuông bấm được có một hình của kho ở trong
pub fn o_hinh(ui: &mut Ui, ma: &str, co: f32, nhan: &str) -> Response {
    let m = mau(ui);
    let (r, re) = ui.allocate_exact_size(Vec2::splat(co), Sense::click());
    re.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), nhan));
    if ui.is_rect_visible(r) {
        let (nen, v) = if re.hovered() { (m.chon, m.chinh) } else { (m.giay, m.ke) };
        ui.painter().rect(r, 8.0, nen, Stroke::new(1.0, v), StrokeKind::Inside);
        let o = r.shrink((co * 0.09).max(4.0));
        if let Some(t) = hinh_nho(ui, ma, o.width()) {
            ui.painter().image(t, o, UV, Color32::WHITE);
        }
        tieu_diem(ui, &re, r, 8.0);
    }
    re
}
/// Ảnh nhỏ có nút bỏ ở góc. Trả về true khi bấm bỏ.
pub fn anh_bo(ui: &mut Ui, tex: Option<(TextureId, Vec2)>, co: f32, nhan: &str) -> bool {
    let m = mau(ui);
    let (r, _) = ui.allocate_exact_size(vec2(co + 10.0, co + 10.0), Sense::hover());
    let o = Rect::from_min_size(r.min + vec2(0.0, 10.0), Vec2::splat(co));
    ui.painter().rect(o, 6.0, m.ke2, Stroke::new(1.0, m.ke), StrokeKind::Outside);
    if let Some((t, c)) = tex {
        dan(ui, t, uv_day(c, o.size()), o, 6);
    }
    let n = Rect::from_center_size(o.right_top(), Vec2::splat(26.0));
    let re = ui.interact(n, ui.scope_id().with(("bo", nhan)), Sense::click());
    re.widget_info(|| WidgetInfo::labeled(Role::Button, true, nhan));
    let v = if re.hovered() { m.mo } else { m.ke };
    ui.painter().circle(n.center(), 13.0, m.giay, Stroke::new(1.0, v));
    net(ui, "dong", n.shrink(6.0), m.muc);
    re.on_hover_text(nhan).clicked()
}
/// Ô màu: bấm thì mở bảng màu
pub fn o_mau(ui: &mut Ui, nhan: &str, gt: &str) -> Option<String> {
    const BANG: [&str; 40] = [
        "#ffffff", "#d9d9d6", "#a8a8a3", "#6f716d", "#3c3f3d", "#17201c", "#ffe2c9", "#f6cfa8", "#e0a87a", "#b97a50",
        "#8a5535", "#5a3522", "#d84a3a", "#a12a22", "#f08a7b", "#f4b6c2", "#e2719a", "#b23a72", "#f29130", "#c7651a",
        "#f7c948", "#d9a514", "#fff0a8", "#8bbf4d", "#4c8f3c", "#0e6a4c", "#7fcfae", "#2fa6a0", "#3f7fd0", "#24528f",
        "#8fc1ee", "#1f2f5c", "#7c5cc4", "#51348f", "#c3aef0", "#3a2a26", "#6b4a3a", "#a47551", "#c9b18f", "#f1e6d2",
    ];
    let m = mau(ui);
    let mau_cua = |t: &str| Color32::from_hex(t).unwrap_or(m.ke2);
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        let (r, re) = ui.allocate_exact_size(vec2(56.0, 44.0), Sense::click());
        let ten = format!("Màu {}", nhan.to_lowercase());
        re.widget_info(|| WidgetInfo::labeled(Role::ColorWell, ui.is_enabled(), &ten));
        let v = if re.hovered() { m.mo } else { m.ke };
        ui.painter().rect(r, 8.0, m.giay, Stroke::new(1.0, v), StrokeKind::Inside);
        ui.painter().rect(r.shrink(5.0), 4.0, mau_cua(gt), Stroke::new(1.0, m.ke), StrokeKind::Inside);
        tieu_diem(ui, &re, r, 8.0);
        let g = be_chu(ui, nhan, 15.0, Dam::Thuong, m.mo, 56.0, 1);
        let (o, _) = ui.allocate_exact_size(vec2(56.0, 22.0), Sense::hover());
        ui.painter().galley(Pos2::new(o.center().x - g.size().x / 2.0, o.top()), g, m.mo);
        Popup::from_toggle_button_response(&re)
            .close_behavior(PopupCloseBehavior::CloseOnClick)
            .frame(khung(m).fill(m.giay).inner_margin(10.0).shadow(ui.visuals().popup_shadow))
            .show(|ui| {
                let mut ra = None;
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                for h in BANG.chunks(8) {
                    ui.horizontal(|ui| {
                        for x in h {
                            let (r, re) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
                            re.widget_info(|| WidgetInfo::selected(Role::Button, true, *x == gt, x));
                            ui.painter().rect(r, 6.0, mau_cua(x), Stroke::new(1.0, m.ke), StrokeKind::Inside);
                            if re.hovered() || x.eq_ignore_ascii_case(gt) {
                                let s = Stroke::new(2.0, m.chinh);
                                ui.painter().rect_stroke(r.expand(2.0), 8.0, s, StrokeKind::Outside);
                            }
                            if re.clicked() {
                                ra = Some(x.to_string());
                            }
                        }
                    });
                }
                ra
            })
            .and_then(|r| r.inner)
    })
    .inner
}
/// Nhắc khi chưa có AI
pub fn nhac_ai(ui: &mut Ui, viec: &str, them: &str) {
    if crate::ai::co_ai() == crate::ai::CoAi::Khong {
        phu(ui, format!("{viec} {}. {them}", crate::ai::can_gi()));
        if ui.add(Nut::moi("Tìm AI").nho().voi("ai")).clicked() {
            crate::may::m().s.hop.set(crate::may::Hop::NoiAi);
        }
    }
}
/// Chữ canh giữa trong bề ngang đang có
pub fn giua(ui: &mut Ui, t: &str) {
    let m = mau(ui).mo;
    let mut j = job(t, 15.0, Dam::Thuong, m);
    j.halign = Align::Center;
    j.wrap.max_width = ui.available_width();
    let g = ui.painter().layout_job(j);
    let (r, re) = ui.allocate_exact_size(vec2(ui.available_width(), g.size().y), Sense::hover());
    re.widget_info(|| WidgetInfo::labeled(Role::Label, true, t));
    ui.painter().galley(r.center_top(), g, m);
}
/// Chữ đặt giữa một khung
pub fn chu_giua(ui: &Ui, r: Rect, t: &str, f: FontId, mau: Color32) {
    ui.painter().text(r.center(), Align2::CENTER_CENTER, t, f, mau);
}
