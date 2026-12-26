//! Tự đi tìm AI mạnh đang cho dùng miễn phí. App chỉ hỏi những nơi công bố chính thức là cho dùng không mất tiền,
//! lấy danh sách họ đang có, cho mỗi con viết thử một kịch bản ngắn, rồi để vài con chấm chéo mà không biết bài nào của
//! ai. Con điểm cao và trả lời nhanh thì được dùng trước.
use crate::ai::{doc_dap, khoa_an_toan, Hoi, Loi};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed},
        Mutex,
    },
    thread,
    time::{Duration, Instant, SystemTime},
};
use ureq::Agent;

/// Một nơi cho dùng AI
pub struct NoiCho {
    pub ma: &'static str,
    pub ten: &'static str,
    /// Số lượt mỗi phút cho mỗi mô hình khi không có khoá; 0 là hãng không nói theo phút
    phut: usize,
}
/// OVHcloud và Kilo cho hỏi không cần tài khoản; OpenRouter cần khoá, nhưng khoá lấy miễn phí
pub const CAC_NOI: &[NoiCho] = &[
    NoiCho { ma: "ovh", ten: "OVHcloud", phut: 2 },
    NoiCho { ma: "kilo", ten: "Kilo", phut: 0 },
    NoiCho { ma: "openrouter", ten: "OpenRouter", phut: 20 },
];
fn noi_cho(ma: &str) -> &'static NoiCho {
    CAC_NOI.iter().find(|n| n.ma == ma).unwrap_or(&CAC_NOI[0])
}

/// Một AI tìm được
#[derive(Clone, Debug, PartialEq)]
pub struct Con {
    pub noi: &'static str,
    /// Mã để gọi, và tên để người đọc
    pub ma: String,
    pub ten: String,
    pub manh: i32,
    /// Số token tối đa đọc vào và viết ra
    vao: u64,
    ra: u64,
    pub anh: bool,
    /// Kết quả thử: số giây, trả lời có đạt không
    pub thu: Option<(f32, bool)>,
    /// Điểm bài viết thử, 1 tới 10, do các AI chấm chéo cho nhau
    pub diem: Option<f32>,
}
impl Con {
    fn khoa(&self) -> String {
        format!("{}/{}", self.noi, self.ma)
    }
    /// Sức viết trên thang 100: lấy điểm chấm chéo, chưa được chấm thì đoán theo tên
    fn suc(&self) -> f32 {
        self.diem.map_or(self.manh.min(70) as f32, |d| d * 10.0)
    }
    /// Thứ tự gọi: con đã thử đạt đứng trước, rồi tới con chưa thử; con chậm bị trừ điểm
    fn hang(&self) -> (u8, i32) {
        match self.thu {
            Some((g, true)) => (0, ((g - 8.0).max(0.0) * 0.5 - self.suc()) as i32),
            None => (1, -self.manh),
            Some((_, false)) => (2, -self.manh),
        }
    }
}

