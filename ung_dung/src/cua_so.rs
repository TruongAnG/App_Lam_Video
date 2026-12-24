//! Mở cửa sổ app bằng Edge hoặc Chrome có sẵn trên máy, không kèm thanh địa chỉ.
//! App cần trình duyệt nhân Chromium để đóng gói MP4, nên chỉ khi không thấy cái nào mới mở bằng trình duyệt mặc định.
use std::{
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
};

/// Những chỗ Edge, Chrome, Cốc Cốc, Brave hay nằm
fn noi_co_the() -> Vec<PathBuf> {
    let mut v = vec![];
    if cfg!(windows) {
        const DS: [&str; 4] = [
            "Microsoft/Edge/Application/msedge.exe",
            "Google/Chrome/Application/chrome.exe",
            "CocCoc/Browser/Application/browser.exe",
            "BraveSoftware/Brave-Browser/Application/brave.exe",
        ];
        let goc = ["ProgramFiles(x86)", "ProgramFiles", "ProgramW6432", "LOCALAPPDATA"];
        for d in DS {
            v.extend(goc.iter().filter_map(std::env::var_os).map(|g| PathBuf::from(g).join(d)));
        }
    } else if cfg!(target_os = "macos") {
        for t in ["Google Chrome", "Microsoft Edge", "Brave Browser"] {
            v.push(format!("/Applications/{t}.app/Contents/MacOS/{t}").into());
        }
    } else {
        let duong = std::env::var_os("PATH").unwrap_or_default();
        for t in
            ["google-chrome-stable", "google-chrome", "microsoft-edge", "chromium", "chromium-browser", "brave-browser"]
        {
            v.extend(std::env::split_paths(&duong).map(|d| d.join(t)));
        }
    }
    v
}
/// Trình duyệt nhân Chromium có trên máy
pub fn tim() -> Option<PathBuf> {
    noi_co_the().into_iter().find(|p| p.is_file())
}
/// Mở cửa sổ app. Trả về tiến trình trình duyệt nếu mở được cửa sổ riêng.
pub fn mo(link: &str, du_lieu: &Path) -> Option<Child> {
    let rieng = std::env::var_os("XUONG_VIDEO_TRINH_DUYET").map(PathBuf::from).filter(|p| p.is_file());
    let con = rieng.or_else(tim).and_then(|p| {
        Command::new(p)
            .arg(format!("--app={link}"))
            .arg(format!("--user-data-dir={}", du_lieu.join("cua_so").display()))
            .args([
                "--window-size=1440,900",
                "--no-first-run",
                "--no-default-browser-check",
                "--disable-background-mode",
                "--disable-sync",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .ok()
    });
    if con.is_none() {
        mo_ngoai(link);
    }
    con
}

#[cfg(windows)]
fn rong(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
/// Mở link bằng trình duyệt mặc định
#[cfg(windows)]
pub fn mo_ngoai(link: &str) -> bool {
    use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
    let (viec, link) = (rong("open"), rong(link));
    // SAFETY: hai chuỗi đều kết thúc bằng 0 và sống tới hết lời gọi; các tham số khác được phép để trống
    let r = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            viec.as_ptr(),
            link.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    r as usize > 32
}
#[cfg(not(windows))]
pub fn mo_ngoai(link: &str) -> bool {
    let lenh = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    Command::new(lenh).arg(link).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().is_ok()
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
