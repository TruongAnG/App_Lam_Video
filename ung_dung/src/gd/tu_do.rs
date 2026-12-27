//! App tự chạy qua các việc chính rồi ghi lại số đo: mở lên mất bao lâu, tốn bao nhiêu RAM, xem thử có mượt không,
//! lưu video nhanh hay chậm. Dùng để kiểm bản tải về trên máy Windows thật:
//!
//!   Xuong-video.exe --thu=<thư mục ghi kết quả> [--thu-ai | --chi-ai]
use super::*;
use crate::{du_lieu as dl, xuat::TienDo};
use egui::{ColorImage, ScreenshotCallback, ViewportCommand};
use serde_json::{json, Map, Value};
use std::{
    cell::Cell,
    path::Path,
    rc::Rc,
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};

/// Lúc app bắt đầu chạy, và lúc vẽ xong khung đầu tiên
pub static BAT_DAU: OnceLock<Instant> = OnceLock::new();
static KHUNG_DAU: OnceLock<Instant> = OnceLock::new();
static HONG: Mutex<Option<String>> = Mutex::new(None);
thread_local! {
    /// mỗi lần vẽ: lúc nào, dựng nội dung mất bao nhiêu mili giây, cả khung trước đó mất bao nhiêu
    static KHUNG: RefCell<Vec<(Instant, f64, f64)>> = const { RefCell::new(vec![]) };
    static DANG: Cell<bool> = const { Cell::new(false) };
}
/// Gọi mỗi lần vẽ cửa sổ
pub fn dem_khung(dung: Duration, ca_khung: Option<f32>) {
    KHUNG_DAU.get_or_init(Instant::now);
    if DANG.get() {
        KHUNG.with(|k| k.borrow_mut().push((Instant::now(), dung.as_secs_f64() * 1000.0, ca_khung.unwrap_or(0.0) as f64 * 1000.0)));
    }
}
/// Lần tự thử vừa rồi có gì hỏng không
pub fn ket_qua() -> Result<(), String> {
    crate::hang::khoa_an_toan(&HONG).take().map_or(Ok(()), Err)
}

/// Tài nguyên app đang dùng
#[derive(Clone, Copy, Default)]
struct Dung {
    /// tổng thời gian bộ xử lý đã chạy, giây
    cpu: f64,
    /// RAM đang giữ, RAM riêng của app, và mức cao nhất từ lúc mở, byte
    ram: u64,
    rieng: u64,
    dinh: u64,
}
#[cfg(windows)]
fn dang_dung() -> Dung {
    use windows_sys::Win32::{
        Foundation::FILETIME,
        System::{
            ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX},
            Threading::{GetCurrentProcess, GetProcessTimes},
        },
    };
    // SAFETY: các cấu trúc toàn số nên để 0 là hợp lệ, đều sống tới hết lời gọi và được báo đúng cỡ
    unsafe {
        let p = GetCurrentProcess();
        let mut t: [FILETIME; 4] = std::mem::zeroed();
        let [a, b, k, u] = &mut t;
        GetProcessTimes(p, a, b, k, u);
        let giay = |f: &FILETIME| (((f.dwHighDateTime as u64) << 32) | f.dwLowDateTime as u64) as f64 / 1e7;
        let mut m: PROCESS_MEMORY_COUNTERS_EX = std::mem::zeroed();
        m.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
        K32GetProcessMemoryInfo(p, (&raw mut m).cast(), m.cb);
        Dung {
            cpu: giay(&t[2]) + giay(&t[3]),
            ram: m.WorkingSetSize as u64,
            rieng: m.PrivateUsage as u64,
            dinh: m.PeakWorkingSetSize as u64,
        }
    }
}
#[cfg(not(windows))]
fn dang_dung() -> Dung {
    let s = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let kb = |k: &str| {
        let l = s.lines().find_map(|l| l.strip_prefix(k)).unwrap_or("0");
        l.split_whitespace().next().and_then(|x| x.parse::<u64>().ok()).unwrap_or(0) << 10
    };
    let t = std::fs::read_to_string("/proc/self/stat").unwrap_or_default();
    let v: Vec<f64> = t.rsplit(") ").next().unwrap_or("").split(' ').map(|x| x.parse().unwrap_or(0.0)).collect();
    let cpu = (v.get(11).unwrap_or(&0.0) + v.get(12).unwrap_or(&0.0)) / 100.0;
    Dung { cpu, ram: kb("VmRSS:"), rieng: kb("RssAnon:"), dinh: kb("VmHWM:") }
}
fn mb(n: u64) -> f64 {
    (n as f64 / 1e5).round() / 10.0
}
fn le1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

