//! Ngăn "Nhân vật": nhờ AI tạo mới, vẽ lại từ ảnh, chỉnh tay, cất để dùng lại.
use super::{chung::*, kho};
use crate::{
    ai, du_lieu as dl,
    may::{anh_mau, m},
    nen::*,
    nhap::{self, Loai},
};
use eframe::egui::{
    accesskit::Role, vec2, Frame, Id, Pos2, Rect, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui, Vec2,
    WidgetInfo,
};
use loi::{
    canh::*,
    nguoi::{NhanVat, TEN_AO, TEN_KINH, TEN_MU, TEN_TOC},
};
use std::{cell::RefCell, collections::HashMap, path::PathBuf};

/// Việc tạo nhân vật đang dở; giữ ngoài ngăn để chuyển ngăn không mất
#[derive(Clone, Default, PartialEq)]
pub struct NvMoi {
    pub ta: String,
    pub anh: String,
    pub dang: bool,
    pub kq: Option<NhanVat>,
    pub loi: String,
}
/// Một khung xem trước: hình đang hiện và hình đang cần
#[derive(Default)]
struct Khung {
    co: u32,
    can: u32,
    dang: bool,
    tex: Option<TextureHandle>,
}
thread_local! {
    static ANH: RefCell<Option<Anh>> = const { RefCell::new(None) };
    static KHUNG: RefCell<HashMap<Id, Khung>> = Default::default();
    /// nhân vật đang mở để sửa
    static CHON: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Hình xem trước của một cảnh hay một nhân vật. Đổi liên tục thì chỉ vẽ lần cuối; hình cũ đứng đó tới khi có hình mới.
pub fn xem_truoc(ui: &Ui, id: Id, dau: u32, co: (i32, i32), luc: f32, da: impl FnOnce() -> DuAn) -> Option<TextureHandle> {
    if !m().s.san.get() {
        return None;
    }
    let (tex, lam) = KHUNG.with(|k| {
        let mut k = k.borrow_mut();
        if k.len() > 200 {
            k.retain(|_, x| x.dang);
        }
        let x = k.entry(id).or_default();
        x.can = dau;
        let lam = x.co != dau && !x.dang;
        x.dang |= lam;
        (x.tex.clone(), lam)
    });
    if lam {
        let (da, ctx) = (da(), ui.ctx().clone());
        spawn_local(async move {
            cho(90).await;
            // trong lúc chờ mà đã đổi tiếp thì bỏ, lần vẽ sau sẽ hỏi lại với bản mới
            let con = KHUNG.with(|k| k.borrow().get(&id).is_some_and(|x| x.can == dau));
            let a = if con {
                if !da.rieng.is_empty() {
                    m().nap_rieng(&da).await;
                }
                m().anh_mot(&da, co.0, co.1, luc).await
            } else {
                None
            };
            KHUNG.with(|k| {
                if let Some(x) = k.borrow_mut().get_mut(&id) {
                    x.dang = false;
                    if let Some(a) = a {
                        x.co = dau;
                        x.tex = Some(ctx.load_texture("xem_truoc", anh_mau(&a), TextureOptions::LINEAR));
                    }
                }
            });
            ve_lai();
        });
    }
    tex
}
/// Hình xem trước một nhân vật, vẽ bằng đúng kiểu hình đang chọn
pub fn hinh_nguoi(ui: &Ui, r: Rect, noi: &str, nv: &NhanVat) {
    let kieu = m().s.da.with(|d| d.kieu.clone());
    let dau = loi::nhip::bam_chu(&format!("{kieu}{nv:?}"));
    let t = xem_truoc(ui, Id::unique(("nguoi", noi, &nv.ma)), dau, (320, 320), 2.4, || DuAn {
        kieu,
        khung: "1:1".into(),
        phu_de: false,
        canh: vec![Canh {
            bo_cuc: "nhan_vat".into(),
            boi_canh: "tron".into(),
            may_quay: "dung".into(),
            nghi: 6.0,
            nguoi: vec![NguoiDat {
                ai: nv.ma.clone(),
                dang: "vay".into(),
                mat: "vui".into(),
                ..Default::default()
            }],
            ..Default::default()
        }],
        nhan_vat: vec![nv.clone()],
        ..Default::default()
    });
    ui.painter().rect_filled(r, 6.0, mau(ui).ke2);
    if let Some(t) = t {
        dan(ui, t.id(), UV, r, 6);
    }
}

pub fn ve(ui: &mut Ui) {
    let s = m().s;
    let da = s.da.xem();
    let bo = kho().bo;
    tao_moi(ui, bo);
    cach(ui, 26.0);
    tua(ui, "Trong video này", 17.0);
    if da.nhan_vat.is_empty() {
        phu(ui, "Video đang dùng nhân vật mặc định của kiểu hình. Tạo nhân vật ở trên, hoặc tự chọn tóc, áo, mũ:");
        if ui.add(Nut::moi("Tự chọn tóc, áo, mũ").voi("nguoi").nho()).clicked() {
            let n = tu_tay(&da);
            CHON.with(|c| *c.borrow_mut() = Some(n.ma.clone()));
            m().dung_nhan_vat(n, true);
        }
    }
    let chon_ = CHON.with(|c| c.borrow().clone());
    luoi(ui, &da.nhan_vat, 116.0, vec2(12.0, 12.0), |ui, _, n| {
        let dang = chon_.as_ref() == Some(&n.ma);
        if the_nv(ui, "video", n, Some(dang)) {
            CHON.with(|c| *c.borrow_mut() = (!dang).then(|| n.ma.clone()));
        }
    });
    if let Some(n) = chon_.and_then(|k| da.nhan_vat.iter().find(|n| n.ma == k)) {
        ui.push_id(&n.ma, |ui| sua(ui, &da, n, bo));
    }
    let v = bo.xem();
    if !v.is_empty() {
        cach(ui, 26.0);
        tua(ui, "Bộ nhân vật của bạn", 17.0);
        luoi(ui, &v, 170.0, vec2(12.0, 16.0), |ui, i, n| {
            the_nv(ui, "bo", n, None);
            ui.push_id(i, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let w = ui.available_width() - 44.0;
                    if ui.add(Nut::moi("Đưa vào video").nho().rong(w)).clicked() {
                        m().dung_nhan_vat(n.clone(), false);
                        m().bao(format!("Đã đưa {} vào video", n.ten));
                    }
                    if ui.add(Nut::net("xoa", "Xoá khỏi bộ").nho()).clicked() {
                        bo.update(|b| b.retain(|x| x.ma != n.ma));
                        m().sua_de(|d| d.nv.retain(|x| x.ma != n.ma));
                        luu_bo(bo);
                    }
                });
            });
        });
    }
}
/// Thẻ một nhân vật: hình và tên. `dang` có giá trị thì bấm được để mở phần sửa.
fn the_nv(ui: &mut Ui, noi: &str, n: &NhanVat, dang: Option<bool>) -> bool {
    let k = mau(ui);
    let w = ui.available_width();
    let g = be_chu(ui, &n.ten, 15.0, Dam::Vua, k.muc, w - 8.0, 1);
    let tam = if dang.is_some() { Sense::click() } else { Sense::hover() };
    let (r, re) = ui.allocate_exact_size(vec2(w, w + g.size().y + 8.0), tam);
    if let Some(d) = dang {
        re.widget_info(|| WidgetInfo::selected(Role::Button, true, d, format!("Sửa {}", n.ten)));
    }
    let o = Rect::from_min_size(r.min, Vec2::splat(w));
    hinh_nguoi(ui, o, noi, n);
    let v = match dang {
        Some(true) => Stroke::new(3.0, k.chinh),
        _ if re.hovered() && dang.is_some() => Stroke::new(1.0, k.mo),
        _ => Stroke::new(1.0, k.ke),
    };
    ui.painter().rect_stroke(o, 6.0, v, StrokeKind::Outside);
    ui.painter().galley(Pos2::new(o.center().x - g.size().x / 2.0, o.bottom() + 6.0), g, k.muc);
    re.clicked()
}
fn luu_bo(bo: RwSignal<Vec<NhanVat>>) {
    let v = bo.xem();
    spawn_local(async move { crate::tro_ly::cat_nhan_vat(&v).await })
}
/// Cất nhân vật vào bộ của người dùng
pub fn cat(n: NhanVat) {
    let bo = kho().bo;
    bo.update(|b| {
        b.retain(|x| x.ma != n.ma);
        b.insert(0, n);
        b.truncate(40);
    });
    luu_bo(bo)
}
/// Nhân vật trống để tự chọn
fn tu_tay(da: &DuAn) -> NhanVat {
    let mut n = loi::san::do_san(loi::kieu::lay(&da.kieu), 0);
    n.ma = format!("nv{}", bay_gio() as u64 % 1_000_000);
    n.ten = "Nhân vật của tôi".into();
    n
}