/// Sức mạnh đoán từ tên: cỡ mô hình là chính, đời mới được cộng, bản rút gọn bị trừ.
/// Danh sách của các hãng thay đổi luôn nên app không ghi cứng tên nào.
fn manh(ma: &str) -> i32 {
    let t = ma.to_lowercase();
    // cỡ lớn nhất ghi trong tên, tính bằng tỉ tham số: «397b» trong qwen3.5-397b-a17b
    let co = t
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '.'))
        .filter_map(|x| x.strip_suffix('b')?.trim_start_matches("8x").parse::<f64>().ok())
        .fold(0.0, f64::max);
    const KHONG_GHI_CO: &[(&str, f64)] = &[
        ("kimi", 900.0),
        ("deepseek-v", 650.0),
        ("deepseek-chat", 650.0),
        ("deepseek-r1", 650.0),
        ("glm-5", 700.0),
        ("glm-4", 350.0),
        ("minimax", 230.0),
        ("mistral-large", 300.0),
        ("mistral-medium", 120.0),
        ("mistral-small", 24.0),
        ("maverick", 400.0),
        ("scout", 109.0),
        ("nemotron-3-ultra", 550.0),
        ("super", 120.0),
        ("ernie", 200.0),
        ("mimo", 300.0),
        ("step-", 200.0),
        ("longcat", 200.0),
        ("grok", 300.0),
        ("auto", 60.0),
    ];
    let co = if co > 0.0 { co } else { KHONG_GHI_CO.iter().find(|x| t.contains(x.0)).map_or(20.0, |x| x.1) };
    let mut d = 10.0 * co.clamp(1.0, 700.0).log2();
    for (k, c) in [
        ("qwen3.", 10.0),
        ("qwen4", 14.0),
        ("gemma-4", 14.0),
        ("deepseek-v4", 10.0),
        ("glm-5", 8.0),
        ("kimi", 6.0),
        ("gpt-oss", 4.0),
        ("llama-3", -10.0),
        ("llama-3_", -2.0),
        ("qwen2", -14.0),
        ("mixtral", -25.0),
        ("mistral-7b", -15.0),
        ("nemo-", -8.0),
        ("distill", -14.0),
        ("coder", -12.0),
        ("code", -6.0),
        ("-vl", -4.0),
        ("nano", -8.0),
        ("flash", -5.0),
        ("lightning", -8.0),
        ("lite", -10.0),
        ("mini-", -10.0),
        ("tiny", -20.0),
        ("base", -20.0),
        ("uncensored", -30.0),
        ("roleplay", -30.0),
    ] {
        if t.contains(k) {
            d += c;
        }
    }
    d.round() as i32
}
/// Cửa chung tự bốc một con bất kỳ, nên không biết trước hay dở. Chỉ dùng khi các con đã thử đều bận.
fn boc_tham(ma: &str) -> bool {
    ma.contains("auto") || ma.contains("router")
}
/// Tên để người đọc: bỏ tên hãng đứng trước, chữ «free», ngày tháng, chữ Instruct và số tham số hoạt động
fn ten_dep(ma: &str, ten: &str) -> String {
    let bo = |w: &str| {
        let t = w.trim_matches(['(', ')']).to_lowercase();
        matches!(t.as_str(), "free" | "instruct" | "it" | "hf" | "meta")
            || (t.len() >= 4 && t.chars().all(|c| c.is_ascii_digit()))
            || t.strip_prefix('a').and_then(|t| t.strip_suffix('b')).is_some_and(|t| t.parse::<u32>().is_ok())
    };
    let hoa = |w: &str| {
        let t = w.to_uppercase();
        let co = t.ends_with('B') && t.as_bytes()[0].is_ascii_digit();
        if co || matches!(t.as_str(), "GPT" | "OSS" | "VL") {
            t
        } else {
            let mut c = w.chars();
            c.next().map_or(String::new(), |d| d.to_uppercase().collect::<String>() + c.as_str())
        }
    };
    let gon = |s: &str| {
        let s = s.replace("(free)", " ");
        let s = if s.trim().contains(' ') { s } else { s.replace(['-', '_'], " ") };
        s.split_whitespace().filter(|w| !bo(w)).map(hoa).collect::<Vec<_>>().join(" ").replace("GPT OSS", "GPT-OSS")
    };
    // «Hãng: Tên (free)», không có tên thì lấy phần cuối của mã
    let ma_ngan = ma.rsplit('/').next().unwrap_or(ma).split(':').next().unwrap_or(ma);
    let ten = if ten.trim().is_empty() || ten == ma { ma_ngan } else { ten };
    let mut v =
        [ten.rsplit(": ").next().unwrap_or(ten), ten.split(": ").next().unwrap_or(ten), ma].into_iter().map(gon);
    let ten: String = v.find(|s| !s.is_empty()).unwrap_or_else(|| ma.into()).chars().take(48).collect();
    if ten == "Auto" {
        "Kilo Auto".into()
    } else {
        ten
    }
}
/// Lọc danh sách của một nơi: chỉ giữ AI viết chữ, không mất tiền, đủ lớn và đọc được đề bài dài
fn loc(noi: &'static NoiCho, ds: &[Value]) -> Vec<Con> {
    const KHONG: &[&str] = &[
        "embed",
        "bge",
        "whisper",
        "tts",
        "audio",
        "guard",
        "safety",
        "moderation",
        "rerank",
        "stable-diffusion",
        "sdxl",
        "flux",
        "image-",
        "-image",
        "ocr",
        "voice",
        "speech",
        "transcri",
        "translate",
        "bert",
        "yolo",
        "lyria",
        "veo",
        "content-",
        "decide",
        "span-",
        "toolcall",
        "openrouter/free",
        "~",
    ];
    let mien_phi = |m: &Value| {
        if noi.ma == "ovh" {
            return true;
        }
        let khong = |k: &str| match &m["pricing"][k] {
            Value::String(s) => s.parse::<f64>().is_ok_and(|x| x == 0.0),
            v => v.as_f64() == Some(0.0),
        };
        // Kilo ghi rõ con nào miễn phí; có con để giá 0 mà vẫn đòi đăng nhập
        khong("prompt") && khong("completion") && m["isFree"] != false
    };
    let co_loai = |v: &Value, ten: &str, loai: &str| v[ten].as_array().map(|a| a.iter().any(|x| x == loai));
    let mut v: Vec<Con> = ds
        .iter()
        .filter_map(|m| {
            let ma = m["id"].as_str().or_else(|| m["name"].as_str())?.to_string();
            let t = ma.to_lowercase();
            if KHONG.iter().any(|k| t.contains(k)) || !mien_phi(m) || (noi.ma == "openrouter" && !t.ends_with(":free"))
            {
                return None;
            }
            // con chỉ ra ảnh hoặc tiếng thì bỏ
            let kt = &m["architecture"];
            if co_loai(kt, "output_modalities", "text") == Some(false) {
                return None;
            }
            let anh = co_loai(kt, "input_modalities", "image")
                .or_else(|| co_loai(m, "input_modalities", "image"))
                .unwrap_or_else(|| {
                    ["-vl", "mistral-small-3", "gemma-3", "gemma-4", "qwen3.5", "qwen3.6", "qwen3.7", "qwen3.8"]
                        .iter()
                        .any(|k| t.contains(k))
                });
            let so = |ds: &[&Value]| ds.iter().find_map(|x| x.as_u64()).filter(|x| *x > 0);
            let vao = so(&[&m["context_length"], &m["max_model_len"], &m["context_window"]]).unwrap_or(32_000);
            let ra = so(&[
                &m["top_provider"]["max_completion_tokens"],
                &m["max_output_length"],
                &m["max_completion_tokens"],
            ])
            .unwrap_or(vao / 2);
            let manh = manh(&ma);
            (vao >= 16_000 && manh >= 30).then(|| Con {
                noi: noi.ma,
                ten: ten_dep(&ma, m["name"].as_str().unwrap_or("")),
                ma,
                manh,
                vao,
                ra,
                anh,
                thu: None,
                diem: None,
            })
        })
        .collect();
    v.sort_by(|a, b| (-a.manh, a.ma.len(), &a.ma).cmp(&(-b.manh, b.ma.len(), &b.ma)));
    v.dedup_by(|a, b| a.ma == b.ma);
    v.truncate(16);
    v
}

