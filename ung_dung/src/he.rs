//! Những việc nhờ Windows làm hộ: mở link, mở tệp, mở thư mục, báo một câu khi chưa có cửa sổ, giữ cho app chỉ chạy một bản.
use crate::hang::khoa_an_toan;
use std::{path::Path, sync::Mutex};

#[cfg(windows)]
pub fn rong(s: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    s.as_ref().encode_wide().chain([0]).collect()
}
#[cfg(windows)]
fn mo(viec: &str, gi: &std::ffi::OsStr, them: Option<&str>) -> bool {
    use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
    let (viec, gi, them) = (rong(viec), rong(gi), them.map(rong));
    // SAFETY: các chuỗi đều kết thúc bằng 0 và sống tới hết lời gọi; các tham số khác được phép để trống
    let r = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            viec.as_ptr(),
            gi.as_ptr(),
            them.as_ref().map_or(std::ptr::null(), |t| t.as_ptr()),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    r as usize > 32
}
#[cfg(not(windows))]
fn mo(_: &str, gi: &std::ffi::OsStr, _: Option<&str>) -> bool {
    use std::process::{Command, Stdio};
    let lenh = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    Command::new(lenh).arg(gi).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().is_ok()
}
/// Mở trang bằng trình duyệt mặc định. Chỉ nhận link https, vì link có thể do AI đưa ra.
pub fn mo_ngoai(link: &str) -> bool {
    link.starts_with("https://") && mo("open", link.as_ref(), None)
}
/// Mở tệp hoặc thư mục của chính app bằng phần mềm mặc định
pub fn mo_tep(p: &Path) -> bool {
    p.exists() && mo("open", p.as_os_str(), None)
}
/// Mở thư mục chứa một tệp và chọn sẵn tệp đó
pub fn mo_noi_chua(p: &Path) -> bool {
    if cfg!(windows) && p.exists() {
        return mo("open", "explorer.exe".as_ref(), Some(&format!("/select,\"{}\"", p.display())));
    }
    p.parent().is_some_and(mo_tep)
}

/// Phần dùng được của màn hình chính, đã trừ thanh tác vụ: trái, trên, rộng, cao, tính theo mức phóng chữ của Windows.
/// Chỉ đúng khi cửa sổ sắp mở, vì trước đó Windows chưa coi app là loại tự lo mức phóng.
#[cfg(windows)]
pub fn cho_lam() -> Option<[f32; 4]> {
    use windows_sys::Win32::{
        Foundation::POINT,
        Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint},
        UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI},
    };
    // SAFETY: các chỗ chứa đều nằm trên ngăn xếp và sống tới hết lời gọi, cbSize đã ghi đúng cỡ
    let (r, dpi) = unsafe {
        let m = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let mut t: MONITORINFO = std::mem::zeroed();
        t.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(m, &mut t) == 0 {
            return None;
        }
        let (mut x, mut y) = (0, 0);
        let co = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y) == 0;
        (t.rcWork, if co && x >= 48 { x } else { 96 })
    };
    let k = dpi as f32 / 96.0;
    let (w, h) = ((r.right - r.left) as f32 / k, (r.bottom - r.top) as f32 / k);
    (w >= 320.0 && h >= 240.0).then_some([r.left as f32 / k, r.top as f32 / k, w, h])
}
/// Trên Linux chỉ dùng để thử: giả một màn hình bằng biến `XUONG_VIDEO_MAN_HINH`, dạng «rộng,cao»
#[cfg(not(windows))]
pub fn cho_lam() -> Option<[f32; 4]> {
    let t = std::env::var("XUONG_VIDEO_MAN_HINH").ok()?;
    let (w, h) = t.split_once(',')?;
    Some([0.0, 0.0, w.parse().ok()?, h.parse().ok()?])
}