/// Ảnh người dùng thả vào ngăn này: AI vẽ lại thành nhân vật
pub fn nhan_anh(mut ds: Vec<PathBuf>) {
    ds.retain(|p| Loai::Anh.hop(p));
    let Some(p) = ds.into_iter().next() else {
        m().loi("Cần ảnh png, jpg hoặc webp");
        return;
    };
    spawn_local(async move {
        let r = async { nhap::anh_cho_ai(nhap::doc_tep(p, 40).await?.1).await }.await;
        match r {
            Ok((b, u)) => {
                ANH.with(|a| *a.borrow_mut() = Some(b));
                m().s.nv_moi.update(|x| x.anh = u)
            }
            Err(e) => m().loi(e),
        }
    })
}
fn ve_moi() {
    let mo = m().s.nv_moi;
    if mo.with(|x| x.dang) {
        return;
    }
    mo.update(|x| {
        x.dang = true;
        x.loi.clear()
    });
    let ta = mo.with(|x| x.ta.clone());
    let anh = ANH.with(|a| a.borrow().clone());
    spawn_local(async move {
        let r = m().tao_nhan_vat(&ta, anh).await;
        mo.update(|x| {
            x.dang = false;
            match r {
                Ok(n) => x.kq = Some(n),
                Err(e) => x.loi = e.chu,
            }
        })
    });
}
/// Nhờ AI tạo nhân vật từ lời tả hoặc từ ảnh
fn tao_moi(ui: &mut Ui, _: RwSignal<Vec<NhanVat>>) {
    let mo = m().s.nv_moi;
    let x = mo.xem();
    dam(ui, "Tạo nhân vật mới");
    let mut t = x.ta.clone();
    let o = OChu::moi("Tạo nhân vật mới")
        .goi_y("Tả nhân vật bạn muốn. Ví dụ: chú trâu đeo kính, mặc áo dài, hay cười")
        .dong(2);
    if o.ve(ui, Id::unique("ta_nv"), &mut t).doi {
        mo.update(|x| x.ta = t);
    }
    let bo_anh = |x: &mut NvMoi| {
        ANH.with(|a| *a.borrow_mut() = None);
        x.anh.clear()
    };
    if !x.anh.is_empty() {
        let a = anh_tep(ui, &x.anh).map(|t| (t.id(), t.resolution_vec2()));
        if anh_bo(ui, a, 84.0, "Bỏ ảnh") {
            mo.update(bo_anh);
        }
    }
    if ui.add(Nut::moi("Đưa ảnh vào, AI vẽ lại theo kiểu hình").voi("anh").nho()).clicked() {
        spawn_local(async {
            let v = nhap::chon_tep(Loai::Anh, false).await;
            if !v.is_empty() {
                nhan_anh(v)
            }
        });
    }
    cach(ui, 12.0);
    let trong = x.ta.trim().is_empty() && x.anh.is_empty();
    let co = matches!(ai::co_ai(), ai::CoAi::Co { .. });
    let ten = if x.dang { "Đang vẽ, chừng nửa phút…" } else { "Vẽ nhân vật" };
    if nut(ui, !trong && !x.dang && co, Nut::moi(ten).chinh().rong(ui.available_width())) {
        ve_moi();
    }
    nhac_ai(ui, "Phần này", "Bạn vẫn tự chọn tóc, áo, mũ được ở dưới.");
    if !x.loi.is_empty() {
        chu_loi(ui, x.loi.as_str());
    }
    let Some(n) = &x.kq else { return };
    cach(ui, 14.0);
    let k = mau(ui);
    Frame::new().stroke(Stroke::new(1.0, k.chinh)).corner_radius(8.0).inner_margin(12.0).show(ui, |ui| {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            let (r, _) = ui.allocate_exact_size(Vec2::splat(140.0), Sense::hover());
            hinh_nguoi(ui, r, "moi", n);
            ui.vertical(|ui| {
                dam(ui, n.ten.as_str());
                phu(ui, n.ta.as_str());
            });
        });
        hang(ui, |ui| {
            if ui.add(Nut::moi("Dùng nhân vật này").chinh().nho()).clicked() {
                dung_luon(n);
                mo.update(|x| {
                    x.kq = None;
                    x.ta.clear();
                    bo_anh(x)
                });
                m().bao("Đã đưa vào video này, và dùng luôn cho video sau");
            }
            if ui.add(Nut::moi("Cất để dành").nho()).clicked() {
                cat(n.clone());
                mo.update(|x| x.kq = None);
                m().bao("Đã cất vào bộ nhân vật của bạn");
            }
            if nut(ui, !x.dang, Nut::moi("Vẽ lại").nho()) {
                ve_moi();
            }
        });
    });
}
/// Đưa vào video đang mở, cất vào bộ, và dùng cho video làm sau
pub fn dung_luon(n: &NhanVat) {
    m().dung_nhan_vat(n.clone(), true);
    cat(n.clone());
    m().sua_de(|d| {
        d.nv.retain(|x| x.ma != n.ma);
        d.nv.push(n.clone())
    });
}