/// Lời hỏi theo khuôn chung mà cả ba nơi đều hiểu. `them` là xin bớt phần nghĩ, nơi nào không chịu thì hỏi lại không kèm.
fn viet(c: &Con, h: &Hoi, them: bool) -> Value {
    let cuoi = h.loi.len().saturating_sub(1);
    let loi: Vec<Value> =
        h.loi
            .iter()
            .enumerate()
            .map(|(i, (nguoi, s))| {
                let vai = if *nguoi { "user" } else { "assistant" };
                if i != cuoi || h.anh.is_empty() {
                    return json!({ "role": vai, "content": s });
                }
                let mut p = vec![json!({ "type": "text", "text": s })];
                p.extend(h.anh.iter().map(
                    |(l, d)| json!({ "type": "image_url", "image_url": { "url": format!("data:{l};base64,{d}") } }),
                ));
                json!({ "role": vai, "content": p })
            })
            .collect();
    let ra = c.ra.min(if h.kho { 16_000 } else { 8_000 }).min((c.vao / 2).max(2_000));
    let mut v = json!({ "model": c.ma, "messages": loi, "max_tokens": ra });
    if them {
        let t = c.ma.to_lowercase();
        let muc = if h.kho { "medium" } else { "low" };
        if c.noi != "ovh" {
            v["reasoning"] = json!({ "effort": muc });
        } else if t.contains("gpt-oss") {
            v["reasoning_effort"] = json!(muc);
        } else if ["qwen3", "glm", "deepseek-v", "nemotron"].iter().any(|k| t.contains(k)) {
            v["chat_template_kwargs"] = json!({ "enable_thinking": false, "thinking": false });
        }
    }
    v
}
/// Phần trả lời, bỏ đoạn AI tự nghĩ nếu nó viết lẫn vào
fn doc_chu(v: &Value) -> (String, bool) {
    let c = &v["choices"][0];
    let chu = c["message"]["content"].as_str().unwrap_or("");
    let chu = chu.rsplit_once("</think>").map_or(chu, |x| x.1).trim();
    (chu.to_string(), c["finish_reason"] == "length")
}
/// Hỏng ở đâu: chỉ con này bận, hay cả nơi này đã hết lượt
#[derive(Debug, PartialEq)]
enum Hong {
    /// Chờ bấy nhiêu giây thì hỏi lại con này được
    Ban(f64),
    /// Con này không dùng được, nghỉ một tiếng
    BoCon,
    /// Cả nơi này không dùng được, nghỉ một tiếng
    BoNoi,
}
fn hieu(noi: &NoiCho, co_khoa: bool, ma: u16, cho: f64, v: &Value) -> Hong {
    let e = &v["error"];
    let chu = format!(
        "{} {} {}",
        e["message"].as_str().or(e.as_str()).unwrap_or(""),
        v["message"].as_str().unwrap_or(""),
        e["code"]
    )
    .to_lowercase();
    match ma {
        429 if chu.contains("promotion_model_limit") || chu.contains("per-day") || chu.contains("per day") => {
            Hong::BoNoi
        }
        // OVHcloud tính lượt theo địa chỉ mạng: bảo chờ hàng giờ là không nhận khách không khoá ở mạng này nữa
        429 if noi.ma == "ovh" && cho > 3600.0 => Hong::BoNoi,
        429 if cho > 120.0 => Hong::BoCon,
        429 => Hong::Ban(if cho > 0.0 {
            cho
        } else if noi.phut == 2 {
            31.0
        } else {
            20.0
        }),
        // «You need to sign in to use this model»: chỉ con này đòi đăng nhập, con khác vẫn dùng được
        401 | 403 if chu.contains("paid_model") || chu.contains("this model") => Hong::BoCon,
        401 | 403 if noi.ma != "openrouter" || !chu.contains("moderation") => Hong::BoNoi,
        402 if co_khoa => Hong::BoNoi,
        500..=599 | 408 => Hong::Ban(20.0),
        _ => Hong::BoCon,
    }
}

const NGHI: Duration = Duration::from_secs(3600);
/// Danh sách cũ hơn một ngày thì tìm lại
const HAN: u64 = 24 * 3600;
const PHUT: Duration = Duration::from_secs(61);
/// Chờ một bài thử lâu nhất bấy nhiêu giây: chậm hơn thì cũng không đáng dùng
const CHO_THU: u64 = 35;
/// Sau chừng này thì không bắt đầu thử thêm con nào nữa
const LAU_NHAT: Duration = Duration::from_secs(60);

