//! Xưởng video, bản cho Windows: mở cửa sổ rồi giao cho phần giao diện.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
use eframe::{egui, egui_wgpu, wgpu};
use std::{
    path::{Path, PathBuf},
    process::ExitCode,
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
    he, khoa, nen, xuat, TEN,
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
fn cua_so() -> eframe::NativeOptions {
    // cỡ và chỗ đứng của lần mở trước
    let cu: Vec<f32> =
        nen::nho("cua_so").map(|t| t.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
    let mut v = egui::ViewportBuilder::default()
        .with_title(TEN)
        .with_app_id("xuong-video")
        .with_min_inner_size([980.0, 620.0])
        .with_clamp_size_to_monitor_size(true)
        .with_inner_size([1440.0, 900.0]);
    if let [w, h, to] = cu[..] {
        v = v.with_inner_size([w.max(980.0), h.max(620.0)]).with_maximized(to > 0.0);
    }
    tuy_chon(v)
}
/// Cửa sổ nhỏ của bộ cài và phần gỡ app
fn cua_so_nho(ten: &str, cao: f32) -> eframe::NativeOptions {
    let v = egui::ViewportBuilder::default()
        .with_title(ten)
        .with_app_id("xuong-video-cai")
        .with_inner_size([620.0, cao])
        .with_resizable(false)
        .with_maximize_button(false);
    tuy_chon(v)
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
/// Bộ cài: hỏi vài câu rồi cài. Có `--im` thì cài luôn, không mở cửa sổ.
fn bo_cai(dan: &Dan, bo: cai::BoCai, du_lieu: PathBuf) -> Result<(), String> {
    let app = cai::noi_cai();
    if dan.co("--im") {
        if he::dang_mo(&du_lieu) && !he::dong_app(&du_lieu) {
            return Err(format!("{TEN} đang mở"));
        }
        bo.cai(&app, !dan.co("--khong-bieu-tuong"), &mut |_| true)?;
        if !dan.co("--khong-mo") {
            he::chay(&app.join(goi::EXE), &[]);
        }
        return Ok(());
    }
    let ten = format!("Cài {TEN}");
    eframe::run_native(&ten, cua_so_nho(&ten, 430.0), Box::new(|c| Ok(Box::new(CuaCai::moi(&c.egui_ctx, bo, app, du_lieu)))))
        .map_err(|e| format!("Không mở được cửa sổ cài đặt: {e}.\n\n{LOI_CUA_SO}"))
}
/// Gỡ app cùng mọi dữ liệu của nó. Có `--im` thì gỡ luôn, không hỏi và giữ lại video đã xuất.
fn go(dan: &Dan, app: PathBuf, du_lieu: PathBuf) -> Result<(), String> {
    let phim = xuat::noi_luu();
    let con = if dan.co("--im") {
        if he::dang_mo(&du_lieu) && !he::dong_app(&du_lieu) {
            return Err(format!("{TEN} đang mở"));
        }
        cai::go(&app, &du_lieu, dan.co("--ca-video").then_some(phim.as_path()))?
    } else {
        let con = Arc::new(Mutex::new(None));
        let (c, ten) = (con.clone(), format!("Gỡ {TEN}"));
        eframe::run_native(
            &ten,
            cua_so_nho(&ten, 520.0),
            Box::new(|x| Ok(Box::new(CuaGo::moi(&x.egui_ctx, app, du_lieu, phim, c)))),
        )
        .map_err(|e| format!("Không mở được cửa sổ gỡ app: {e}.\n\n{LOI_CUA_SO}"))?;
        let x = con.lock().map(|mut c| c.take()).unwrap_or_default();
        x
    };
    if let Some(t) = con {
        cai::don_tep_cuoi(&t);
    }
    Ok(())
}
/// Mở app. Trả về lỗi để báo cho người dùng.
fn mo_app(dan: &Dan, app: &Path, du_lieu: PathBuf) -> Result<(), String> {
    if dan.co("--xoa-du-lieu") {
        cai::xoa_du_lieu(&du_lieu)?;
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
    // khi kiểm phần tự cập nhật thì tải từ chính máy này, không đổi được sang nơi nào khác
    let thu_tai = std::env::var("XUONG_VIDEO_TRANG_TAI").ok().filter(|t| t.starts_with("http://127.0.0.1:"));
    let trang_tai = thu_tai.or(cap_nhat::TRANG.map(str::to_string));
    cap_nhat::dat(cap_nhat::CapNhat::moi(app.into(), trang_tai, ung_dung::BAN));
    let ai = Arc::new(Ai::moi(du_lieu, noi()));
    let moi = dan.co("--vua-cap-nhat");
    let thu = dan.so("--thu").map(PathBuf::from);
    let thu_ai = dan.co("--thu-ai");
    let r = eframe::run_native(
        TEN,
        cua_so(),
        Box::new(move |c| {
            #[cfg(windows)]
            {
                use raw_window_handle::{HasWindowHandle, RawWindowHandle};
                if let Ok(RawWindowHandle::Win32(h)) = c.window_handle().map(|h| h.as_raw()) {
                    ung_dung::nhap::dat_cua_so(h.hwnd.get());
                }
            }
            let the = c.wgpu_render_state.as_ref().map(|r| r.adapter.get_info());
            let mem = the.as_ref().is_some_and(|i| i.device_type == wgpu::DeviceType::Cpu);
            let x = Xuong::moi(&c.egui_ctx, ai, mem);
            if moi {
                let ban = cap_nhat::may().map_or(ung_dung::BAN, |c| c.ban());
                ung_dung::may::m().bao(format!("App vừa lên bản {ban}"));
            }
            if let Some(d) = &thu {
                let the = the.map(|i| format!("{} ({:?}, {:?})", i.name, i.backend, i.device_type));
                tu_do::chay(d, &c.egui_ctx, the.into(), thu_ai);
            }
            Ok(Box::new(x))
        }),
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
    let app = exe.parent().map(Path::to_path_buf).unwrap_or_default();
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
