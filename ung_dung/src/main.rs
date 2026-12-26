//! Xưởng video, bản cho Windows: mở cửa sổ rồi giao cho phần giao diện.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
use eframe::{egui, egui_wgpu, wgpu};
use std::{path::PathBuf, sync::Arc};
use ung_dung::{
    gd::Xuong,
    hang::{Ai, Noi},
    he, khoa, nen, TEN,
};

/// Thư mục hình, nhạc, giọng nằm cạnh tệp chạy
fn tim_trang() -> Option<PathBuf> {
    let canh = std::env::current_exe().ok()?.parent()?.join("trang");
    let goc = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../trang"));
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
    if let Ok(a) = image::load_from_memory(include_bytes!("../../app/bieu_tuong.png")) {
        let a = a.into_rgba8();
        v = v.with_icon(egui::IconData { width: a.width(), height: a.height(), rgba: a.into_raw() });
    }
    // card đồ hoạ tiết kiệm điện là đủ; máy không có DirectX 12 thì dùng OpenGL
    let mut tao = egui_wgpu::WgpuSetupCreateNew::without_display_handle();
    tao.power_preference = wgpu::PowerPreference::LowPower;
    if cfg!(windows) {
        tao.instance_descriptor.backends = wgpu::Backends::DX12 | wgpu::Backends::GL;
    }
    let mut o = eframe::NativeOptions { viewport: v, centered: true, ..Default::default() };
    o.wgpu_options.wgpu_setup = egui_wgpu::WgpuSetup::CreateNew(tao);
    o
}

fn main() {
    let du_lieu = khoa::thu_muc();
    let _ = std::fs::create_dir_all(&du_lieu);
    bat_loi(du_lieu.clone());
    if !he::mot_ban(&du_lieu) {
        return;
    }
    let Some(trang) = tim_trang() else {
        he::bao("Không thấy thư mục «trang» nằm cạnh app. Cài lại app rồi mở lại nhé.");
        return;
    };
    nen::dat_noi(&trang, &du_lieu);
    let ai = Arc::new(Ai::moi(du_lieu, noi()));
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
            Ok(Box::new(Xuong::moi(&c.egui_ctx, ai, mem)))
        }),
    );
    if let Err(e) = r {
        he::bao(&format!("Không mở được cửa sổ: {e}.\n\nCập nhật trình điều khiển card đồ hoạ rồi thử lại nhé."));
    }
}
