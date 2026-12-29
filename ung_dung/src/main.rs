//! Xưởng video, bản cho Windows: mở cửa sổ rồi giao cho phần giao diện.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
use eframe::{egui, egui_wgpu, wgpu};
use std::{
    cell::Cell,
    path::{Path, PathBuf},
    process::ExitCode,
    rc::Rc,
    sync::{Arc, Mutex},
};
use ung_dung::{
    cai, cap_nhat,
    gd::{
        cai_go::{CuaCai, CuaGo},
        tu_do, Xuong,
    },
    goi,
    hang::{Ai, Noi},
    he, khoa, man_hinh, nen, xuat, TEN,
};

/// Thư mục hình, nhạc, giọng nằm cạnh tệp chạy; bản đang viết dở thì lấy thẳng trong mã nguồn
fn tim_kho() -> Option<PathBuf> {
    let canh = std::env::current_exe().ok()?.parent()?.join(goi::KHO);
    let goc = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../app"));
    let ds = if cfg!(debug_assertions) { vec![canh, goc] } else { vec![canh] };
    ds.into_iter().find(|t| t.join("hinh/muc_luc.json").is_file())
}
/// Địa chỉ các hãng AI; bản dựng để thử thì đổi được để khỏi gọi ra ngoài
fn noi() -> Noi {
    let mut n = Noi::default();
    if cfg!(debug_assertions) {
        let ds = [
            ("GEMINI", &mut n.gemini),
            ("GROQ", &mut n.groq),
            ("WIKI", &mut n.wiki),
            ("TIN", &mut n.tin),
            ("OVH", &mut n.ovh),
            ("KILO", &mut n.kilo),
            ("OPENROUTER", &mut n.openrouter),
            ("FPT", &mut n.fpt),
            ("ZAI", &mut n.zai),
            ("KHO_CUA", &mut n.kho.cua),
            ("KHO", &mut n.kho.kho),
            ("KHO_SHA", &mut n.kho.sha),
        ];
        let lay = |k: &str| std::env::var(format!("XUONG_VIDEO_{k}")).ok();
        for (k, o) in ds {
            if let Some(v) = lay(k) {
                *o = v;
            }
        }
        if let Some(v) = lay("KHO_NANG").and_then(|v| v.parse().ok()) {
            n.kho.nang = v;
        }
    }
    n
}
/// Lỗi nặng thì ghi lại để còn biết đường sửa, và nói cho người dùng biết thay vì tắt lặng lẽ
fn bat_loi(du_lieu: PathBuf) {
    let chinh = std::thread::current().id();
    std::panic::set_hook(Box::new(move |e| {
        let _ = std::fs::write(du_lieu.join("loi.txt"), format!("{TEN} {}\n{e}\n", ung_dung::BAN));
        if std::thread::current().id() == chinh {
            he::bao(&format!(
                "App vừa gặp lỗi và phải tắt. Video của bạn vẫn còn trong máy.\n\nNếu lỗi lặp lại, gửi giúp mình tệp này:\n{}",
                du_lieu.join("loi.txt").display()
            ));
        }
    }));
}
fn bieu_tuong(v: egui::ViewportBuilder) -> egui::ViewportBuilder {
    let Ok(a) = image::load_from_memory(include_bytes!("../../app/bieu_tuong.png")) else { return v };
    let a = a.into_rgba8();
    v.with_icon(egui::IconData { width: a.width(), height: a.height(), rgba: a.into_raw() })
}
/// Card đồ hoạ tiết kiệm điện là đủ; máy không có DirectX 12 thì dùng OpenGL
fn tuy_chon(v: egui::ViewportBuilder) -> eframe::NativeOptions {
    let mut tao = egui_wgpu::WgpuSetupCreateNew::without_display_handle();
    tao.power_preference = wgpu::PowerPreference::LowPower;
    if cfg!(windows) {
        tao.instance_descriptor.backends = wgpu::Backends::DX12 | wgpu::Backends::GL;
    }
    let mut o = eframe::NativeOptions { viewport: bieu_tuong(v), centered: true, ..Default::default() };
    o.wgpu_options.wgpu_setup = egui_wgpu::WgpuSetup::CreateNew(tao);
    o
}
/// Mở cửa sổ cho vừa màn hình rồi dựng app bên trong. Màn hình chỉ đo đúng lúc cửa sổ sắp mở, nên `chon` chạy lúc đó.
fn mo_cua_so<A: eframe::App + 'static>(
    ten: &str,
    v: egui::ViewportBuilder,
    chon: impl Fn(Option<egui::Rect>) -> man_hinh::Cho + 'static,
    dung: impl FnOnce(&eframe::CreationContext) -> A + 'static,
) -> Result<(), eframe::Error> {
    let phong = Rc::new(Cell::new(1.0));
    // không đo được màn hình thì eframe đặt cửa sổ này vào giữa
    let mut o = tuy_chon(v.with_title(ten).with_inner_size(chon(None).co));
    let p = phong.clone();
    o.window_builder = Some(Box::new(move |v| {
        let c = chon(he::cho_lam().map(man_hinh::khung));
        p.set(c.phong);
        let v = v.with_inner_size(c.co).with_min_inner_size(c.it_nhat).with_maximized(c.mo_to);
        match c.goc {
            Some(g) => v.with_position(g),
            None => v,
        }
    }));
    eframe::run_native(
        ten,
        o,
        Box::new(move |c| {
            c.egui_ctx.set_zoom_factor(phong.get());
            Ok(Box::new(dung(c)))
        }),
    )
}
/// Cửa sổ nhỏ của bộ cài và phần gỡ app
fn mo_cua_so_nho<A: eframe::App + 'static>(
    ten: &str,
    cao: f32,
    dung: impl FnOnce(&eframe::CreationContext) -> A + 'static,
) -> Result<(), eframe::Error> {
    let v = egui::ViewportBuilder::default()
        .with_app_id("xuong-video-cai")
        .with_resizable(false)
        .with_maximize_button(false);
    mo_cua_so(ten, v, move |lam| man_hinh::nho(lam, egui::vec2(620.0, cao)), dung)
}
const LOI_CUA_SO: &str = "Cập nhật trình điều khiển card đồ hoạ rồi thử lại nhé.";

