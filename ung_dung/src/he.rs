//! Những việc nhờ Windows làm hộ: mở link, mở tệp, mở thư mục, báo một câu khi chưa có cửa sổ, giữ cho app chỉ chạy một bản.
use std::path::Path;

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

/// Giữ chỗ: app đang mở rồi thì đưa cửa sổ đó lên trước và trả về false
#[cfg(windows)]
pub fn mot_ban(du_lieu: &Path) -> bool {
    use windows_sys::Win32::{
        Foundation::{GetLastError, ERROR_ALREADY_EXISTS},
        System::Threading::CreateMutexW,
        UI::WindowsAndMessaging::{FindWindowW, IsIconic, SetForegroundWindow, ShowWindow, SW_RESTORE},
    };
    // mỗi thư mục dữ liệu một bản, để bản chạy thử không vướng bản đang dùng
    let ten = rong(format!("Local\\xuong-video-{:08x}", loi::nhip::bam_chu(&du_lieu.to_string_lossy())));
    // SAFETY: chuỗi kết thúc bằng 0; khoá này giữ tới khi app tắt nên không đóng tay nắm
    unsafe {
        CreateMutexW(std::ptr::null(), 0, ten.as_ptr());
        if GetLastError() != ERROR_ALREADY_EXISTS {
            return true;
        }
        let t = rong(crate::TEN);
        let w = FindWindowW(std::ptr::null(), t.as_ptr());
        if !w.is_null() {
            if IsIconic(w) != 0 {
                ShowWindow(w, SW_RESTORE);
            }
            SetForegroundWindow(w);
        }
    }
    false
}
#[cfg(not(windows))]
pub fn mot_ban(_: &Path) -> bool {
    true
}