struct Do {
    d: PathBuf,
    c: egui::Context,
    ra: RefCell<Map<String, Value>>,
}
impl Do {
    fn ghi(&self, k: &str, v: Value) {
        println!("{k}: {v}");
        self.ra.borrow_mut().insert(k.into(), v);
        // ghi sau từng bước, lỡ app treo thì vẫn còn phần đã đo
        let _ = std::fs::write(self.d.join("ket_qua.json"), serde_json::to_vec_pretty(&*self.ra.borrow()).unwrap_or_default());
    }
    fn ram(&self, k: &str) {
        let d = dang_dung();
        self.ghi(&format!("ram_{k}"), json!({ "dang_giu_mb": mb(d.ram), "rieng_mb": mb(d.rieng), "cao_nhat_mb": mb(d.dinh) }));
    }
    async fn toi(&self, viec: &str, giay: f64, f: impl Fn() -> bool) -> Result<f64, String> {
        let t = Instant::now();
        while !f() {
            if t.elapsed().as_secs_f64() > giay {
                return Err(format!("chờ quá {giay} giây: {viec}"));
            }
            cho(40).await;
        }
        Ok(t.elapsed().as_secs_f64())
    }
    async fn chup(&self, ten: &str) -> Result<(), String> {
        let o: Arc<Mutex<Option<Arc<ColorImage>>>> = Default::default();
        let g = o.clone();
        self.c.send_viewport_cmd(ViewportCommand::Screenshot(ScreenshotCallback::new(move |a| {
            *crate::hang::khoa_an_toan(&g) = Some(a);
        })));
        self.c.request_repaint();
        self.toi(&format!("chụp {ten}"), 20.0, || crate::hang::khoa_an_toan(&o).is_some()).await?;
        let Some(a) = crate::hang::khoa_an_toan(&o).take() else { return Ok(()) };
        let p = self.d.join(format!("{ten}.png"));
        lam_nen(move || {
            let b: Vec<u8> = a.pixels().iter().flat_map(|p| [p.r(), p.g(), p.b()]).collect();
            image::save_buffer(p, &b, a.resolution()[0] as u32, a.resolution()[1] as u32, image::ColorType::Rgb8).map_err(|e| e.to_string())
        })
        .await?
    }
    /// Đo trong lúc cứ để app chạy: phần trăm bộ xử lý (như Task Manager), số khung mỗi giây, lần khựng lâu nhất
    async fn trong_luc(&self, giay: f64) -> Value {
        KHUNG.with(|k| k.borrow_mut().clear());
        DANG.set(true);
        let (a, t, h) = (dang_dung(), Instant::now(), m().dem_hien.get());
        cho((giay * 1000.0) as i32).await;
        let (b, s, hien) = (dang_dung(), t.elapsed().as_secs_f64(), m().dem_hien.get() - h);
        DANG.set(false);
        let v = KHUNG.with(|k| std::mem::take(&mut *k.borrow_mut()));
        let mut kc: Vec<f64> = v.windows(2).map(|w| (w[1].0 - w[0].0).as_secs_f64() * 1000.0).collect();
        kc.sort_by(f64::total_cmp);
        let tb = |f: fn(&(Instant, f64, f64)) -> f64| le1(v.iter().map(f).sum::<f64>() / v.len().max(1) as f64);
        let o = |p: f64| kc.get(((kc.len() as f64 * p) as usize).min(kc.len().saturating_sub(1))).copied().unwrap_or(0.0);
        json!({
            "cpu_phan_tram": le1((b.cpu - a.cpu) / s / num_cpus::get() as f64 * 100.0),
            "khung_cua_so_moi_giay": le1(v.len() as f64 / s),
            "khung_phim_moi_giay": le1(hien as f64 / s),
            "cach_nhau_giua_ms": le1(o(0.5)),
            "cach_nhau_95_ms": le1(o(0.95)),
            "khung_lau_nhat_ms": le1(o(1.0)),
            "dung_noi_dung_ms": tb(|x| x.1),
            "ca_khung_ms": tb(|x| x.2),
        })
    }
    async fn ngan_va_hop(&self) -> Result<(), String> {
        let s = m().s;
        for (t, ten) in [
            (The::NoiDung, "noi_dung"),
            (The::Canh, "canh"),
            (The::NhanVat, "nhan_vat"),
            (The::Tieng, "tieng"),
            (The::TroLy, "tro_ly"),
        ] {
            s.the.set(t);
            cho(450).await;
            self.chup(&format!("2_ngan_{ten}")).await?;
        }
        s.the.set(The::NoiDung);
        for (h, ten) in [
            (Hop::KieuHinh, "kieu_hinh"),
            (Hop::Video, "video"),
            (Hop::NoiAi, "ai"),
            (Hop::Xuat, "luu_video"),
            (Hop::CaiDat, "cai_dat"),
            (Hop::GiayPhep, "giay_phep"),
        ] {
            s.hop.set(h);
            cho(900).await;
            self.chup(&format!("3_hop_{ten}")).await?;
        }
        s.hop.set(Hop::Khong);
        let cu = nho("chu_de").unwrap_or_default();
        dat_chu_de(&self.c, "toi");
        cho(400).await;
        self.chup("4_nen_toi").await?;
        dat_chu_de(&self.c, &cu);
        Ok(())
    }
    /// Dựng một video ngắn từ lời có sẵn, không cần AI
    async fn dung_video(&self) -> Result<(), String> {
        let m_ = m();
        let s = m_.s;
        s.de.update(|d| {
            d.y = "Vì sao mèo thích chui vào hộp".into();
            d.tu_lieu = "Bạn mua một món đồ mới, và con mèo chỉ quan tâm tới cái hộp. Hộp kín bốn bên nên mèo thấy an toàn như ở trong hang. \
                         Bìa giấy giữ nhiệt tốt, nằm vào là ấm người. Từ trong hộp, mèo rình được mọi thứ đi ngang qua. \
                         Lần sau có hộp giấy, cứ để đó cho mèo một hôm nhé."
                .into();
        });
        let t = Instant::now();
        m_.dung_nhanh();
        self.toi("có cảnh", 10.0, || s.da.with(|d| d.canh.len() > 3 && d.ten.starts_with("Vì sao mèo"))).await?;
        self.toi("đọc giọng", 300.0, || s.da.with(|d| m().chua_doc(d).is_empty())).await?;
        let (doc, dai) = (t.elapsed().as_secs_f64(), s.dai());
        self.ghi("giong_viet", json!({ "giay_doc": le1(doc), "video_dai": le1(dai) }));
        cho(1500).await;
        self.chup("5_video_moi").await?;
        self.ram("sau_khi_doc");
        Ok(())
    }
    /// `an` là thu nhỏ cửa sổ trong lúc lưu, như khi người dùng chuyển sang làm việc khác
    async fn luu(&self, canh: i32, an: bool) -> Result<(), String> {
        let s = m().s;
        let (a, t) = (dang_dung(), Instant::now());
        s.hop.set(Hop::Xuat);
        let td: RwSignal<Option<TienDo>> = s.xuat;
        spawn_local(async move { m().xuat(canh, td).await });
        cho(2500).await;
        if an {
            self.c.send_viewport_cmd(ViewportCommand::Minimized(true));
        } else {
            self.chup(&format!("6_dang_luu_{canh}")).await?;
        }
        self.toi("lưu video", 900.0, || td.with(|x| x.as_ref().is_some_and(|x| x.tep.is_some() || x.loi.is_some()))).await?;
        if an {
            self.c.send_viewport_cmd(ViewportCommand::Minimized(false));
            self.c.send_viewport_cmd(ViewportCommand::Focus);
            cho(600).await;
        }
        let x = td.get().ok_or("mất kết quả lưu video")?;
        if let Some(e) = x.loi {
            return Err(format!("lưu video {canh}: {e}"));
        }
        let tep = x.tep.ok_or("không có tệp video")?;
        let b = dang_dung();
        std::fs::copy(&tep, self.d.join(format!("video_{canh}.mp4"))).map_err(|e| format!("{}: {e}", tep.display()))?;
        self.ghi(
            &format!("luu_{canh}"),
            json!({
                "giay": le1(x.giay), "video_dai": le1(s.dai()), "mb": le1(x.mb), "bo_nen": x.bo_nen,
                "cpu_phan_tram": le1((b.cpu - a.cpu) / t.elapsed().as_secs_f64() / num_cpus::get() as f64 * 100.0),
                "ram_mb": mb(b.ram), "ram_cao_nhat_mb": mb(b.dinh), "tep": tep.display().to_string(), "thu_nho_cua_so": an,
            }),
        );
        self.chup(&format!("7_luu_xong_{canh}")).await?;
        s.hop.set(Hop::Khong);
        Ok(())
    }
    /// Đọc thử tiếng Anh và tiếng Trung
    async fn giong_khac(&self) -> Result<(), String> {
        for (n, cau) in [("en", "Cats love boxes because boxes feel safe and warm."), ("zh", "猫喜欢纸箱，因为里面又安全又暖和。")] {
            let t = Instant::now();
            let g = dl::giong("", n);
            let x = m().thu_giong(g, n.into(), cau.into()).await.map_err(|e| format!("giọng {n}: {e}"))?;
            let dai = x.len() as f64 / ::tieng::HZ as f64;
            if !(1.0..12.0).contains(&dai) || x.iter().fold(0f32, |a, b| a.max(b.abs())) < 0.05 {
                return Err(format!("giọng {n} đọc ra {dai:.1} giây, không bình thường"));
            }
            self.ghi(&format!("giong_{n}"), json!({ "giay_doc": le1(t.elapsed().as_secs_f64()), "dai": le1(dai) }));
        }
        self.ram("sau_ba_thu_tieng");
        Ok(())
    }
    /// Để tổ AI làm trọn một video, bằng những AI app tự tìm được
    async fn lam_bang_ai(&self) -> Result<(), String> {
        let m_ = m();
        let s = m_.s;
        self.toi("tìm AI", 420.0, || matches!(s.co_ai.get(), CoAi::Co { .. } | CoAi::Khong)).await?;
        if s.co_ai.get() == CoAi::Khong {
            self.ghi("ai", json!("không tìm được AI nào"));
            return Ok(());
        }
        self.ghi("ai", json!(ai::ten()));
        s.de.update(|d| {
            d.y = "Vì sao trời đổ mưa".into();
            d.tu_lieu = String::new();
        });
        s.the.set(The::NoiDung);
        let t = Instant::now();
        spawn_local(m_.clone().lam_video(0));
        // ghi lại từng bước bắt đầu và xong lúc nào
        let luc = Rc::new(RefCell::new(Vec::<String>::new()));
        let ghi = luc.clone();
        spawn_local(async move {
            let mut cu: Vec<String> = vec![];
            loop {
                let nay = s.lam.with(|l| {
                    l.as_ref().map(|l| l.buoc.iter().map(|b| format!("{} {:?}", b.ten, b.tt)).collect::<Vec<_>>())
                });
                let Some(nay) = nay else { return };
                let moi = nay.iter().filter(|x| !cu.contains(x) && !x.ends_with("Cho"));
                ghi.borrow_mut().extend(moi.map(|x| format!("giây {:.0}: {x}", t.elapsed().as_secs_f64())));
                cu = nay;
                cho(300).await;
            }
        });
        cho(9000).await;
        self.chup("8_ai_dang_lam").await?;
        let xong = self.toi("tổ AI làm video", 900.0, || s.lam.with(|l| l.as_ref().is_some_and(|l| !l.chay))).await;
        self.ghi("ai_tung_buoc", json!(*luc.borrow()));
        self.ghi("ai_tung_luot", json!(ai::cac_luot(t)));
        xong?;
        let l = s.lam.get().ok_or("mất kết quả của tổ AI")?;
        let buoc: Vec<_> = l.buoc.iter().map(|b| format!("{} ({:?}): {}", b.ten, b.tt, b.ghi)).collect();
        self.ghi(
            "ai_lam_video",
            json!({ "giay": le1(t.elapsed().as_secs_f64()), "loi": l.loi, "so_canh": s.da.with(|d| d.canh.len()), "dai": le1(s.dai()), "buoc": buoc }),
        );
        self.chup("9_ai_lam_xong").await?;
        s.lam.set(None);
        Ok(())
    }
    async fn het(&self, co_ai: bool, chi_ai: bool) -> Result<(), String> {
        let m_ = m();
        let s = m_.s;
        let dau = BAT_DAU.get().copied().unwrap_or_else(Instant::now);
        self.toi("mở app", 120.0, || KHUNG_DAU.get().is_some() && s.san.get() && s.da.with(|d| !d.canh.is_empty())).await?;
        let khung = KHUNG_DAU.get().map_or(0.0, |k| (*k - dau).as_secs_f64());
        self.ghi("mo_app", json!({ "giay_hien_cua_so": le1(khung), "giay_san_sang": le1(dau.elapsed().as_secs_f64()) }));
        cho(2500).await;
        self.chup("1_vua_mo").await?;
        // màn hình có chỗ bao nhiêu, cửa sổ chọn cỡ nào: rộng, cao, có mở to không
        self.ghi("man_hinh", json!({ "cho_dung": crate::he::cho_lam(), "cua_so": nho("cua_so"), "thu_nho": self.c.zoom_factor() }));
        self.ram("vua_mo");
        if chi_ai {
            return self.lam_bang_ai().await;
        }
        cho(1500).await;
        self.ghi("de_khong", self.trong_luc(4.0).await);

        m_.phat_dung();
        self.toi("bắt đầu phát", 60.0, || s.chay.get()).await?;
        cho(800).await;
        self.ghi("xem_thu", self.trong_luc(6.0).await);
        if s.chay.get() {
            m_.dung();
        }
        self.ngan_va_hop().await?;
        self.ram("sau_khi_mo_het_cua_so");
        self.dung_video().await?;
        // xem thử lại, lần này là video vừa dựng
        s.t.set(0.0);
        m_.phat_dung();
        self.toi("phát video mới", 60.0, || s.chay.get()).await?;
        cho(800).await;
        self.ghi("xem_thu_video_moi", self.trong_luc(6.0).await);
        m_.dung();
        self.luu(1080, false).await?;
        self.luu(720, true).await?;
        self.giong_khac().await?;
        if co_ai {
            self.lam_bang_ai().await?;
        }
        // để yên một lúc thì app tự cất bộ giọng; ở đây cất luôn cho khỏi phải chờ
        m_.doi_doc.cat();
        cho(3000).await;
        self.ghi("de_khong_sau_cung", self.trong_luc(6.0).await);
        self.ram("sau_cung");
        Ok(())
    }
}