/// Lời dặn đi kèm khi chạy app. Người dùng bình thường không phải gõ gì cả.
struct Dan(Vec<String>);
impl Dan {
    fn co(&self, k: &str) -> bool {
        self.0.iter().any(|a| a == k)
    }
    fn so(&self, k: &str) -> Option<&str> {
        self.0.iter().find_map(|a| a.strip_prefix(k)?.strip_prefix('='))
    }
}
/// Để hộp chọn tệp của Windows nằm đè lên đúng cửa sổ này
fn nho_cua_so(c: &eframe::CreationContext) {
    #[cfg(windows)]
    {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        if let Ok(RawWindowHandle::Win32(h)) = c.window_handle().map(|h| h.as_raw()) {
            ung_dung::nhap::dat_cua_so(h.hwnd.get());
        }
    }
    #[cfg(not(windows))]
    let _ = c;
}
/// Bộ cài: hỏi vài câu rồi cài. Có `--im` thì cài luôn, không mở cửa sổ. `--noi=…` là chỗ muốn cài.
fn bo_cai(dan: &Dan, bo: cai::BoCai, du_lieu: PathBuf) -> Result<(), String> {
    let cu = cai::dang_o();
    let app = match dan.so("--noi") {
        Some(p) => cai::noi_trong(&std::path::absolute(p).map_err(|e| e.to_string())?),
        None => cai::noi_cai(),
    };
    if dan.co("--im") {
        if he::dang_mo(&du_lieu) && !he::dong_app(&du_lieu) {
            return Err(format!("{TEN} đang mở"));
        }
        bo.cai_hay_chuyen(&app, cu.as_deref(), &du_lieu, !dan.co("--khong-bieu-tuong"), &mut |_| true)?;
        if !dan.co("--khong-mo") {
            he::chay(&app.join(goi::EXE), &[]);
        }
        return Ok(());
    }
    let ten = format!("Cài {TEN}");
    let dung = |c: &eframe::CreationContext| {
        nho_cua_so(c);
        CuaCai::moi(&c.egui_ctx, bo, app, cu, du_lieu)
    };
    mo_cua_so_nho(&ten, 540.0, dung).map_err(|e| format!("Không mở được cửa sổ cài đặt: {e}.\n\n{LOI_CUA_SO}"))
}
/// Gỡ app cùng mọi dữ liệu của nó. Có `--im` thì gỡ luôn, không hỏi và giữ lại video đã xuất.
fn go(dan: &Dan, app: PathBuf, du_lieu: PathBuf) -> Result<(), String> {
    // chỗ lưu video và sổ ghi video đã lưu nằm trong dữ liệu của app, phải đọc trước khi xoá
    nen::dat_noi(Path::new(""), &du_lieu);
    let (noi, phim) = ([xuat::noi_mac_dinh(), xuat::noi_luu()], xuat::da_luu(&du_lieu));
    let con = if dan.co("--im") {
        if he::dang_mo(&du_lieu) && !he::dong_app(&du_lieu) {
            return Err(format!("{TEN} đang mở"));
        }
        cai::go(&app, &du_lieu, if dan.co("--ca-video") { &phim } else { &[] })?
    } else {
        let con = Arc::new(Mutex::new(None));
        let (c, ten, a) = (con.clone(), format!("Gỡ {TEN}"), app.clone());
        mo_cua_so_nho(&ten, 520.0, |x| CuaGo::moi(&x.egui_ctx, a, du_lieu, phim, c))
            .map_err(|e| format!("Không mở được cửa sổ gỡ app: {e}.\n\n{LOI_CUA_SO}"))?;
        let x = con.lock().map(|mut c| c.take()).unwrap_or_default();
        x
    };
    if let Some(t) = con {
        xuat::don_noi_luu(&noi, &app);
        cai::don_tep_cuoi(&t, &app);
    }
    Ok(())
}
/// Mở app. Trả về lỗi để báo cho người dùng.
fn mo_app(dan: &Dan, app: &Path, du_lieu: PathBuf) -> Result<(), String> {
    if dan.co("--xoa-du-lieu") {
        cai::xoa_du_lieu(app, &du_lieu)?;
    }
    let _ = std::fs::create_dir_all(&du_lieu);
    bat_loi(du_lieu.clone());
    if app.join(goi::TEP).is_file() {
        match goi::ap_dung(app) {
            // vừa thay xong thì tệp đang chạy là bản cũ, mở lại bằng bản mới
            Ok(Some(ban)) => {
                cai::ghi_so(app, &ban);
                he::chay(&app.join(goi::EXE), &["--vua-cap-nhat"]);
                return Ok(());
            }
            Ok(None) => goi::don_cu(app),
            // không thay được thì vẫn dùng bản đang có
            Err(e) => eprintln!("chưa cập nhật được: {e}"),
        }
    }
    let kho = tim_kho().ok_or("Không thấy thư mục «kho» nằm cạnh app. Cài lại app rồi mở lại nhé.")?;
    nen::dat_noi(&kho, &du_lieu);
    let noi_luu = [xuat::noi_mac_dinh(), xuat::noi_luu()];
    // chỗ lưu có khi là ổ mạng hay ổ rời đang ngủ, đừng bắt cửa sổ phải chờ
    std::thread::spawn(move || noi_luu.iter().for_each(|d| xuat::don_do_dang(d)));
    // khi kiểm phần tự cập nhật thì tải từ chính máy này, không đổi được sang nơi nào khác
    let thu_tai = std::env::var("XUONG_VIDEO_TRANG_TAI").ok().filter(|t| t.starts_with("http://127.0.0.1:"));
    let trang_tai = thu_tai.or(cap_nhat::TRANG.map(str::to_string));
    cap_nhat::dat(cap_nhat::CapNhat::moi(app.into(), trang_tai, ung_dung::BAN));
    let ai = Arc::new(Ai::moi(du_lieu, noi()));
    let moi = dan.co("--vua-cap-nhat");
    let thu = dan.so("--thu").map(PathBuf::from);
    let (thu_ai, chi_ai) = (dan.co("--thu-ai"), dan.co("--chi-ai"));
    let cu = nen::nho("cua_so").and_then(|t| man_hinh::doc(&t));
    let r = mo_cua_so(
        TEN,
        egui::ViewportBuilder::default().with_app_id("xuong-video"),
        move |lam| man_hinh::chinh(lam, cu),
        move |c| {
            nho_cua_so(c);
            // không có card đồ hoạ thì phần cửa sổ được vẽ thẳng trên bộ xử lý, xem `ve_mem`
            let the = c.wgpu_render_state.as_ref().map(|r| r.adapter.get_info());
            let mem = the.is_none();
            let x = Xuong::moi(&c.egui_ctx, ai, mem);
            if moi {
                let ban = cap_nhat::may().map_or(ung_dung::BAN, |c| c.ban());
                ung_dung::may::m().bao(format!("App vừa lên bản {ban}"));
            }
            if let Some(d) = &thu {
                let the = the.map_or("bộ xử lý, không qua card đồ hoạ".into(), |i| {
                    format!("{} ({:?}, {:?})", i.name, i.backend, i.device_type)
                });
                tu_do::chay(d, &c.egui_ctx, the.into(), thu_ai, chi_ai);
            }
            x
        },
    );
    r.map_err(|e| format!("Không mở được cửa sổ: {e}.\n\n{LOI_CUA_SO}"))?;
    he::lam_viec_sau();
    tu_do::ket_qua()
}

fn main() -> ExitCode {
    let _ = tu_do::BAT_DAU.set(std::time::Instant::now());
    let dan = Dan(std::env::args().skip(1).collect());
    if let Some(so) = dan.so("--cho").and_then(|x| x.parse().ok()) {
        he::cho_tat(so);
    }
    let du_lieu = khoa::thu_muc();
    let exe = std::env::current_exe().unwrap_or_default();
    let app = cai::noi_chay();
    let r = if let Some(bo) = cai::BoCai::mo(&exe) {
        bo_cai(&dan, bo, du_lieu)
    } else if dan.co("--go") {
        go(&dan, app, du_lieu)
    } else if he::mot_ban(&du_lieu) {
        mo_app(&dan, &app, du_lieu)
    } else {
        Ok(())
    };
    let Err(e) = r else { return ExitCode::SUCCESS };
    if dan.co("--im") || dan.so("--thu").is_some() {
        eprintln!("{e}");
    } else {
        he::bao(&e);
    }
    ExitCode::FAILURE
}
