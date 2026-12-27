//! Cửa sổ của bộ cài và cửa sổ gỡ app. Cả hai nằm trong chính tệp chạy của app nên không cần phần mềm nào khác.
use super::chung::*;
use crate::{
    cai::{self, BoCai, DangCo},
    goi, he,
};
use eframe::egui::{self, vec2, Margin, Rect, ScrollArea, Sense, Stroke, Ui, UiBuilder, ViewportCommand};
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering::*},
        mpsc, Arc,
    },
    time::{Duration, Instant},
};

enum Buoc {
    Hoi,
    Dang,
    Xong(Instant),
    Hong(String),
}
/// Một việc chạy ngầm, báo tiến độ từ 0 tới 1
struct Viec<T> {
    nhan: mpsc::Receiver<Result<T, String>>,
    tien: Arc<AtomicU32>,
    dung: Arc<AtomicBool>,
}
impl<T: Send + 'static> Viec<T> {
    fn moi(
        ctx: &egui::Context,
        f: impl FnOnce(&mut dyn FnMut(f32) -> bool) -> Result<T, String> + Send + 'static,
    ) -> Viec<T> {
        let (g, nhan) = mpsc::channel();
        let (tien, dung) = (Arc::new(AtomicU32::new(0)), Arc::new(AtomicBool::new(false)));
        let (t, d, c) = (tien.clone(), dung.clone(), ctx.clone());
        std::thread::spawn(move || {
            let r = f(&mut |x| {
                t.store((x * 1000.0) as u32, Relaxed);
                !d.load(Relaxed)
            });
            let _ = g.send(r);
            c.request_repaint();
        });
        Viec { nhan, tien, dung }
    }
}
/// Dung lượng cho người đọc: «12 MB», «2,6 GB»
pub fn co(n: u64) -> String {
    let mb = n as f64 / 1e6;
    match mb {
        x if x >= 1000.0 => format!("{} GB", so_viet(x / 1000.0, 1)),
        x if x >= 10.0 => format!("{} MB", so_viet(x, 0)),
        x if x >= 0.1 => format!("{} MB", so_viet(x, 1)),
        _ => "dưới 0,1 MB".into(),
    }
}
/// Khung chung của hai cửa sổ: phần thân cuộn được, hàng nút nằm ở đáy
fn khung_nho(ui: &mut Ui, than: impl FnOnce(&mut Ui), chan: impl FnOnce(&mut Ui)) {
    let (r, k) = (ui.max_rect(), mau(ui));
    ui.painter().rect_filled(r, 0.0, k.giay);
    let y = r.bottom() - 84.0;
    ui.painter().hline(r.x_range(), y, Stroke::new(1.0, k.ke));
    ui.scope_builder(UiBuilder::new().max_rect(Rect::from_min_max(r.min, egui::pos2(r.right(), y))), |ui| {
        ScrollArea::vertical().auto_shrink([false, false]).content_margin(Margin::symmetric(30, 26)).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            than(ui)
        });
    });
    let c = Rect::from_min_max(egui::pos2(r.left() + 30.0, y + 18.0), r.max - vec2(30.0, 0.0));
    ui.scope_builder(UiBuilder::new().max_rect(c), |ui| ui.horizontal(chan));
}
/// Tên app cỡ lớn, kèm biểu tượng
fn dau(ui: &mut Ui, ten: &str) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(52.0, 52.0), Sense::hover());
        if let Some(t) = bieu_tuong(ui) {
            dan(ui, t, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), r, 0);
        }
        ui.add_space(6.0);
        tua(ui, ten, 26.0);
    });
    cach(ui, 10.0);
}
fn bieu_tuong(ui: &Ui) -> Option<egui::TextureId> {
    let id = egui::Id::unique("bieu_tuong");
    if let Some(t) = ui.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return Some(t.id());
    }
    let a = image::load_from_memory(include_bytes!("../../../app/bieu_tuong.png")).ok()?.into_rgba8();
    let c = egui::ColorImage::from_rgba_unmultiplied([a.width() as usize, a.height() as usize], a.as_raw());
    let t = ui.ctx().load_texture("bieu_tuong", c, egui::TextureOptions::LINEAR);
    ui.data_mut(|d| d.insert_temp(id, t.clone()));
    Some(t.id())
}

