//! Cài app vào máy, gỡ app, xoá sạch dữ liệu. App nằm trong thư mục riêng của người dùng nên không cần quyền quản trị:
//! tệp của app ở `%LOCALAPPDATA%\Programs\XuongVideo`, dữ liệu ở `%LOCALAPPDATA%\XuongVideo`.
use crate::{
    goi::{self, Goi},
    kho::loi_dia,
};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// Nơi đặt app
pub fn noi_cai() -> PathBuf {
    let lay = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    if let Some(d) = lay("XUONG_VIDEO_NOI_CAI") {
        return d;
    }
    let goc = lay("LOCALAPPDATA").unwrap_or_else(|| {
        lay(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).unwrap_or_else(std::env::temp_dir).join(if cfg!(windows) {
            "AppData/Local"
        } else {
            ".local/share"
        })
    });
    goc.join("Programs").join("XuongVideo")
}
/// Bản đang cài ở một thư mục
pub fn ban_da_cai(app: &Path) -> Option<String> {
    Goi::doc(app).filter(|_| app.join(goi::EXE).is_file()).map(|g| g.ban)
}

// ---------- cài ----------
/// Bộ cài: số bản và cỡ của app khi bung ra
pub struct BoCai {
    pub goi: Goi,
    pub nang: u64,
    tep: PathBuf,
}
impl BoCai {
    /// Tệp này có phải là bộ cài không
    pub fn mo(tep: &Path) -> Option<BoCai> {
        let (mut z, dau) = goi::goi_kem(tep)?;
        let nang = dau + (0..z.len()).filter_map(|i| z.by_index_raw(i).ok().map(|f| f.size())).sum::<u64>();
        Some(BoCai { goi: goi::ke(&mut z)?, nang, tep: tep.into() })
    }
    /// Bung app vào chỗ. Đã có bản khác thì chỉ thay những phần đã đổi. `tien` nhận số từ 0 tới 1 và trả về false
    /// khi muốn dừng; dừng thì hàm trả về false và app cũ (nếu có) còn nguyên.
    pub fn cai(&self, app: &Path, ngoai_man: bool, tien: &mut dyn FnMut(f32) -> bool) -> Result<bool, String> {
        let dia = |e: io::Error| loi_dia(&e);
        fs::create_dir_all(app).map_err(dia)?;
        if crate::trong_may::con_trong(app).is_some_and(|c| c < self.nang + (100 << 20)) {
            return Err(format!("Ổ đĩa sắp đầy, cần trống chừng {} MB", (self.nang >> 20) + 100));
        }
        let moi = app.join("moi");
        goi::xoa(&moi).map_err(dia)?;
        let thieu = self.goi.thieu(app);
        let (mut z, dau) = goi::goi_kem(&self.tep).ok_or("Bộ cài bị thiếu, tải lại giúp mình")?;
        let phan = |p: &Path| -> Option<PathBuf> {
            let p = p.strip_prefix(goi::KHO).ok()?;
            let ten = p.components().next()?.as_os_str().to_str()?;
            thieu.iter().any(|t| t == ten).then(|| p.to_path_buf())
        };
        let tong = (0..z.len())
            .filter_map(|i| z.by_index_raw(i).ok().filter(|f| f.name().is_ok_and(|t| phan(Path::new(&*t)).is_some())).map(|f| f.size()))
            .sum::<u64>()
            + dau;
        let mut da = 0u64;
        let mut them = |n: u64| {
            da += n;
            tien(da as f32 / tong.max(1) as f32)
        };
        let xong = goi::bung(&mut z, &moi, phan, &mut them).and_then(|co| {
            if !co {
                return Ok(false);
            }
            // tệp chạy của app chính là phần đầu của bộ cài, trước gói zip
            fs::create_dir_all(moi.join("app"))?;
            let mut f = io::Read::take(fs::File::open(&self.tep)?, dau);
            let n = io::copy(&mut f, &mut fs::File::create(moi.join("app").join(goi::EXE))?)?;
            if n != dau {
                return Err(io::Error::other("bộ cài bị thiếu"));
            }
            let doi = |p: &Path| (p == Path::new(goi::GIAY_PHEP)).then(|| p.to_path_buf());
            goi::bung(&mut z, &moi.join("app"), doi, &mut |_| true)?;
            Ok(them(dau))
        });
        match xong {
            Ok(true) => {}
            Ok(false) => {
                goi::xoa(&moi).map_err(dia)?;
                let _ = fs::remove_dir(app);
                return Ok(false);
            }
            Err(e) => {
                let _ = goi::xoa(&moi);
                return Err(loi_dia(&e));
            }
        }
        goi::xep_hang(app, &self.goi).map_err(dia)?;
        goi::ap_dung(app).map_err(dia)?;
        goi::don_cu(app);
        dat_loi_tat(app, ngoai_man);
        ghi_so(app, &self.goi.ban);
        Ok(true)
    }
}