#[derive(Default)]
struct So {
    ds: Vec<Con>,
    /// Lúc tìm, tính bằng giây từ 1970
    luc: u64,
    /// Con hoặc nơi đang nghỉ, tới lúc nào
    nghi: HashMap<String, Instant>,
    /// Những lần vừa hỏi, để không vượt số lượt mỗi phút của hãng
    vua: HashMap<String, Vec<Instant>>,
    /// Con trả lời câu gần nhất
    cuoi: String,
}
pub struct TimAi {
    may: Agent,
    noi: Vec<(&'static str, String)>,
    tep: PathBuf,
    so: Mutex<So>,
    dang: AtomicBool,
    /// Tìm tới đâu: đã thử bao nhiêu con trên tổng số
    da: AtomicUsize,
    tong: AtomicUsize,
    /// Đã thử xong, các con đang chấm bài cho nhau
    cham: AtomicBool,
}
fn bay_gio() -> u64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}
fn doc_tep(p: &Path) -> Option<(u64, Vec<Con>)> {
    let v: Value = serde_json::from_str(&fs::read_to_string(p).ok()?).ok()?;
    let ds = v["ds"].as_array()?.iter().filter_map(|c| {
        let chu = |k: &str| c[k].as_str().map(String::from);
        Some(Con {
            noi: CAC_NOI.iter().find(|n| c["noi"] == n.ma)?.ma,
            ma: chu("ma")?,
            ten: chu("ten")?,
            manh: c["manh"].as_i64()? as i32,
            vao: c["vao"].as_u64()?,
            ra: c["ra"].as_u64()?,
            anh: c["anh"] == true,
            thu: c["giay"].as_f64().map(|g| (g as f32, c["dat"] == true)),
            diem: c["diem"].as_f64().map(|d| d as f32),
        })
    });
    Some((v["luc"].as_u64()?, ds.collect()))
}
/// Bài thử: một kịch bản ngắn, đúng việc mà app cần AI làm
const BAI_THU: &str = "Viết kịch bản video ngắn bằng tiếng Việt có dấu, đề tài: vì sao mèo hay gạt đồ xuống đất. Đúng 5 câu, mỗi câu từ 8 tới 20 tiếng, giọng kể tự nhiên, không bịa số liệu. Trả về đúng một khối JSON, không thêm chữ nào khác: {\"cau\":[\"…\",\"…\",\"…\",\"…\",\"…\"]}";
/// Khối JSON trong câu trả lời
fn khoi(chu: &str) -> Option<Value> {
    let (a, b) = chu.find('{').zip(chu.rfind('}')).filter(|(a, b)| a < b)?;
    serde_json::from_str(&chu[a..=b]).ok()
}
/// Đọc bài thử. Bài không đúng khuôn, thiếu dấu hay cụt lủn thì coi như không đạt.
fn doc_bai(chu: &str) -> Option<Vec<String>> {
    let v = khoi(chu)?;
    let cau: Vec<String> =
        v["cau"].as_array()?.iter().filter_map(Value::as_str).map(|c| c.trim().to_string()).collect();
    let dau = |s: &str| {
        s.to_lowercase()
            .chars()
            .filter(|c| "ăâđêôơưàảãáạằẳẵắặầẩẫấậèẻẽéẹềểễếệìỉĩíịòỏõóọồổỗốộờởỡớợùủũúụừửữứựỳỷỹýỵ".contains(*c))
            .count()
    };
    let tieng: usize = cau.iter().map(|c| c.split_whitespace().count()).sum();
    ((4..=7).contains(&cau.len()) && tieng >= 7 * cau.len() && cau.iter().all(|c| dau(c) >= 2)).then_some(cau)
}
/// Đề chấm: gộp mọi bài, chỉ ghi A, B, C để không ai biết bài của ai
fn de_cham(bai: &[(String, Vec<String>)]) -> String {
    let ds: Vec<String> =
        bai.iter().zip('A'..='Z').map(|((_, cau), ten)| format!("Bài {ten}:\n{}", cau.join("\n"))).collect();
    format!(
        "Dưới đây là các kịch bản video ngắn tiếng Việt cùng một đề tài: vì sao mèo hay gạt đồ xuống đất. Chấm điểm từng bài từ 1 tới 10. Tiêu chí: tiếng Việt tự nhiên như người Việt nói, không như máy dịch; ý hợp lý, đúng thực tế; có câu mở đầu cuốn người xem. Bài khá hơn phải được điểm cao hơn, đừng cho mọi bài điểm giống nhau. Trả về đúng một khối JSON, không thêm chữ nào khác: {{\"A\":7,\"B\":4}}\n\n{}",
        ds.join("\n\n")
    )
}
/// Điểm giữa của nhiều giám khảo, nên một người chấm lệch không làm đổi thứ tự
fn diem_giua(phieu: &[Value], ten: char) -> Option<f32> {
    let mut v: Vec<f32> = phieu
        .iter()
        .filter_map(|p| p[ten.to_string()].as_f64())
        .filter(|d| (0.0..=10.0).contains(d))
        .map(|d| d as f32)
        .collect();
    v.sort_by(f32::total_cmp);
    let n = v.len();
    (n > 0).then(|| (v[(n - 1) / 2] + v[n / 2]) / 2.0)
}

/// Kết quả cho một con viết thử
enum Thu {
    /// Mất bao nhiêu giây, và bài viết nếu đạt
    Xong(f32, Option<Vec<String>>),
    /// Đang nghẽn, thử lại sau
    Ban,
    /// Không hỏi được, chưa kết luận gì về con này
    Bo,
}

