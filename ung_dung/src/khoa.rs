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
    /// FPT có thể cấp mỗi khoá cho một AI, nên giữ được nhiều khoá
    pub fpt: Vec<String>,
    pub zai: String,
    /// Chỉ dùng AI trong máy, không gửi gì ra ngoài
    pub chi_may: bool,
    /// Con người dùng muốn gọi trước, dạng «nơi/mã». Trống là để app tự chọn.
    pub dung_truoc: String,
}
impl Khoa {
    /// Các khoá của một nơi trong phần tự tìm AI. Nơi không cần khoá, hoặc chưa có khoá, thì trống.
    pub fn cua(&self, noi: &str) -> Vec<&str> {
        match noi {
            "openrouter" => vec![self.openrouter.as_str()],
            "zai" => vec![self.zai.as_str()],
            "fpt" => self.fpt.iter().map(String::as_str).collect(),
            _ => vec![],
        }
        .into_iter()
        .filter(|k| !k.is_empty())
        .collect()
    }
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

/// Máy này đã nối khoá nào chưa
pub fn co(du_lieu: &Path) -> bool {
    let k = doc(du_lieu);
    let mot = [&k.gemini, &k.groq, &k.openrouter, &k.zai].iter().any(|x| !x.is_empty());
    mot || !k.fpt.is_empty()
}
/// Lấy khoá trong một tệp cấu hình. Mỗi khoá là một chuỗi, hoặc một danh sách thì lấy cái đầu.
pub fn tu_json(v: &Value) -> Khoa {
    let nhieu = |ten: &str| -> Vec<String> {
        let k = &v["api_keys"][ten];
        let ds = k.as_array().map_or_else(|| vec![k], |a| a.iter().collect());
        ds.into_iter().filter_map(Value::as_str).map(|k| k.trim().to_string()).filter(|k| !k.is_empty()).collect()
    };
    let lay = |ten: &str| nhieu(ten).into_iter().next().unwrap_or_default();
    Khoa {
        gemini: lay("gemini"),
        groq: lay("groq"),
        openrouter: lay("openrouter"),
        fpt: nhieu("fpt"),
        zai: lay("zai"),
        chi_may: v["chi_ai_trong_may"] == true,
        dung_truoc: v["ai_dung_truoc"].as_str().unwrap_or("").to_string(),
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
    for (ten, k) in [("gemini", &k.gemini), ("groq", &k.groq), ("openrouter", &k.openrouter), ("zai", &k.zai)] {
        v["api_keys"][ten] = json!(k);
    }
    v["api_keys"]["fpt"] = json!(k.fpt);
    v["chi_ai_trong_may"] = json!(k.chi_may);
    v["ai_dung_truoc"] = json!(k.dung_truoc);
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
        assert!(k.cua("fpt").is_empty() && k.cua("kilo").is_empty());
        k.groq = "g".into();
        k.fpt = vec!["f1".into(), "f2".into()];
        k.dung_truoc = "fpt/GLM-5.4".into();
        k.chi_may = true;
        ghi(&d, &k).unwrap();
        assert!(doc(&d) == k);
        assert_eq!(k.cua("fpt"), ["f1", "f2"]);
        let v = doc_tep(&d.join(TEP)).unwrap();
        assert_eq!(v["mau"], "x");
        assert_eq!(v["api_keys"]["khac"], "giữ");
        fs::remove_dir_all(&d).unwrap();
    }
}
