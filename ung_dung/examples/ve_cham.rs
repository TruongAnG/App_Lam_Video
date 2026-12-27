//! Tạm dùng để tìm chỗ vẽ chậm trên Windows. Đo cửa sổ với vài cách đặt, hoặc soi một chương trình đang chạy.
//!   ve_cham                   đo từng cách đặt
//!   ve_cham soi <số> <giây>   soi chương trình mang số đó xem bộ xử lý tốn vào đâu
use eframe::{egui, egui_wgpu, wgpu};
use std::time::Instant;

struct Do {
    ten: &'static str,
    kieu: u8,
    dau: Option<Instant>,
    khung: u32,
    trong_ui: f64,
    cpu: f64,
    cpu0: f64,
    anh: Option<egui::TextureHandle>,
}
#[cfg(windows)]
fn cpu() -> f64 {
    use windows_sys::Win32::{Foundation::FILETIME, System::Threading::{GetCurrentProcess, GetProcessTimes}};
    unsafe {
        let mut t: [FILETIME; 4] = std::mem::zeroed();
        let [a, b, k, u] = &mut t;
        GetProcessTimes(GetCurrentProcess(), a, b, k, u);
        let g = |f: &FILETIME| (((f.dwHighDateTime as u64) << 32) | f.dwLowDateTime as u64) as f64 / 1e7;
        g(&t[2]) + g(&t[3])
    }
}
#[cfg(not(windows))]
fn cpu() -> f64 {
    0.0
}
impl eframe::App for Do {
    fn ui(&mut self, ui: &mut egui::Ui, f: &mut eframe::Frame) {
        let t = Instant::now();
        let r = ui.max_rect();
        ui.painter().rect_filled(r, 0.0, egui::Color32::WHITE);
        if self.kieu >= 1 {
            egui::Grid::new("g").show(ui, |ui| {
                for i in 0..32 {
                    for j in 0..6 {
                        ui.label(format!("Dòng {i} cột {j} chữ thường"));
                    }
                    ui.end_row();
                }
            });
        }
        if self.kieu >= 2 {
            let a = self.anh.get_or_insert_with(|| {
                let c = egui::ColorImage::filled([1280, 720], egui::Color32::LIGHT_GREEN);
                ui.ctx().load_texture("a", c, egui::TextureOptions::LINEAR)
            });
            let k = egui::Rect::from_min_size(egui::pos2(480.0, 100.0), egui::vec2(900.0, 506.0));
            ui.painter().image(a.id(), k, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
        }
        // 5 khung đầu còn đang chuẩn bị nên không tính
        self.khung += 1;
        if self.khung == 5 {
            self.dau = Some(Instant::now());
            self.cpu0 = cpu();
            (self.trong_ui, self.cpu) = (0.0, 0.0);
        }
        self.trong_ui += t.elapsed().as_secs_f64();
        self.cpu += f.info().cpu_usage.unwrap_or(0.0) as f64;
        if let Some(d) = self.dau {
            let s = d.elapsed().as_secs_f64();
            if s > 4.0 {
                let n = (self.khung - 5).max(1) as f64;
                println!(
                    "{:<34} {:>6.1} khung/giây, mỗi khung {:>6.1} ms, trong ui {:>5.1} ms, cả phần vẽ {:>6.1} ms, bộ xử lý {:>4.0}% một nhân",
                    self.ten, n / s, s / n * 1000.0, self.trong_ui / n * 1000.0, self.cpu / n * 1000.0, (cpu() - self.cpu0) / s * 100.0
                );
                self.dau = None;
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        ui.ctx().request_repaint();
    }
}
fn chay(ten: &'static str, kieu: u8, co: [f32; 2], sua: impl FnOnce(&mut eframe::NativeOptions)) {
    let mut tao = egui_wgpu::WgpuSetupCreateNew::without_display_handle();
    tao.power_preference = wgpu::PowerPreference::LowPower;
    if cfg!(windows) {
        tao.instance_descriptor.backends = wgpu::Backends::DX12 | wgpu::Backends::GL;
    }
    let mut o = eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_inner_size(co), ..Default::default() };
    o.wgpu_options.wgpu_setup = egui_wgpu::WgpuSetup::CreateNew(tao);
    sua(&mut o);
    let t = Instant::now();
    let r = eframe::run_native(
        ten,
        o,
        Box::new(move |c| {
            if let Some(r) = &c.wgpu_render_state {
                let i = r.adapter.get_info();
                println!("   {} {:?} {:?} {} {}, định dạng {:?}", i.name, i.backend, i.device_type, i.driver, i.driver_info, r.target_format);
            }
            Ok(Box::new(Do { ten, kieu, dau: None, khung: 0, trong_ui: 0.0, cpu: 0.0, cpu0: 0.0, anh: None }))
        }),
    );
    if let Err(e) = r {
        println!("{ten}: không mở được {e}");
    }
    println!("   cả cửa sổ {:.1} giây", t.elapsed().as_secs_f64());
}

/// Soi một chương trình: cứ vài mili giây ngó xem từng luồng đang ở tệp nào, hàm nào
#[cfg(windows)]
fn soi(so: u32, giay: f64) {
    use std::collections::HashMap;
    use windows_sys::Win32::{
        Foundation::CloseHandle,
        System::{
            Diagnostics::{Debug::*, ToolHelp::*},
            Threading::*,
            WindowsProgramming::QueryThreadCycleTime,
        },
    };
    #[repr(align(16))]
    struct C(CONTEXT);
    let chu = |w: &[u16]| String::from_utf16_lossy(&w[..w.iter().position(|c| *c == 0).unwrap_or(w.len())]);
    unsafe {
        let p = OpenProcess(PROCESS_ALL_ACCESS, 0, so);
        println!("ký hiệu: {}", SymInitializeW(p, std::ptr::null(), 1));
        let mut tep: Vec<(u64, u64, String)> = vec![];
        let s = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE, so);
        let mut m: MODULEENTRY32W = std::mem::zeroed();
        m.dwSize = size_of::<MODULEENTRY32W>() as u32;
        let mut co = Module32FirstW(s, &mut m);
        while co != 0 {
            tep.push((m.modBaseAddr as u64, m.modBaseSize as u64, chu(&m.szModule)));
            co = Module32NextW(s, &mut m);
        }
        CloseHandle(s);
        println!("các tệp: {}", tep.iter().map(|t| t.2.as_str()).collect::<Vec<_>>().join(" "));
        let s = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        let mut t: THREADENTRY32 = std::mem::zeroed();
        t.dwSize = size_of::<THREADENTRY32>() as u32;
        let mut luong = vec![];
        let mut co = Thread32First(s, &mut t);
        while co != 0 {
            if t.th32OwnerProcessID == so {
                let h = OpenThread(THREAD_ALL_ACCESS, 0, t.th32ThreadID);
                let mut n = std::ptr::null_mut();
                GetThreadDescription(h, &mut n);
                let ten = if n.is_null() { String::new() } else { chu(std::slice::from_raw_parts(n, (0..64).position(|i| *n.add(i) == 0).unwrap_or(64))) };
                luong.push((t.th32ThreadID, h, ten, 0u64, 0u64));
            }
            co = Thread32Next(s, &mut t);
        }
        CloseHandle(s);
        for l in &mut luong {
            QueryThreadCycleTime(l.1, &mut l.3);
            l.4 = l.3;
        }
        let noi = |a: u64| tep.iter().find(|t| a >= t.0 && a < t.0 + t.1);
        let ham = |a: u64| {
            let Some(t) = noi(a) else { return "?".to_string() };
            #[repr(C, align(8))]
            struct B(SYMBOL_INFOW, [u16; 256]);
            let mut b: B = std::mem::zeroed();
            b.0.SizeOfStruct = size_of::<SYMBOL_INFOW>() as u32;
            b.0.MaxNameLen = 256;
            let mut xa = 0;
            if SymFromAddrW(p, a, &mut xa, &mut b.0) != 0 && xa < 0x3000 {
                let n = std::slice::from_raw_parts(b.0.Name.as_ptr(), b.0.NameLen as usize);
                return format!("{}!{}", t.2, chu(n));
            }
            format!("{}+{:x}", t.2, (a - t.0) & !0xff)
        };
        let mut dem: HashMap<(u32, String), u32> = HashMap::new();
        let mut chuoi: HashMap<(u32, String), u32> = HashMap::new();
        let d = Instant::now();
        let mut lan = 0;
        while d.elapsed().as_secs_f64() < giay {
            lan += 1;
            for l in &mut luong {
                let mut c = 0;
                QueryThreadCycleTime(l.1, &mut c);
                if c != 0 && c.saturating_sub(l.4) < 20_000 {
                    l.4 = c;
                    continue;
                }
                l.4 = c;
                let mut x: C = std::mem::zeroed();
                x.0.ContextFlags = CONTEXT_FULL_AMD64;
                let mut ngan = [0u64; 768];
                if SuspendThread(l.1) == u32::MAX {
                    continue;
                }
                let duoc = GetThreadContext(l.1, &mut x.0) != 0;
                if duoc {
                    ReadProcessMemory(p, x.0.Rsp as *const _, ngan.as_mut_ptr().cast(), size_of_val(&ngan), std::ptr::null_mut());
                }
                ResumeThread(l.1);
                if !duoc {
                    continue;
                }
                *dem.entry((l.0, ham(x.0.Rip))).or_default() += 1;
                let mut v: Vec<&str> = noi(x.0.Rip).map(|t| t.2.as_str()).into_iter().collect();
                for a in ngan {
                    if let Some(t) = noi(a) {
                        if v.last() != Some(&t.2.as_str()) {
                            v.push(&t.2);
                        }
                    }
                }
                v.truncate(7);
                *chuoi.entry((l.0, v.join(" < "))).or_default() += 1;
            }
            std::thread::sleep(std::time::Duration::from_millis(3));
        }
        let s = d.elapsed().as_secs_f64();
        println!("soi {s:.1} giây, {lan} lượt");
        let mut ds: Vec<_> = luong
            .iter()
            .map(|l| {
                let mut c = 0;
                QueryThreadCycleTime(l.1, &mut c);
                (c - l.3, l.0, l.2.clone())
            })
            .collect();
        ds.sort_by_key(|x| std::cmp::Reverse(x.0));
        for (c, id, ten) in ds.iter().take(8) {
            println!("luồng {id} «{ten}»: {:.0} triệu nhịp mỗi giây", *c as f64 / s / 1e6);
            for (nhan, bang) in [("ở", &dem), ("gọi từ", &chuoi)] {
                let mut v: Vec<_> = bang.iter().filter(|x| x.0 .0 == *id).collect();
                v.sort_by_key(|x| std::cmp::Reverse(*x.1));
                for (k, n) in v.iter().take(10) {
                    println!("   {n:>5} {nhan} {}", k.1);
                }
            }
        }
    }
}
#[cfg(not(windows))]
fn soi(_: u32, _: f64) {}

fn main() {
    let v: Vec<String> = std::env::args().skip(1).collect();
    if v.first().is_some_and(|x| x == "soi") {
        return soi(v[1].parse().unwrap(), v[2].parse().unwrap());
    }
    let to = [1440.0, 900.0];
    if v.first().is_some_and(|x| x == "giu") {
        return chay("chữ và ảnh", 2, to, |_| {});
    }
    chay("trống", 0, to, |_| {});
    chay("trống, cửa sổ nhỏ", 0, [640.0, 400.0], |_| {});
    chay("chữ", 1, to, |_| {});
    chay("chữ và ảnh", 2, to, |_| {});
    chay("chữ và ảnh, không rắc hạt", 2, to, |o| o.dithering = false);
    chay("chữ và ảnh, chờ 2 khung", 2, to, |o| o.wgpu_options.surface = egui_wgpu::SurfaceConfig::HIGH_THROUGHPUT);
    chay("chữ và ảnh, không chờ màn hình", 2, to, |o| o.wgpu_options.surface.present_mode = wgpu::PresentMode::AutoNoVsync);
}