// ---------- cài ----------
pub struct CuaCai {
    bo: Arc<BoCai>,
    app: PathBuf,
    du_lieu: PathBuf,
    /// bản đang có trên máy
    cu: Option<String>,
    ngoai_man: bool,
    buoc: Buoc,
    viec: Option<Viec<bool>>,
}
impl CuaCai {
    pub fn moi(c: &egui::Context, bo: BoCai, app: PathBuf, du_lieu: PathBuf) -> CuaCai {
        dat_dang(c);
        let cu = cai::ban_da_cai(&app);
        CuaCai { bo: Arc::new(bo), app, du_lieu, cu, ngoai_man: true, buoc: Buoc::Hoi, viec: None }
    }
    fn bat_dau(&mut self, ctx: &egui::Context) {
        let (bo, app, dl, ngoai) = (self.bo.clone(), self.app.clone(), self.du_lieu.clone(), self.ngoai_man);
        self.buoc = Buoc::Dang;
        self.viec = Some(Viec::moi(ctx, move |tien| {
            if he::dang_mo(&dl) && !he::dong_app(&dl) {
                return Err(format!("{} đang mở. Đóng app rồi bấm Cài lần nữa", crate::TEN));
            }
            bo.cai(&app, ngoai, tien)
        }));
    }
}
impl eframe::App for CuaCai {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if let Some(r) = self.viec.as_ref().and_then(|v| v.nhan.try_recv().ok()) {
            self.viec = None;
            self.buoc = match r {
                Ok(true) => {
                    // cài xong thì mở app luôn, khỏi phải đi tìm
                    if he::chay(&self.app.join(goi::EXE), &[]) {
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                    }
                    Buoc::Xong(Instant::now())
                }
                Ok(false) => Buoc::Hoi,
                Err(e) => Buoc::Hong(e),
            };
        }
        let ban = self.bo.goi.ban.clone();
        let tien_ = self.viec.as_ref().map_or(0.0, |v| v.tien.load(Relaxed) as f64 / 1000.0);
        let mut bam = false;
        let mut thoi = false;
        khung_nho(
            ui,
            |ui| {
                dau(ui, crate::TEN);
                chu(ui, "App làm video từ một câu: tự viết kịch bản, vẽ hình, đọc giọng rồi dựng thành phim.");
                cach(ui, 10.0);
                match &self.buoc {
                    Buoc::Hoi | Buoc::Hong(_) => {
                        if let Some(x) = tick(ui, "Đặt biểu tượng ngoài màn hình chính", self.ngoai_man) {
                            self.ngoai_man = x;
                        }
                        cach(ui, 4.0);
                        phu(ui, format!("Bản {ban}, cần {} trống. Không cần quyền quản trị.", co(self.bo.nang)));
                        phu(ui, format!("App sẽ nằm ở {}", self.app.display()));
                        match &self.cu {
                            Some(c) if goi::moi_hon(c, &ban) => {
                                phu(ui, format!("Máy đang có bản {c}, mới hơn bản này."));
                            }
                            Some(c) => {
                                phu(ui, format!("Máy đang có bản {c}. Video và cài đặt của bạn vẫn giữ nguyên."));
                            }
                            None => {}
                        }
                        if let Buoc::Hong(e) = &self.buoc {
                            cach(ui, 6.0);
                            chu_loi(ui, e.clone());
                        }
                    }
                    Buoc::Dang => {
                        dam(ui, format!("Đang cài, {}%", so_viet(tien_ * 100.0, 0)));
                        tien(ui, tien_);
                    }
                    Buoc::Xong(_) => da_xong(ui, "Cài xong. Mở app ở menu Start hoặc ngoài màn hình chính.", 17.0),
                }
            },
            |ui| match self.buoc {
                Buoc::Hoi | Buoc::Hong(_) => {
                    bam = nut(ui, true, Nut::moi("Cài đặt").chinh().rong(150.0));
                    thoi = nut(ui, true, Nut::moi("Thôi"));
                }
                Buoc::Dang => {
                    if nut(ui, true, Nut::moi("Dừng")) {
                        if let Some(v) = &self.viec {
                            v.dung.store(true, Relaxed);
                        }
                    }
                }
                Buoc::Xong(_) => thoi = nut(ui, true, Nut::moi("Đóng").chinh().rong(150.0)),
            },
        );
        if bam {
            self.bat_dau(&ctx);
        }
        if thoi {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        if self.viec.is_some() {
            ctx.request_repaint_after(Duration::from_millis(60));
        }
    }
}