// ---------- gỡ ----------
/// Những gì đang có trên máy, để người dùng biết gỡ là mất gì
#[derive(Clone, Default, Debug, PartialEq)]
pub struct DangCo {
    pub app: u64,
    /// số video đang sửa dở, đã lưu trong app
    pub du_an: usize,
    pub co_khoa: bool,
    /// AI trong máy
    pub ai: u64,
    /// mọi dữ liệu khác của app
    pub khac: u64,
    /// video đã xuất: số tệp và dung lượng
    pub phim: usize,
    pub phim_nang: u64,
}
fn nang(p: &Path) -> u64 {
    match fs::symlink_metadata(p) {
        Ok(m) if m.is_dir() => fs::read_dir(p).into_iter().flatten().flatten().map(|f| nang(&f.path())).sum(),
        Ok(m) if m.is_file() => m.len(),
        _ => 0,
    }
}
/// Những tệp app đã xuất trong thư mục Video. Tệp người dùng tự chép vào mà không phải loại này thì không đụng tới.
fn phim_da_xuat(d: &Path) -> Vec<PathBuf> {
    let co = |p: &Path| {
        let duoi = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        p.is_file() && matches!(duoi.as_str(), "mp4" | "srt" | "png")
    };
    fs::read_dir(d).into_iter().flatten().flatten().map(|f| f.path()).filter(|p| co(p)).collect()
}
pub fn dang_co(app: &Path, du_lieu: &Path, phim: &Path) -> DangCo {
    let p = phim_da_xuat(phim);
    let ai = nang(&du_lieu.join("ai"));
    let ten = |f: &fs::DirEntry| f.file_name().to_string_lossy().ends_with(".muc.json");
    DangCo {
        app: nang(app),
        du_an: fs::read_dir(du_lieu.join("du_an")).into_iter().flatten().flatten().filter(ten).count(),
        co_khoa: crate::khoa::co(du_lieu),
        ai,
        khac: nang(du_lieu).saturating_sub(ai),
        phim: p.len(),
        phim_nang: p.iter().map(|p| nang(p)).sum(),
    }
}
/// Xoá mọi thứ app nhớ: video đang sửa, khoá AI, AI trong máy, cài đặt. Chỉ đụng tới thư mục dữ liệu của app.
pub fn xoa_du_lieu(du_lieu: &Path) -> Result<(), String> {
    // chỉ xoá cả thư mục khi chắc chắn đó là chỗ của app
    if !(du_lieu.is_absolute() && du_lieu.components().count() > 2) {
        return Err("Chỗ để dữ liệu của app hơi lạ nên mình không xoá".into());
    }
    goi::xoa(du_lieu).map_err(|e| format!("Chưa xoá hết được dữ liệu. {}", loi_dia(&e)))
}
pub fn xoa_phim(phim: &Path) -> Result<(), String> {
    for p in phim_da_xuat(phim) {
        goi::xoa(&p).map_err(|e| format!("Chưa xoá được «{}». {}", p.display(), loi_dia(&e)))?;
    }
    // thư mục còn tệp khác của người dùng thì để lại
    let _ = fs::remove_dir(phim);
    Ok(())
}
/// Gỡ app và mọi dữ liệu của nó. `phim` là thư mục video đã xuất, chỉ đưa vào khi người dùng muốn xoá luôn.
/// Tệp đang chạy được dời sang thư mục tạm; trả về chỗ mới của nó để dọn nốt sau khi tắt.
pub fn go(app: &Path, du_lieu: &Path, phim: Option<&Path>) -> Result<Option<PathBuf>, String> {
    if let Some(p) = phim {
        xoa_phim(p)?;
    }
    if du_lieu.exists() {
        xoa_du_lieu(du_lieu)?;
    }
    xoa_loi_tat();
    let dia = |e: io::Error| format!("Chưa gỡ hết được app. {}", loi_dia(&e));
    // đang đứng trong thư mục nào thì Windows không cho xoá thư mục đó
    let _ = std::env::set_current_dir(std::env::temp_dir());
    // chỉ xoá đúng những gì bộ cài đã đặt vào
    for t in [goi::KHO, "moi", "cu", goi::GIAY_PHEP] {
        goi::xoa(&app.join(t)).map_err(dia)?;
    }
    let exe = app.join(goi::EXE);
    let dang_chay = std::env::current_exe().is_ok_and(|e| cung_tep(&e, &exe));
    let con = if dang_chay {
        // Windows cho đổi tên tệp đang chạy nhưng chỉ trong cùng một ổ đĩa
        let ten = format!("xuong-video-go-{}.exe", std::process::id());
        let tam = std::env::temp_dir().join(&ten);
        let gan = app.parent().unwrap_or(app).join(&ten);
        let cho = fs::rename(&exe, &tam).map(|_| tam).or_else(|_| fs::rename(&exe, &gan).map(|_| gan));
        Some(cho.map_err(dia)?)
    } else {
        goi::xoa(&exe).map_err(dia)?;
        None
    };
    goi::xoa(&app.join(goi::TEP)).map_err(dia)?;
    xoa_so();
    let _ = fs::remove_dir(app);
    Ok(con)
}
fn cung_tep(a: &Path, b: &Path) -> bool {
    matches!((fs::canonicalize(a), fs::canonicalize(b)), (Ok(a), Ok(b)) if a == b)
}
/// Dọn nốt tệp chạy đã dời sang thư mục tạm. Một chương trình không tự xoá mình khi đang chạy được,
/// nên nhờ Windows xoá sau khi app tắt.
pub fn don_tep_cuoi(tam: &Path) {
    #[cfg(windows)]
    if let (Some(d), Some(t)) = (tam.parent(), tam.file_name().and_then(|t| t.to_str())) {
        use std::os::windows::process::CommandExt;
        const KHONG_CUA_SO: u32 = 0x0800_0000;
        // còn ai giữ app vừa tắt (như cửa sổ Cài đặt của Windows) thì chưa xoá được, nên mỗi giây thử lại một lần
        let lenh = format!("/d /c \"for /l %i in (1,1,90) do if exist {t} del /f /q {t} & ping -n 2 127.0.0.1 >nul\"");
        let _ = std::process::Command::new("cmd.exe").raw_arg(lenh).current_dir(d).creation_flags(KHONG_CUA_SO).spawn();
    }
    #[cfg(not(windows))]
    let _ = fs::remove_file(tam);
}