/// Đường dẫn một thư mục quen của Windows: Video, màn hình chính, menu Start. Người dùng dời đi đâu cũng tìm đúng.
#[cfg(windows)]
pub fn thu_muc_quen(id: &windows_sys::core::GUID) -> Option<std::path::PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::{System::Com::CoTaskMemFree, UI::Shell::SHGetKnownFolderPath};
    // SAFETY: chuỗi Windows trả về kết thúc bằng 0, chép xong mới trả lại bộ nhớ
    unsafe {
        let mut p = std::ptr::null_mut();
        let r = SHGetKnownFolderPath(id, 0, std::ptr::null_mut(), &mut p);
        let d = (r == 0 && !p.is_null()).then(|| {
            let n = (0..).take_while(|i| *p.add(*i) != 0).count();
            std::ffi::OsString::from_wide(std::slice::from_raw_parts(p, n)).into()
        });
        CoTaskMemFree(p.cast());
        d
    }
}

// ---------- mở lại app ----------
/// Chạy một tệp của app rồi thôi, không chờ. Tệp mới chờ app này tắt hẳn rồi mới làm việc.
pub fn chay(tep: &Path, doi_so: &[&str]) -> bool {
    let mut c = std::process::Command::new(tep);
    c.arg(format!("--cho={}", std::process::id())).args(doi_so);
    if let Some(d) = tep.parent() {
        c.current_dir(d);
    }
    c.spawn().is_ok()
}
/// Việc phải làm sau khi cửa sổ đã đóng: mở lại app với những lời dặn này
static VIEC_SAU: Mutex<Option<Vec<&'static str>>> = Mutex::new(None);
/// Đóng cửa sổ rồi mở lại app kèm lời dặn: dùng bản mới, xoá dữ liệu, gỡ app
pub fn tat_roi_mo(ctx: &eframe::egui::Context, doi_so: &[&'static str]) {
    *khoa_an_toan(&VIEC_SAU) = Some(doi_so.to_vec());
    ctx.send_viewport_cmd(eframe::egui::ViewportCommand::Close);
}
/// Người dùng đổi ý, không đóng app nữa
pub fn thoi_tat() {
    *khoa_an_toan(&VIEC_SAU) = None;
}
/// App sắp xoá hết dữ liệu nên đừng lưu gì thêm lúc đóng
pub fn sap_xoa() -> bool {
    khoa_an_toan(&VIEC_SAU).as_ref().is_some_and(|v| v.contains(&"--xoa-du-lieu"))
}
/// Gọi sau khi cửa sổ đã đóng hẳn
pub fn lam_viec_sau() {
    if let (Some(v), Ok(e)) = (khoa_an_toan(&VIEC_SAU).take(), std::env::current_exe()) {
        chay(&e, &v);
    }
}
/// Chờ một chương trình tắt, lâu nhất chừng nửa phút
#[cfg(windows)]
pub fn cho_tat(so: u32) {
    use windows_sys::Win32::{
        Foundation::CloseHandle,
        System::Threading::{OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE},
    };
    // SAFETY: chỉ xin quyền chờ; tay nắm trống nghĩa là chương trình đó đã tắt rồi
    unsafe {
        let h = OpenProcess(PROCESS_SYNCHRONIZE, 0, so);
        if !h.is_null() {
            WaitForSingleObject(h, 30_000);
            CloseHandle(h);
        }
    }
}
#[cfg(not(windows))]
pub fn cho_tat(so: u32) {
    let p = std::path::PathBuf::from(format!("/proc/{so}"));
    // chương trình con mà cha chưa dọn thì vẫn còn trong /proc ở trạng thái Z
    let con = || std::fs::read_to_string(p.join("stat")).is_ok_and(|s| !s.contains(") Z "));
    for _ in 0..300 {
        if !con() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

/// Báo một câu cho người dùng khi chưa có cửa sổ nào
#[cfg(windows)]
pub fn bao(chu: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONINFORMATION, MB_OK, MB_SETFOREGROUND};
    let (chu, ten) = (rong(chu), rong("Xưởng video"));
    // SAFETY: hai chuỗi đều kết thúc bằng 0 và sống tới hết lời gọi
    unsafe {
        MessageBoxW(std::ptr::null_mut(), chu.as_ptr(), ten.as_ptr(), MB_OK | MB_ICONINFORMATION | MB_SETFOREGROUND);
    }
}
#[cfg(not(windows))]
pub fn bao(chu: &str) {
    eprintln!("{chu}");
}

/// Tên khoá giữ chỗ. Mỗi thư mục dữ liệu một bản, để bản chạy thử không vướng bản đang dùng.
#[cfg(windows)]
fn ten_khoa(du_lieu: &Path) -> Vec<u16> {
    rong(format!("Local\\xuong-video-{:08x}", loi::nhip::bam_chu(&du_lieu.to_string_lossy())))
}
/// Cửa sổ chính của app. Phải khớp cả loại cửa sổ (tên winit đặt), vì thư mục «Xưởng video» mở trong Explorer
/// cũng mang đúng tên này.
#[cfg(windows)]
fn cua_so_app() -> Option<windows_sys::Win32::Foundation::HWND> {
    let (loai, ten) = (rong("Window Class"), rong(crate::TEN));
    // SAFETY: hai chuỗi đều kết thúc bằng 0 và sống tới hết lời gọi
    let w = unsafe { windows_sys::Win32::UI::WindowsAndMessaging::FindWindowW(loai.as_ptr(), ten.as_ptr()) };
    (!w.is_null()).then_some(w)
}
/// Giữ chỗ: app đang mở rồi thì đưa cửa sổ đó lên trước và trả về false
#[cfg(windows)]
pub fn mot_ban(du_lieu: &Path) -> bool {
    use windows_sys::Win32::{
        Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS},
        System::Threading::CreateMutexW,
        UI::WindowsAndMessaging::{IsIconic, IsWindowVisible, SetForegroundWindow, ShowWindow, SW_RESTORE},
    };
    let ten = ten_khoa(du_lieu);
    let mut dua_len = None;
    // có khoá mà cửa sổ không hiện: bản kia vừa bấm đóng hoặc vừa bấm mở, chờ xem nó tắt hẳn hay hiện ra
    for _ in 0..100 {
        // SAFETY: chuỗi kết thúc bằng 0; giữ được chỗ thì không đóng tay nắm, để khoá còn tới khi app tắt
        unsafe {
            let h = CreateMutexW(std::ptr::null(), 0, ten.as_ptr());
            if GetLastError() != ERROR_ALREADY_EXISTS {
                return true;
            }
            CloseHandle(h);
            if let Some(w) = cua_so_app().filter(|w| IsWindowVisible(*w) != 0) {
                // vừa bấm X thì cửa sổ còn hiện thêm một chút, nên một giây sau vẫn thấy nó mới là đang mở thật
                let luc = *dua_len.get_or_insert_with(|| {
                    if IsIconic(w) != 0 {
                        ShowWindow(w, SW_RESTORE);
                    }
                    SetForegroundWindow(w);
                    std::time::Instant::now()
                });
                if luc.elapsed().as_secs() >= 1 {
                    return false;
                }
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    false
}
#[cfg(not(windows))]
pub fn mot_ban(_: &Path) -> bool {
    true
}
/// App có đang mở hay không
#[cfg(windows)]
pub fn dang_mo(du_lieu: &Path) -> bool {
    use windows_sys::Win32::{
        Foundation::CloseHandle,
        System::Threading::{OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE},
    };
    let ten = ten_khoa(du_lieu);
    // SAFETY: chuỗi kết thúc bằng 0; tay nắm vừa mở được đóng ngay
    unsafe {
        let h = OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, 0, ten.as_ptr());
        !h.is_null() && CloseHandle(h) != 0
    }
}
#[cfg(not(windows))]
pub fn dang_mo(_: &Path) -> bool {
    false
}
/// Nhờ app đang mở đóng lại, như khi người dùng bấm dấu X, rồi chờ nó tắt. Trả về false nếu nó chưa chịu tắt.
pub fn dong_app(du_lieu: &Path) -> bool {
    #[cfg(windows)]
    if let Some(w) = cua_so_app() {
        use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};
        // SAFETY: chỉ gửi một lời nhắn, cửa sổ vừa đóng mất thì lời nhắn bị bỏ qua
        unsafe { PostMessageW(w, WM_CLOSE, 0, 0) };
    }
    for _ in 0..80 {
        if !dang_mo(du_lieu) {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    false
}