// ---------- gỡ ----------
/// Kể những thứ sẽ bị xoá, mỗi thứ một dòng
pub fn ke_du_lieu(ui: &mut Ui, c: &DangCo, ca_app: bool) {
    let k = mau(ui);
    let mut ds: Vec<(String, String)> = vec![];
    if ca_app {
        ds.push(("App, hình, nhạc và giọng đọc".into(), co(c.app)));
    }
    if c.du_an > 0 {
        ds.push((format!("{} video đang lưu trong mục Video của tôi", c.du_an), String::new()));
    }
    if c.co_khoa {
        ds.push(("Khoá AI đã nối".into(), String::new()));
    }
    if c.ai > 0 {
        ds.push(("AI trong máy".into(), co(c.ai)));
    }
    ds.push(("Cài đặt, ảnh và giọng bạn đã đưa vào app".into(), co(c.khac)));
    for (ten, nang) in ds {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
        let g = be_chu(ui, &ten, 16.0, Dam::Thuong, k.muc, r.width() - 110.0, 1);
        ui.painter().galley(egui::pos2(r.left(), r.center().y - g.size().y / 2.0), g, k.muc);
        let g = be_chu(ui, &nang, 15.0, Dam::Thuong, k.mo, 110.0, 1);
        ui.painter().galley(egui::pos2(r.right() - g.size().x, r.center().y - g.size().y / 2.0), g, k.mo);
        ui.painter().hline(r.x_range(), r.bottom(), Stroke::new(1.0, k.ke2));
        ui.add_space(-ui.spacing().item_spacing.y);
    }
    ui.add_space(ui.spacing().item_spacing.y);
}
pub struct CuaGo {
    app: PathBuf,
    du_lieu: PathBuf,
    phim: PathBuf,
    co: DangCo,
    ca_phim: bool,
    buoc: Buoc,
    viec: Option<Viec<Option<PathBuf>>>,
    /// tệp chạy đã dời sang chỗ tạm, phải dọn sau khi cửa sổ này đóng
    con_lai: Arc<std::sync::Mutex<Option<PathBuf>>>,
}
impl CuaGo {
    pub fn moi(
        c: &egui::Context,
        app: PathBuf,
        du_lieu: PathBuf,
        phim: PathBuf,
        con_lai: Arc<std::sync::Mutex<Option<PathBuf>>>,
    ) -> CuaGo {
        dat_dang(c);
        let co = cai::dang_co(&app, &du_lieu, &phim);
        CuaGo { app, du_lieu, phim, co, ca_phim: false, buoc: Buoc::Hoi, viec: None, con_lai }
    }
}
impl eframe::App for CuaGo {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if let Some(r) = self.viec.as_ref().and_then(|v| v.nhan.try_recv().ok()) {
            self.viec = None;
            self.buoc = match r {
                Ok(t) => {
                    *crate::hang::khoa_an_toan(&self.con_lai) = t;
                    Buoc::Xong(Instant::now())
                }
                Err(e) => Buoc::Hong(e),
            };
        }
        let (mut bam, mut thoi) = (false, false);
        khung_nho(
            ui,
            |ui| {
                dau(ui, "Gỡ Xưởng video");
                match &self.buoc {
                    Buoc::Hoi | Buoc::Hong(_) => {
                        chu(ui, "Gỡ xong thì máy không còn gì của app. Những thứ này sẽ bị xoá hẳn:");
                        ke_du_lieu(ui, &self.co, true);
                        if self.co.phim > 0 {
                            cach(ui, 6.0);
                            let t = format!("Xoá luôn {} tệp đã xuất, {}", self.co.phim, co(self.co.phim_nang));
                            if let Some(x) = tick(ui, &t, self.ca_phim) {
                                self.ca_phim = x;
                            }
                            phu(ui, format!("Không chọn thì chúng vẫn nằm ở {}", self.phim.display()));
                        }
                        if let Buoc::Hong(e) = &self.buoc {
                            cach(ui, 6.0);
                            chu_loi(ui, e.clone());
                        }
                    }
                    Buoc::Dang => dang_lam(ui, "Đang gỡ…"),
                    Buoc::Xong(_) => da_xong(ui, "Đã gỡ xong, dữ liệu của app cũng xoá hết rồi.", 17.0),
                }
            },
            |ui| match self.buoc {
                Buoc::Hoi | Buoc::Hong(_) => {
                    bam = nut(ui, true, Nut::moi("Gỡ và xoá hết").xoa());
                    thoi = nut(ui, true, Nut::moi("Thôi"));
                }
                Buoc::Dang => {}
                Buoc::Xong(_) => thoi = nut(ui, true, Nut::moi("Đóng").chinh().rong(150.0)),
            },
        );
        if bam {
            let (app, dl, phim) = (self.app.clone(), self.du_lieu.clone(), self.ca_phim.then(|| self.phim.clone()));
            self.buoc = Buoc::Dang;
            self.viec = Some(Viec::moi(&ctx, move |_| {
                if he::dang_mo(&dl) && !he::dong_app(&dl) {
                    return Err(format!("{} đang mở. Đóng app rồi bấm Gỡ lần nữa", crate::TEN));
                }
                cai::go(&app, &dl, phim.as_deref())
            }));
        }
        if matches!(self.buoc, Buoc::Xong(l) if l.elapsed() > Duration::from_secs(6)) {
            thoi = true;
        }
        if thoi {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        if !matches!(self.buoc, Buoc::Hoi | Buoc::Hong(_)) {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }
}