/// Chỉnh tay một nhân vật trong video
fn sua(ui: &mut Ui, da: &DuAn, n: &NhanVat, _: RwSignal<Vec<NhanVat>>) {
    let dat = |f: &dyn Fn(&mut NhanVat)| {
        m().sua(|d| {
            if let Some(n) = d.nhan_vat.iter_mut().find(|x| x.ma == n.ma) {
                f(n)
            }
        })
    };
    let dat_nho = |f: &dyn Fn(&mut NhanVat)| {
        m().nho();
        dat(f)
    };
    khung(mau(ui)).show(ui, |ui| {
        let mut t = n.ten.clone();
        let o = o_dong(ui, "Tên", &n.ma, &mut t);
        if o.vao {
            m().nho();
        }
        if o.doi {
            dat(&|n| n.ten = t.clone());
        }
        doi(ui, |a, b| {
            if let Some(v) = chon(a, "Tóc", TEN_TOC, &n.toc) {
                dat_nho(&|n| n.toc = v.clone());
            }
            if let Some(v) = chon(b, "Mũ", TEN_MU, &n.mu) {
                dat_nho(&|n| n.mu = v.clone());
            }
        });
        doi(ui, |a, b| {
            if let Some(v) = chon(a, "Áo", TEN_AO, &n.kieu_ao) {
                dat_nho(&|n| n.kieu_ao = v.clone());
            }
            if let Some(v) = chon(b, "Kính", TEN_KINH, &n.kinh) {
                dat_nho(&|n| n.kinh = v.clone());
            }
        });
        cach(ui, 12.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            let hien = |v: &str, san: &str| if v.len() == 7 { v.to_string() } else { san.to_string() };
            if let Some(v) = o_mau(ui, "Áo", &hien(&n.ao, "#3f7fd0")) {
                dat_nho(&|n| n.ao = v.clone());
            }
            if let Some(v) = o_mau(ui, "Tóc", &hien(&n.mau_toc, "#3a2a26")) {
                dat_nho(&|n| n.mau_toc = v.clone());
            }
            if let Some(v) = o_mau(ui, "Mũ", &hien(&n.mau_mu, "#d84a3a")) {
                dat_nho(&|n| n.mau_mu = v.clone());
            }
            if let Some(v) = o_mau(ui, "Mặt", &hien(&n.da, "#ffe2c9")) {
                dat_nho(&|n| n.da = v.clone());
            }
        });
        if let Some(v) = tick(ui, "Có râu", n.rau) {
            dat_nho(&|n| n.rau = v);
        }
        let co = if n.co <= 0.0 { 1.0 } else { n.co as f64 };
        let (vao, v) = truot(ui, "Cỡ người", 0.6..=1.4, 0.05, co, |v| format!("{:.0}%", v * 100.0));
        if vao {
            m().nho();
        }
        if let Some(v) = v {
            dat(&|n| n.co = v as f32);
        }
        let ds = dl::ds_giong(&da.ngu).iter().map(|g| (g.ma.to_string(), format!("{}, {}", g.ten, g.ta)));
        if let Some(v) = chon(ui, "Giọng riêng khi nói", &ds_rong("Giọng chung của video", ds), &n.giong) {
            dat_nho(&|n| n.giong = v.clone());
        }
        cach(ui, 12.0);
        hang(ui, |ui| {
            if ui.add(Nut::moi("Đặt làm nhân vật chính").nho()).clicked() {
                m().dung_nhan_vat(n.clone(), true);
            }
            if ui.add(Nut::moi("Cất để dành").nho()).clicked() {
                cat(n.clone());
                m().bao("Đã cất vào bộ nhân vật của bạn");
            }
            if ui.add(Nut::moi("Bỏ khỏi video").nho()).clicked() {
                m().nho();
                CHON.with(|c| *c.borrow_mut() = None);
                m().sua(|d| d.nhan_vat.retain(|x| x.ma != n.ma));
            }
        });
    });
}