/// Bắt đầu tự thử. Xong thì app tự đóng. `chi_ai` là chỉ thử phần tổ AI làm video.
pub fn chay(d: &Path, c: &egui::Context, the: Value, co_ai: bool, chi_ai: bool) {
    let _ = std::fs::create_dir_all(d);
    let o = Do { d: d.into(), c: c.clone(), ra: Default::default() };
    o.ghi("app", json!(format!("{} {}", crate::TEN, crate::BAN)));
    o.ghi(
        "may",
        json!({
            "bo_xu_ly": std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_default(), "so_luong": num_cpus::get(),
            "ram_gb": le1(crate::trong_may::ram().unwrap_or(0) as f64 / 1e9), "do_hoa": the,
        }),
    );
    // app đứng hẳn thì vẫn có câu trả lời
    let p = d.to_path_buf();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(if co_ai || chi_ai { 2700 } else { 1500 }));
        let _ = std::fs::write(p.join("loi.txt"), "chạy quá lâu, có lẽ app bị treo");
        std::process::exit(3);
    });
    spawn_local(async move {
        let r = o.het(co_ai, chi_ai).await;
        if let Err(e) = r {
            let _ = o.chup("loi").await;
            o.ghi("loi", json!(e));
            if let Some(b) = m().s.bao.get() {
                o.ghi("loi_bao", json!(b.chu));
            }
            *crate::hang::khoa_an_toan(&HONG) = Some(e);
        } else {
            o.ghi("xong", json!(true));
        }
        o.c.send_viewport_cmd(ViewportCommand::Close);
        o.c.request_repaint();
    });
}
