//! Khoá AI của người dùng. Khoá nằm trong tệp `ai_config.json` ở thư mục dữ liệu trên máy họ,
//! không bao giờ được in ra hay gửi ngược lại cho giao diện.
use serde_json::{json, Value};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

const TEP: &str = "ai_config.json";

#[derive(Clone, Default, PartialEq)]
pub struct Khoa {
    pub gemini: String,
    pub groq: String,
    pub openrouter: String,
    /// Chỉ dùng AI trong máy, không gửi gì ra ngoài
    pub chi_may: bool,
}

/// Nơi app để dữ liệu của người dùng: khoá AI và hồ sơ cửa sổ (trong đó có video đã lưu)
pub fn thu_muc() -> PathBuf {
    let lay = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    if let Some(d) = lay("XUONG_VIDEO_DU_LIEU") {
        return d;
    }
    let nha = lay(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).unwrap_or_else(std::env::temp_dir);
    let goc = if cfg!(windows) {
        lay("LOCALAPPDATA").unwrap_or_else(|| nha.join("AppData").join("Local"))
    } else if cfg!(target_os = "macos") {
        nha.join("Library/Application Support")
    } else {
        lay("XDG_DATA_HOME").unwrap_or_else(|| nha.join(".local/share"))
    };
    goc.join("XuongVideo")
}

/// Lấy khoá trong một tệp cấu hình. Mỗi khoá là một chuỗi, hoặc một danh sách thì lấy cái đầu.
pub fn tu_json(v: &Value) -> Khoa {
    let lay = |ten: &str| {
        let k = &v["api_keys"][ten];
        k.as_str().or_else(|| k.as_array()?.first()?.as_str()).unwrap_or("").trim().to_string()
    };
    Khoa {
        gemini: lay("gemini"),
        groq: lay("groq"),
        openrouter: lay("openrouter"),
        chi_may: v["chi_ai_trong_may"] == true,
    }
}
fn doc_tep(f: &Path) -> Option<Value> {
    // Notepad hay ghi thêm dấu BOM ở đầu tệp
    serde_json::from_str(fs::read_to_string(f).ok()?.trim_start_matches('\u{feff}')).ok()
}
/// Khoá đã lưu; chưa có thì thử tệp `ai_config.json` đặt cạnh app
pub fn doc(du_lieu: &Path) -> Khoa {
    let k = doc_tep(&du_lieu.join(TEP)).map(|v| tu_json(&v));
    let canh = || {
        let f = std::env::current_exe().ok()?.parent()?.join(TEP);
        doc_tep(&f).map(|v| tu_json(&v))
    };
    k.or_else(canh).unwrap_or_default()
}
/// Ghi khoá, giữ nguyên những mục khác đang có trong tệp
pub fn ghi(du_lieu: &Path, k: &Khoa) -> io::Result<()> {
    fs::create_dir_all(du_lieu)?;
    let f = du_lieu.join(TEP);
    let mut v = doc_tep(&f).filter(Value::is_object).unwrap_or(json!({}));
    if !v["api_keys"].is_object() {
        v["api_keys"] = json!({});
    }
    for (ten, k) in [("gemini", &k.gemini), ("groq", &k.groq), ("openrouter", &k.openrouter)] {
        v["api_keys"][ten] = json!(k);
    }
    v["chi_ai_trong_may"] = json!(k.chi_may);
    let moi = f.with_extension("moi");
    fs::write(&moi, serde_json::to_string_pretty(&v).unwrap_or_default())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&moi, fs::Permissions::from_mode(0o600))?;
    }
    fs::rename(&moi, &f)
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn ghi_roi_doc() {
        let d = std::env::temp_dir().join(format!("xuong_khoa_{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        fs::write(
            d.join(TEP),
            "\u{feff}{\"mau\": \"x\", \"api_keys\": {\"gemini\": [\" a \", \"b\"], \"khac\": \"giữ\"}}",
        )
        .unwrap();
        let mut k = doc(&d);
        assert_eq!((k.gemini.as_str(), k.groq.as_str()), ("a", ""));
        k.groq = "g".into();
        k.chi_may = true;
        ghi(&d, &k).unwrap();
        assert!(doc(&d) == k);
        let v = doc_tep(&d.join(TEP)).unwrap();
        assert_eq!(v["mau"], "x");
        assert_eq!(v["api_keys"]["khac"], "giữ");
        fs::remove_dir_all(&d).unwrap();
    }
}