// ---------- biểu tượng ngoài màn hình và trong menu Start ----------
#[cfg(windows)]
fn loi_tat() -> [Option<PathBuf>; 2] {
    use windows_sys::Win32::UI::Shell::{FOLDERID_Desktop, FOLDERID_Programs};
    [&FOLDERID_Programs, &FOLDERID_Desktop]
        .map(|d| crate::he::thu_muc_quen(d).map(|d| d.join(format!("{}.lnk", crate::TEN))))
}
#[cfg(windows)]
fn dat_loi_tat(app: &Path, ngoai_man: bool) {
    use windows::{
        core::{Interface, HSTRING},
        Win32::{
            System::Com::{CoCreateInstance, CoInitializeEx, IPersistFile, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED},
            UI::Shell::{IShellLinkW, ShellLink},
        },
    };
    let exe = app.join(goi::EXE);
    let tao = |lnk: &Path| -> windows::core::Result<()> {
        // SAFETY: gọi COM đúng thứ tự trên một luồng, mọi chuỗi sống tới hết lời gọi
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            l.SetPath(&HSTRING::from(exe.as_path()))?;
            l.SetWorkingDirectory(&HSTRING::from(app))?;
            l.SetIconLocation(&HSTRING::from(exe.as_path()), 0)?;
            l.SetDescription(&HSTRING::from("Làm video từ một câu"))?;
            l.cast::<IPersistFile>()?.Save(&HSTRING::from(lnk), true)
        }
    };
    let [menu, man] = loi_tat();
    for l in menu.into_iter().chain(man.filter(|_| ngoai_man)) {
        let _ = tao(&l);
    }
}
#[cfg(windows)]
fn xoa_loi_tat() {
    for l in loi_tat().into_iter().flatten() {
        let _ = goi::xoa(&l);
    }
}
#[cfg(not(windows))]
fn dat_loi_tat(_: &Path, _: bool) {}
#[cfg(not(windows))]
fn xoa_loi_tat() {}