impl TimAi {
    pub fn moi(may: Agent, noi: Vec<(&'static str, String)>, du_lieu: &Path) -> TimAi {
        let tep = du_lieu.join("ai_mien_phi.json");
        let (luc, ds) = doc_tep(&tep).unwrap_or_default();
        let so = Mutex::new(So { ds, luc, ..Default::default() });
        TimAi { may, noi, tep, so, dang: false.into(), da: 0.into(), tong: 0.into(), cham: false.into() }
    }
    fn goc(&self, noi: &str) -> &str {
        self.noi.iter().find(|n| n.0 == noi).map_or("", |n| n.1.as_str())
    }
    fn con_nghi(so: &So, c: &Con) -> bool {
        let nay = Instant::now();
        [c.noi, &c.khoa()].iter().any(|k| so.nghi.get(*k).is_some_and(|t| *t > nay))
    }
    /// Các con có thể gọi lúc này, con nên gọi trước đứng trước
    fn ds(&self, khoa: &str, anh: bool) -> Vec<Con> {
        let so = khoa_an_toan(&self.so);
        let mut v: Vec<Con> = so
            .ds
            .iter()
            .filter(|c| {
                (c.noi != "openrouter" || !khoa.is_empty()) && (!anh || c.anh) && !matches!(c.thu, Some((_, false)))
            })
            .filter(|c| !Self::con_nghi(&so, c))
            .cloned()
            .collect();
        v.sort_by_key(Con::hang);
        v
    }
    pub fn co(&self, khoa: &str, anh: bool) -> bool {
        !self.ds(khoa, anh).is_empty()
    }
    /// Con sẽ được gọi trước tiên, kèm tên nơi cho dùng
    pub fn dau(&self, khoa: &str) -> Option<(String, &'static str)> {
        self.ds(khoa, false).into_iter().next().map(|c| (c.ten, noi_cho(c.noi).ten))
    }
    pub fn dang_tim(&self) -> bool {
        self.dang.load(Relaxed)
    }
    pub fn tinh_trang(&self, khoa: &str) -> Value {
        let so = khoa_an_toan(&self.so);
        let mut ds: Vec<&Con> = so.ds.iter().filter(|c| c.noi != "openrouter" || !khoa.is_empty()).collect();
        ds.sort_by_key(|c| c.hang());
        let ds: Vec<Value> = ds
            .iter()
            .filter(|c| c.thu.is_some())
            .map(|c| json!({ "ten": c.ten, "noi": noi_cho(c.noi).ten, "giay": c.thu.map(|t| t.0), "dat": c.thu.is_some_and(|t| t.1), "diem": c.diem.unwrap_or(0.0), "nghi": Self::con_nghi(&so, c) }))
            .collect();
        json!({ "ds": ds, "dang": self.dang_tim(), "da": self.da.load(Relaxed), "tong": self.tong.load(Relaxed), "cham": self.cham.load(Relaxed),
            "tuoi": if so.luc == 0 { Value::Null } else { json!(bay_gio().saturating_sub(so.luc)) } })
    }
    /// Còn phải chờ bao nhiêu giây nữa mới được hỏi con này
    fn phai_cho(&self, c: &Con) -> f64 {
        let n = noi_cho(c.noi).phut;
        let mut so = khoa_an_toan(&self.so);
        let v = so.vua.entry(c.khoa()).or_default();
        v.retain(|t| t.elapsed() < PHUT);
        if n == 0 || v.len() < n {
            return 0.0;
        }
        (PHUT.saturating_sub(v[v.len() - n].elapsed())).as_secs_f64().max(0.5)
    }
    /// Hỏi đúng một con, chờ tối đa `han` giây. Trả về phần trả lời, hoặc nó hỏng kiểu gì.
    fn goi(&self, c: &Con, h: &Hoi, khoa: &str, han: u64) -> Result<Result<(String, bool), Hong>, Loi> {
        khoa_an_toan(&self.so).vua.entry(c.khoa()).or_default().push(Instant::now());
        let mut them = true;
        loop {
            let v = viet(c, h, them);
            let kem = v.get("reasoning").is_some()
                || v.get("reasoning_effort").is_some()
                || v.get("chat_template_kwargs").is_some();
            let mut q = self
                .may
                .post(format!("{}/chat/completions", self.goc(c.noi)))
                .header("content-type", "application/json");
            let co_khoa = c.noi == "openrouter";
            if co_khoa {
                q = q.header("authorization", format!("Bearer {khoa}"));
            }
            let q = q.config().timeout_global(Some(Duration::from_secs(han))).build();
            let (ma, cho, r) = doc_dap(q.send(v.to_string()))?;
            // OpenRouter và Kilo có khi báo lỗi trong thân mà mã vẫn là 200
            let ma = if ma == 200 && r["error"].is_object() {
                r["error"]["code"].as_u64().unwrap_or(502) as u16
            } else {
                ma
            };
            if ma == 200 {
                return Ok(Ok(doc_chu(&r)));
            }
            if matches!(ma, 400 | 422) && them && kem {
                them = false;
                continue;
            }
            let hong = hieu(noi_cho(c.noi), co_khoa, ma, cho, &r);
            #[cfg(test)]
            println!(
                "  {} báo {ma}, chờ {cho}, hiểu là {hong:?}: {}",
                c.khoa(),
                r.to_string().chars().take(300).collect::<String>()
            );
            return Ok(Err(hong));
        }
    }
    fn cho_nghi(&self, k: String, bao_lau: Duration) {
        khoa_an_toan(&self.so).nghi.insert(k, Instant::now() + bao_lau);
    }
    /// Hỏi lần lượt các AI miễn phí, mạnh trước. Trả về câu trả lời và tên con đã trả lời.
    pub fn hoi(&self, h: &Hoi, khoa: &str) -> Result<(String, bool, String), Loi> {
        // chừng 2,2 chữ cái tiếng Việt là một token
        let nang = h.loi.iter().map(|x| x.1.chars().count()).sum::<usize>() as u64 * 10 / 22;
        let mut cho = f64::MAX;
        let mut cuoi: Option<Loi> = None;
        let mut goi = 0;
        let mut ds = self.ds(khoa, !h.anh.is_empty());
        if h.soat {
            // người soát nên là con khác với con vừa viết, miễn là không kém hơn nhiều
            let cuoi = khoa_an_toan(&self.so).cuoi.clone();
            let suc = ds.iter().find(|c| c.khoa() == cuoi).map_or(0.0, |c| c.suc());
            ds.sort_by_key(|c| c.khoa() == cuoi || c.suc() + 25.0 < suc);
        }
        for c in ds {
            if nang + 2_000 > c.vao || goi >= 6 {
                continue;
            }
            let k = self.phai_cho(&c);
            if k > 0.0 {
                cho = cho.min(k);
                continue;
            }
            goi += 1;
            match self.goi(&c, h, khoa, 150) {
                Ok(Ok((chu, cut))) if !chu.is_empty() => {
                    khoa_an_toan(&self.so).cuoi = c.khoa();
                    return Ok((chu, cut, c.ten));
                }
                Ok(Ok(_)) => cuoi = Some(Loi::moi("empty_completion", c.ten.clone())),
                Ok(Err(Hong::Ban(g))) => {
                    self.cho_nghi(c.khoa(), Duration::from_secs_f64(g.clamp(1.0, 600.0)));
                    cho = cho.min(g);
                }
                Ok(Err(Hong::BoCon)) => self.cho_nghi(c.khoa(), NGHI),
                Ok(Err(Hong::BoNoi)) => self.cho_nghi(c.noi.into(), NGHI),
                Err(e) if e.ma == "mat_mang" => cuoi = Some(e),
                // chậm quá: nghỉ ít phút, hỏi con khác
                Err(e) => {
                    self.cho_nghi(c.khoa(), Duration::from_secs(300));
                    cuoi = Some(e);
                }
            }
        }
        if cho < f64::MAX {
            return Err(Loi { cho: cho.max(1.0), ..Loi::moi("rate_limited", "AI miễn phí") });
        }
        Err(cuoi.unwrap_or(Loi { het_luot: true, ..Loi::moi("rate_limited", "AI miễn phí") }))
    }

    fn lay_ds(&self, noi: &'static NoiCho, khoa: &str) -> Vec<Con> {
        let mut q = self.may.get(format!("{}/models", self.goc(noi.ma)));
        if noi.ma == "openrouter" {
            if khoa.is_empty() {
                return vec![];
            }
            q = q.header("authorization", format!("Bearer {khoa}"));
        }
        match doc_dap(q.config().timeout_global(Some(Duration::from_secs(25))).build().call()) {
            Ok((200, _, v)) => loc(noi, v["data"].as_array().or_else(|| v.as_array()).map_or(&[][..], |a| a)),
            _ => vec![],
        }
    }
    /// Đi một vòng: lấy danh sách, cho từng con viết thử, chấm chéo, ghi lại kết quả. Đang có vòng khác chạy thì thôi.
    /// `ep` là tìm lại dù danh sách còn mới.
    pub fn tim(&self, khoa: &str, ep: bool) {
        {
            let so = khoa_an_toan(&self.so);
            let moi = bay_gio().saturating_sub(so.luc) < HAN && so.ds.iter().any(|c| matches!(c.thu, Some((_, true))));
            let thieu = !khoa.is_empty() && so.ds.iter().all(|c| c.noi != "openrouter");
            if moi && !ep && !thieu {
                return;
            }
        }
        if self.dang.swap(true, Relaxed) {
            return;
        }
        self.da.store(0, Relaxed);
        self.tong.store(0, Relaxed);
        let mut ds: Vec<Con> = thread::scope(|s| {
            let h: Vec<_> = CAC_NOI.iter().map(|n| s.spawn(move || self.lay_ds(n, khoa))).collect();
            h.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect()
        });
        if !ds.is_empty() {
            ds.sort_by_key(|c| -c.manh);
            {
                // dùng được ngay danh sách mới trong lúc còn đang thử; con đã thử lần trước thì tạm giữ kết quả cũ
                let mut so = khoa_an_toan(&self.so);
                so.nghi.clear();
                for c in &mut ds {
                    if let Some(x) = so.ds.iter().find(|x| x.noi == c.noi && x.ma == c.ma) {
                        (c.thu, c.diem) = (x.thu, x.diem);
                    }
                }
                so.ds = ds.clone();
            }
            // OpenRouter chỉ cho ít lượt mỗi ngày, nên con nào Kilo cũng có thì lấy luôn kết quả bên Kilo
            let trung = |c: &Con| c.noi == "openrouter" && ds.iter().any(|x| x.noi == "kilo" && x.ma == c.ma);
            let mut dem: HashMap<&str, usize> = HashMap::new();
            let chon: Vec<Con> = ds
                .iter()
                .filter(|c| !boc_tham(&c.ma) && !trung(c))
                .filter(|c| {
                    let n = dem.entry(c.noi).or_default();
                    *n += 1;
                    *n <= if c.noi == "openrouter" { 6 } else { 14 }
                })
                .cloned()
                .collect();
            self.tong.store(chon.len(), Relaxed);
            let bat_dau = Instant::now();
            let bai: Mutex<Vec<(f32, String, Vec<String>)>> = Mutex::default();
            // cho từng con trong danh sách viết thử, sáu con một lúc; trả về các con đang bận
            let mot_luot = |ds: &[Con], dem: bool| -> Vec<Con> {
                let (ke, ban) = (AtomicUsize::new(0), Mutex::new(vec![]));
                thread::scope(|s| {
                    for _ in 0..6 {
                        s.spawn(|| {
                            while let Some(c) = ds.get(ke.fetch_add(1, Relaxed)) {
                                let bo = Self::con_nghi(&khoa_an_toan(&self.so), c) || bat_dau.elapsed() > LAU_NHAT;
                                match if bo { Thu::Bo } else { self.thu(c, khoa) } {
                                    Thu::Xong(giay, viet) => {
                                        for x in khoa_an_toan(&self.so)
                                            .ds
                                            .iter_mut()
                                            .filter(|x| x.ma == c.ma && (x.noi == c.noi || trung(x)))
                                        {
                                            (x.thu, x.diem) = (Some((giay, viet.is_some())), None);
                                        }
                                        khoa_an_toan(&bai).extend(viet.map(|v| (giay, c.khoa(), v)));
                                    }
                                    Thu::Ban => khoa_an_toan(&ban).push(c.clone()),
                                    Thu::Bo => {}
                                }
                                if dem {
                                    self.da.fetch_add(1, Relaxed);
                                }
                            }
                        });
                    }
                });
                ban.into_inner().unwrap_or_default()
            };
            // con đang nghẽn thì chờ mấy giây rồi cho thử lại một lần
            let ban = mot_luot(&chon, true);
            if !ban.is_empty() {
                thread::sleep(Duration::from_secs(4));
                mot_luot(&ban, false);
            }
            let mut bai = bai.into_inner().unwrap_or_else(|e| e.into_inner());
            bai.sort_by(|a, b| a.0.total_cmp(&b.0));
            bai.truncate(26);
            // ba con trả lời nhanh nhất làm giám khảo
            let giam_khao: Vec<Con> =
                bai.iter().take(3).filter_map(|b| chon.iter().find(|c| c.khoa() == b.1).cloned()).collect();
            let bai: Vec<(String, Vec<String>)> = bai.into_iter().map(|b| (b.1, b.2)).collect();
            self.cham.store(true, Relaxed);
            let phieu = self.phieu(&giam_khao, &bai, khoa);
            self.cham.store(false, Relaxed);
            let mut so = khoa_an_toan(&self.so);
            for ((k, _), ten) in bai.iter().zip('A'..='Z') {
                let d = diem_giua(&phieu, ten);
                let ma = chon.iter().find(|c| c.khoa() == *k).map(|c| c.ma.clone()).unwrap_or_default();
                for x in so.ds.iter_mut().filter(|x| x.khoa() == *k || (x.ma == ma && trung(x))) {
                    x.diem = d;
                }
            }
            so.luc = bay_gio();
            let ds: Vec<Value> = so
                .ds
                .iter()
                .map(|c| json!({ "noi": c.noi, "ma": c.ma, "ten": c.ten, "manh": c.manh, "vao": c.vao, "ra": c.ra, "anh": c.anh, "giay": c.thu.map(|t| t.0), "dat": c.thu.map(|t| t.1), "diem": c.diem }))
                .collect();
            let _ = fs::write(&self.tep, json!({ "luc": so.luc, "ds": ds }).to_string());
        }
        self.dang.store(false, Relaxed);
    }
    fn thu(&self, c: &Con, khoa: &str) -> Thu {
        let t = Instant::now();
        let h = Hoi { loi: vec![(true, BAI_THU.into())], ..Default::default() };
        let r = self.goi(c, &h, khoa, CHO_THU);
        let giay = t.elapsed().as_secs_f32();
        match r {
            Ok(Ok((chu, _))) => Thu::Xong(giay, doc_bai(&chu)),
            Ok(Err(Hong::Ban(_))) => Thu::Ban,
            Ok(Err(Hong::BoNoi)) => {
                self.cho_nghi(c.noi.into(), NGHI);
                Thu::Bo
            }
            Err(e) if e.ma == "mat_mang" => Thu::Bo,
            Ok(Err(Hong::BoCon)) | Err(_) => Thu::Xong(giay, None),
        }
    }
    /// Các giám khảo chấm cùng lúc, mỗi người một phiếu. Chỉ có một bài thì khỏi chấm.
    fn phieu(&self, giam_khao: &[Con], bai: &[(String, Vec<String>)], khoa: &str) -> Vec<Value> {
        if bai.len() < 2 {
            return vec![];
        }
        let h = Hoi { loi: vec![(true, de_cham(bai))], ..Default::default() };
        let mot = |c: &Con| self.goi(c, &h, khoa, CHO_THU).ok()?.ok().and_then(|(chu, _)| khoi(&chu));
        thread::scope(|s| {
            let v: Vec<_> = giam_khao.iter().map(|c| s.spawn(move || mot(c))).collect();
            v.into_iter().filter_map(|h| h.join().ok().flatten()).collect()
        })
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    #[ignore = "hỏi các nơi cho dùng miễn phí thật"]
    fn tim_that() {
        let d = std::env::temp_dir().join(format!("xuong_tim_{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let n = crate::ai::Noi::default();
        let t = TimAi::moi(crate::ai::may_goi(150), vec![("ovh", n.ovh), ("kilo", n.kilo)], &d);
        t.tim("", true);
        let so = khoa_an_toan(&t.so);
        for c in &so.ds {
            let thu = c.thu.map_or("chưa thử được".into(), |x| {
                format!("{:.1} giây, {}", x.0, if x.1 { "đạt" } else { "không đạt" })
            });
            println!(
                "{:28} {:10} đoán {:3}, chấm {:4}  {thu}",
                c.ten,
                noi_cho(c.noi).ten,
                c.manh,
                c.diem.unwrap_or(0.0)
            );
        }
        println!("dùng trước: {:?}", so.ds.iter().min_by_key(|c| c.hang()).map(|c| &c.ten));
        assert!(so.ds.iter().any(|c| matches!(c.thu, Some((_, true)))), "không con nào đạt");
        drop(so);
        let _ = fs::remove_dir_all(d);
    }
    #[test]
    fn xep_manh() {
        let ds = [
            "deepseek-v4.1-flash",
            "Qwen3.5-397B-A17B",
            "nvidia/nemotron-3-ultra-550b:free",
            "gpt-oss-120b",
            "google/gemma-4-31b-it:free",
            "Qwen3.8-27B",
            "Meta-Llama-3_3-70B-Instruct",
            "Mistral-Small-3.2-24B-Instruct-2506",
            "gpt-oss-20b",
            "Mistral-7B-Instruct-v0.3",
        ];
        let v: Vec<i32> = ds.iter().map(|m| manh(m)).collect();
        assert!(v[..3].iter().all(|x| *x > v[3]), "{v:?}");
        assert!(v[3] > v[4] && v[4] > v[6] && v[5] > v[6] && v[6] > v[7] && v[7] > v[9], "{v:?}");
    }
    #[test]
    fn doi_ten() {
        for (ma, ten, dung) in [
            ("gpt-oss-120b", "", "GPT-OSS 120B"),
            ("Mistral-Small-3.2-24B-Instruct-2506", "", "Mistral Small 3.2 24B"),
            ("nvidia/nemotron-3-ultra-550b:free", "NVIDIA: Nemotron 3 Ultra 550B (free)", "Nemotron 3 Ultra 550B"),
            ("Qwen3.5-397B-A17B", "Qwen3.5-397B-A17B", "Qwen3.5 397B"),
            ("openai/gpt-oss-120b:free", "OpenAI: gpt-oss-120b (free)", "GPT-OSS 120B"),
            ("kilo-auto/free", "Auto Free", "Kilo Auto"),
            ("gemma-4-26b-it", "", "Gemma 4 26B"),
            ("prime-intellect/intellect-4:free", "Prime Intellect: INTELLECT-4 (free)", "INTELLECT 4"),
        ] {
            assert_eq!(ten_dep(ma, ten), dung);
        }
    }
    #[test]
    fn loc_ds() {
        let ds = [
            json!({ "id": "a/kimi-k3:free", "name": "Kimi K3 (free)", "context_length": 262144, "pricing": { "prompt": "0", "completion": "0" }, "architecture": { "input_modalities": ["text", "image"], "output_modalities": ["text"] } }),
            json!({ "id": "a/dat-tien-400b", "context_length": 262144, "pricing": { "prompt": "0.000001", "completion": "0" } }),
            json!({ "id": "a/ve-400b", "context_length": 262144, "pricing": { "prompt": "0", "completion": "0" }, "architecture": { "output_modalities": ["image"] } }),
            json!({ "id": "a/nho-3b:free", "context_length": 262144, "pricing": { "prompt": "0", "completion": "0" } }),
            json!({ "id": "a/doi-dang-nhap-400b", "isFree": false, "context_length": 262144, "pricing": { "prompt": "0", "completion": "0" } }),
        ];
        let v = loc(&CAC_NOI[1], &ds);
        assert_eq!(v.iter().map(|c| (c.ten.as_str(), c.anh)).collect::<Vec<_>>(), [("Kimi K3", true)]);
        let ds = [
            json!({ "id": "bge-m3" }),
            json!({ "id": "gpt-oss-120b" }),
            json!({ "id": "whisper-large-v3" }),
            json!({ "id": "Qwen3Guard-Gen-8B" }),
        ];
        assert_eq!(loc(&CAC_NOI[0], &ds).len(), 1);
    }
    #[test]
    fn hieu_loi() {
        let (ovh, kilo, or) = (&CAC_NOI[0], &CAC_NOI[1], &CAC_NOI[2]);
        assert_eq!(hieu(ovh, false, 429, 0.0, &Value::Null), Hong::Ban(31.0));
        let v = json!({ "error_type": "rate_limit_exceeded", "message": "x", "error": { "code": "PROMOTION_MODEL_LIMIT_REACHED", "message": "sign up" } });
        assert_eq!(hieu(kilo, false, 429, 0.0, &v), Hong::BoNoi);
        let v =
            json!({ "error": { "code": 429, "message": "Rate limit exceeded: free-models-per-day. Add 10 credits" } });
        assert_eq!(hieu(or, true, 429, 0.0, &v), Hong::BoNoi);
        assert_eq!(hieu(or, true, 404, 0.0, &json!({ "error": { "message": "No endpoints found" } })), Hong::BoCon);
        assert_eq!(hieu(ovh, false, 401, 0.0, &Value::Null), Hong::BoNoi);
        // OVHcloud báo chờ gần sáu ngày
        assert_eq!(hieu(ovh, false, 429, 496385.0, &json!({ "message": "API rate limit exceeded" })), Hong::BoNoi);
        let v = json!({ "error": { "code": "PAID_MODEL_AUTH_REQUIRED", "message": "You need to sign in to use this model." } });
        assert_eq!(hieu(kilo, false, 401, 0.0, &v), Hong::BoCon);
    }
    #[test]
    fn doc_bai_thu() {
        let tot = "```json\n{\"cau\":[\"Bạn có thấy mèo hay gạt đồ xuống đất không?\",\"Đó là bản năng săn mồi còn sót lại.\",\"Đồ rơi lăn lóc trông y như con mồi.\",\"Gạt xong nó còn nhìn bạn chờ phản ứng.\"]}\n```";
        assert_eq!(doc_bai(tot).map(|v| v.len()), Some(4));
        // không dấu, cụt lủn, không đúng khuôn
        let khong_dau = "{\"cau\":[\"Ban co thay meo hay gat do xuong dat khong?\",\"Do la ban nang san moi con sot lai.\",\"Do roi lan loc trong y nhu con moi.\",\"Gat xong no con nhin ban cho phan ung.\"]}";
        assert_eq!(doc_bai(khong_dau), None);
        assert_eq!(
            doc_bai("{\"cau\":[\"Mèo đẩy vật xuống.\",\"Mèo thích tự do.\",\"Mèo khám phá.\",\"Mèo thả đồ.\"]}"),
            None
        );
        assert_eq!(doc_bai("Mèo gạt đồ vì tò mò."), None);
    }
    #[test]
    fn cham_cheo() {
        let phieu = [json!({ "A": 9, "B": 2 }), json!({ "A": 8, "B": 3, "C": 99 }), json!({ "A": 1 })];
        assert_eq!(diem_giua(&phieu, 'A'), Some(8.0));
        assert_eq!(diem_giua(&phieu, 'B'), Some(2.5));
        assert_eq!(diem_giua(&phieu, 'C'), None);
        let con = |manh, thu, diem| Con {
            noi: "kilo",
            ma: "x".into(),
            ten: "x".into(),
            manh,
            vao: 1,
            ra: 1,
            anh: false,
            thu,
            diem,
        };
        // tên to mà viết dở thì đứng sau; điểm bằng nhau thì con nhanh đứng trước; chưa thử đứng sau con đã đạt
        let hay = con(43, Some((8.0, true)), Some(9.0)).hang();
        assert!(hay < con(98, Some((3.0, true)), Some(6.0)).hang());
        assert!(hay < con(43, Some((30.0, true)), Some(9.0)).hang());
        assert!(con(43, Some((8.0, true)), Some(3.0)).hang() < con(98, None, None).hang());
    }
}