// ---------- mục «Xưởng video» trong Cài đặt > Ứng dụng của Windows ----------
#[cfg(windows)]
const SO: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\XuongVideo";
/// Ghi vào sổ của Windows để gỡ app được từ phần Cài đặt. Gọi lại sau mỗi lần cập nhật cho đúng số bản.
#[cfg(windows)]
pub fn ghi_so(app: &Path, ban: &str) {
    use crate::he::rong;
    use windows_sys::Win32::System::Registry::{RegSetKeyValueW, HKEY_CURRENT_USER, REG_DWORD, REG_SZ};
    let exe = app.join(goi::EXE).display().to_string();
    let chu = |ten: &str, gt: &str| {
        let (k, t, v) = (rong(SO), rong(ten), rong(gt));
        // SAFETY: các chuỗi kết thúc bằng 0, cỡ dữ liệu tính bằng byte và gồm cả số 0 cuối
        unsafe {
            RegSetKeyValueW(HKEY_CURRENT_USER, k.as_ptr(), t.as_ptr(), REG_SZ, v.as_ptr().cast(), v.len() as u32 * 2);
        }
    };
    let so = |ten: &str, gt: u32| {
        let (k, t) = (rong(SO), rong(ten));
        // SAFETY: như trên, dữ liệu là một số 4 byte sống tới hết lời gọi
        unsafe {
            RegSetKeyValueW(HKEY_CURRENT_USER, k.as_ptr(), t.as_ptr(), REG_DWORD, (&raw const gt).cast(), 4);
        }
    };
    chu("DisplayName", crate::TEN);
    chu("DisplayVersion", ban);
    chu("Publisher", crate::TEN);
    chu("DisplayIcon", &exe);
    chu("InstallLocation", &app.display().to_string());
    chu("UninstallString", &format!("\"{exe}\" --go"));
    chu("QuietUninstallString", &format!("\"{exe}\" --go --im"));
    so("EstimatedSize", (nang(app) >> 10) as u32);
    so("NoModify", 1);
    so("NoRepair", 1);
}
#[cfg(windows)]
fn xoa_so() {
    use windows_sys::Win32::System::Registry::{RegDeleteTreeW, HKEY_CURRENT_USER};
    let k = crate::he::rong(SO);
    // SAFETY: chuỗi kết thúc bằng 0; chỉ xoá đúng mục của app
    unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, k.as_ptr()) };
}
#[cfg(not(windows))]
pub fn ghi_so(_: &Path, _: &str) {}
#[cfg(not(windows))]
fn xoa_so() {}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::goi::{thu::*, EXE, GIAY_PHEP, TEP};

    fn bo_cai(p: &Path, g: &Goi) {
        let k = serde_json::to_vec(g).unwrap();
        let mut ds: Vec<(String, Vec<u8>)> = vec![(TEP.into(), k), (GIAY_PHEP.into(), "giấy phép".into())];
        for t in g.phan.keys().filter(|t| *t != "app") {
            ds.push((format!("kho/{t}/a.txt"), format!("{t} {}", g.ban).into_bytes()));
        }
        let ds: Vec<(&str, &[u8])> = ds.iter().map(|(a, b)| (a.as_str(), b.as_slice())).collect();
        nen(p, format!("exe {}", g.ban).as_bytes(), &ds);
    }
    fn doc(p: PathBuf) -> String {
        fs::read_to_string(p).unwrap_or_default()
    }

    #[test]
    fn cai_moi_cai_de_roi_go() {
        let d = thu_muc("cai");
        let (app, dl, phim) = (d.join("Programs/XuongVideo"), d.join("XuongVideo"), d.join("Video/Xưởng video"));
        bo_cai(&d.join("cai1.exe"), &goi("0.3.0", &[("app", "1"), ("giong", "g1"), ("mau", "m1")]));
        let b = BoCai::mo(&d.join("cai1.exe")).unwrap();
        assert_eq!((ban_da_cai(&app), b.goi.ban.as_str()), (None, "0.3.0"));
        // bấm dừng giữa chừng thì không để lại gì
        assert_eq!(b.cai(&app, true, &mut |_| false), Ok(false));
        assert!(!app.exists());
        let mut cuoi = 0.0;
        assert_eq!(
            b.cai(&app, true, &mut |x| {
                assert!(x >= cuoi && x <= 1.0);
                cuoi = x;
                true
            }),
            Ok(true)
        );
        assert_eq!((cuoi, ban_da_cai(&app).as_deref()), (1.0, Some("0.3.0")));
        assert_eq!((doc(app.join(EXE)), doc(app.join(GIAY_PHEP))), ("exe 0.3.0".into(), "giấy phép".into()));
        assert_eq!(doc(app.join("kho/giong/a.txt")), "giong 0.3.0");
        assert!(!app.join("moi").exists() && !app.join("cu").exists());
        // cài đè bản mới: phần không đổi giữ nguyên
        bo_cai(&d.join("cai2.exe"), &goi("0.3.1", &[("app", "2"), ("giong", "g1"), ("mau", "m2")]));
        assert_eq!(BoCai::mo(&d.join("cai2.exe")).unwrap().cai(&app, false, &mut |_| true), Ok(true));
        assert_eq!(ban_da_cai(&app).as_deref(), Some("0.3.1"));
        assert_eq!((doc(app.join("kho/giong/a.txt")), doc(app.join("kho/mau/a.txt"))), ("giong 0.3.0".into(), "mau 0.3.1".into()));

        // dữ liệu của người dùng
        for (t, b) in [("du_an/a1.json", "{}"), ("du_an/a1.muc.json", "{}"), ("ai/mo_hinh.gguf", "12345"), ("nho.json", "{}")] {
            let p = dl.join(t);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, b).unwrap();
        }
        fs::write(dl.join("ai_config.json"), r#"{"api_keys":{"gemini":"abc"}}"#).unwrap();
        fs::create_dir_all(&phim).unwrap();
        for t in ["Mèo.mp4", "Mèo.srt", "ghi chú của tôi.docx"] {
            fs::write(phim.join(t), "123").unwrap();
        }
        fs::write(app.join("tệp của tôi.txt"), "giữ lại").unwrap();
        let c = dang_co(&app, &dl, &phim);
        assert_eq!((c.du_an, c.co_khoa, c.ai, c.phim, c.phim_nang), (1, true, 5, 2, 6));

        // gỡ mà giữ video đã xuất
        assert_eq!(go(&app, &dl, None), Ok(None));
        assert!(!dl.exists() && !app.join(EXE).exists() && !app.join(goi::KHO).exists() && !app.join(TEP).exists());
        assert_eq!(doc(app.join("tệp của tôi.txt")), "giữ lại", "tệp lạ trong thư mục app thì không đụng tới");
        assert_eq!(phim_da_xuat(&phim).len(), 2);
        // cài lại rồi gỡ, lần này xoá luôn video
        fs::remove_file(app.join("tệp của tôi.txt")).unwrap();
        assert_eq!(b.cai(&app, true, &mut |_| true), Ok(true));
        assert_eq!(go(&app, &dl, Some(&phim)), Ok(None));
        assert!(!app.exists());
        assert_eq!(fs::read_dir(&phim).unwrap().count(), 1, "chỉ còn tệp ghi chú của người dùng");
        fs::remove_dir_all(&d).unwrap();
    }
    #[test]
    fn khong_xoa_nham_cho() {
        assert!(xoa_du_lieu(Path::new("")).is_err() && xoa_du_lieu(Path::new("/")).is_err());
        assert!(xoa_du_lieu(Path::new("tuong/doi/xa")).is_err());
    }
}
