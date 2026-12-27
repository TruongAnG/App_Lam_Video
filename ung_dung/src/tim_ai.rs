//! Tự đi tìm AI mạnh đang cho dùng miễn phí. App chỉ hỏi những nơi công bố chính thức là cho dùng không mất tiền,
//! lấy danh sách họ đang có, cho mỗi con viết thử một kịch bản ngắn, rồi để vài con chấm chéo mà không biết bài nào của
//! ai. Con điểm cao và trả lời nhanh thì được dùng trước.
use crate::{
    hang::{doc_dap, khoa_an_toan, loi_mang, Hoi, Loi},
    khoa::Khoa,
};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    fs,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicUsize, Ordering::Relaxed},
        mpsc, Arc, Mutex,
    },
    thread,
    time::{Duration, Instant, SystemTime},
};
use ureq::Agent;

/// Một AI biết chắc là miễn phí ở nơi vừa cho vừa bán
struct San {
    ma: &'static str,
    vao: u64,
    ra: u64,
    anh: bool,
}
/// Một nơi cho dùng AI
pub struct NoiCho {
    pub ma: &'static str,
    pub ten: &'static str,
    /// Số lượt mỗi phút cho mỗi mô hình; 0 là hãng không nói theo phút
    phut: usize,
    /// Phải có khoá mới hỏi được
    khoa: bool,
    /// Nơi vừa cho vừa bán mà danh sách không ghi giá: app chỉ gọi các con này, để không bao giờ tiêu tiền của người dùng
    chi: &'static [San],
}
/// OVHcloud và Kilo cho hỏi không cần tài khoản. Ba nơi sau cần khoá, nhưng khoá lấy miễn phí.
pub const CAC_NOI: &[NoiCho] = &[
    NoiCho { ma: "ovh", ten: "OVHcloud", phut: 2, khoa: false, chi: &[] },
    NoiCho { ma: "kilo", ten: "Kilo", phut: 0, khoa: false, chi: &[] },
    NoiCho { ma: "openrouter", ten: "OpenRouter", phut: 20, khoa: true, chi: &[] },
    // đang miễn phí theo đợt khuyến mãi, có ghi hạn
    NoiCho {
        ma: "fpt",
        ten: "FPT",
        phut: 0,
        khoa: true,
        chi: &[
            San { ma: "GLM-5.4", vao: 1_048_576, ra: 128_000, anh: true },
            San { ma: "Qwen4-35B-A3B", vao: 1_048_576, ra: 64_000, anh: true },
        ],
    },
    // bảng giá của Z.ai ghi hai con này là Free
    NoiCho {
        ma: "zai",
        ten: "Z.ai",
        phut: 0,
        khoa: true,
        chi: &[
            San { ma: "glm-4.7-flash", vao: 200_000, ra: 128_000, anh: false },
            San { ma: "glm-4.6v-flash", vao: 128_000, ra: 32_000, anh: true },
        ],
    },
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
    /// Bài viết thử, giữ lại để khi có con mới thì chấm chung một lượt
    bai: Vec<String>,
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
        if co || matches!(t.as_str(), "GPT" | "GLM" | "OSS" | "VL") {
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
    v.find(|s| !s.is_empty()).unwrap_or_else(|| ma.into()).chars().take(48).collect()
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
        // NVIDIA ghi rõ các cửa miễn phí của mình chỉ để dùng thử, không cho dùng vào việc thật
        "nvidia/",
        // cửa chung tự bốc một con bất kỳ, có khi trúng con chỉ cho dùng thử
        "-auto/",
        "openrouter/",
        // bản nhanh, có tính tiền
        "flashx",
        // tên gọi tắt, trỏ sang một con khác đã có trong danh sách
        "~",
    ];
    // con đã biết chắc là miễn phí ở nơi vừa cho vừa bán
    let san = |t: &str| noi.chi.iter().find(|s| t.rsplit('/').next().is_some_and(|t| t.eq_ignore_ascii_case(s.ma)));
    let mien_phi = |m: &Value, t: &str| {
        if !noi.chi.is_empty() {
            return san(t).is_some();
        }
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
            if KHONG.iter().any(|k| t.contains(k))
                || !mien_phi(m, &t)
                || (noi.ma == "openrouter" && !t.ends_with(":free"))
                || m["description"].as_str().is_some_and(|d| d.to_lowercase().contains("trial use only"))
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
                .or_else(|| san(&t).map(|s| s.anh))
                .unwrap_or_else(|| {
                    ["-vl", "mistral-small-3", "gemma-3", "gemma-4", "qwen3.5", "qwen3.6", "qwen3.7", "qwen3.8"]
                        .iter()
                        .any(|k| t.contains(k))
                });
            let so = |ds: &[&Value]| ds.iter().find_map(|x| x.as_u64()).filter(|x| *x > 0);
            let vao = so(&[&m["context_length"], &m["max_model_len"], &m["context_window"]])
                .unwrap_or(san(&t).map_or(32_000, |s| s.vao));
            let ra = so(&[
                &m["top_provider"]["max_completion_tokens"],
                &m["max_output_length"],
                &m["max_completion_tokens"],
            ])
            .unwrap_or(san(&t).map_or(vao / 2, |s| s.ra));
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
                bai: vec![],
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
    if c.noi == "fpt" {
        // câu dài thì FPT nghĩ khá lâu, xin gửi dần từng đoạn để đường truyền không đứng im
        v["stream"] = json!(true);
    }
    if them {
        let t = c.ma.to_lowercase();
        let muc = if h.kho { "medium" } else { "low" };
        match c.noi {
            "zai" => v["thinking"] = json!({ "type": if h.kho { "enabled" } else { "disabled" } }),
            "fpt" => v["reasoning_effort"] = json!(if h.kho { "high" } else { "low" }),
            "ovh" if t.contains("gpt-oss") => v["reasoning_effort"] = json!(muc),
            "ovh" => {
                if ["qwen", "glm", "deepseek-v", "nemotron"].iter().any(|k| t.contains(k)) {
                    v["chat_template_kwargs"] = json!({ "enable_thinking": false, "thinking": false });
                }
            }
            _ => v["reasoning"] = json!({ "effort": muc }),
        }
    }
    v
}
/// Có nơi bọc câu trả lời thêm một lớp {"code":200,"message":"…","data":{…}}. Trả về mã thật và phần bên trong.
fn mo_boc(ma: u16, mut v: Value) -> (u16, Value) {
    if !v["choices"].is_null() {
        return (ma, v);
    }
    // OpenRouter và Kilo có khi báo lỗi trong thân mà mã vẫn là 200
    let trong = v["code"].as_u64().or_else(|| v["error"]["code"].as_u64()).filter(|c| (400..600).contains(c));
    let ma = match (ma, trong) {
        (200, Some(c)) => c as u16,
        (200, None) if v["error"].is_object() => 502,
        _ => ma,
    };
    if v["data"].is_object() {
        v = v["data"].take();
    }
    (ma, v)
}
/// Ghép câu trả lời gửi dần (mỗi dòng `data: {…}` một mẩu) lại thành khuôn của câu trả lời gửi một lần
fn ghep_dan(dong: impl Iterator<Item = std::io::Result<String>>) -> Result<Value, Loi> {
    let (mut chu, mut het) = (String::new(), Value::Null);
    for l in dong {
        let l = l.map_err(|_| Loi::moi("upstream_error", "AI trả lời lâu quá"))?;
        let Some(d) = l.strip_prefix("data:").map(str::trim) else { continue };
        if d == "[DONE]" {
            break;
        }
        let (ma, v) = mo_boc(200, serde_json::from_str(d).unwrap_or(Value::Null));
        if ma != 200 {
            return Ok(json!({ "code": ma, "message": v["message"], "error": v["error"] }));
        }
        let c = &v["choices"][0];
        chu.push_str(c["delta"]["content"].as_str().unwrap_or(""));
        if c["finish_reason"].is_string() {
            het = c["finish_reason"].clone();
        }
    }
    if het.is_null() {
        return Err(Loi::moi("upstream_error", "AI đang trả lời thì bị ngắt"));
    }
    Ok(json!({ "choices": [{ "message": { "content": chu }, "finish_reason": het }] }))
}
/// Như `doc_dap`, thêm kiểu trả lời gửi dần
fn doc_dap_dan(r: Result<ureq::http::Response<ureq::Body>, ureq::Error>) -> Result<(u16, f64, Value), Loi> {
    let r = r.map_err(loi_mang)?;
    let dan = r.headers().get("content-type").is_some_and(|v| v.as_bytes().starts_with(b"text/event-stream"));
    if !dan {
        return doc_dap(Ok(r));
    }
    let than = r.into_body().into_with_config().limit(20_000_000).reader();
    Ok((200, 0.0, ghep_dan(BufReader::new(than).lines())?))
}
/// Phần trả lời, bỏ đoạn AI tự nghĩ nếu nó viết lẫn vào
fn doc_chu(v: &Value) -> (String, bool) {
    let c = &v["choices"][0];
    let chu = c["message"]["content"].as_str().unwrap_or("");
    let chu = chu.rsplit_once("</think>").map_or(chu, |x| x.1).trim();
    (chu.to_string(), c["finish_reason"] == "length")
}
/// Hỏng ở đâu: chỉ con này bận, hay cả nơi này đã hết lượt. Xếp từ nhẹ tới nặng.
#[derive(Debug, PartialEq, PartialOrd)]
enum Hong {
    /// Chờ bấy nhiêu giây thì hỏi lại con này được
    Ban(f64),
    /// Con này không dùng được, nghỉ một tiếng
    BoCon,
    /// Cả nơi này không dùng được, nghỉ một tiếng
    BoNoi,
}
fn hieu(noi: &NoiCho, ma: u16, cho: f64, v: &Value) -> Hong {
    let e = &v["error"];
    let chu = format!(
        "{} {} {} {}",
        e["message"].as_str().or(e.as_str()).unwrap_or(""),
        v["message"].as_str().unwrap_or(""),
        v["description"].as_str().unwrap_or(""),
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
        401 | 403
            if ["paid_model", "this model", "access model", "not allowed for", "moderation"]
                .iter()
                .any(|k| chu.contains(k)) =>
        {
            Hong::BoCon
        }
        401 | 403 => Hong::BoNoi,
        402 if noi.khoa => Hong::BoNoi,
        500..=599 | 408 => Hong::Ban(20.0),
        _ => Hong::BoCon,
    }
}

const NGHI: Duration = Duration::from_secs(3600);
/// Một câu hỏi được chờ lâu nhất bấy nhiêu giây
const LAU: u64 = 180;
/// Danh sách cũ hơn một ngày thì tìm lại
const HAN: u64 = 24 * 3600;
const PHUT: Duration = Duration::from_secs(61);
/// Chờ một bài thử lâu nhất bấy nhiêu giây: chậm hơn thì cũng không đáng dùng
const CHO_THU: u64 = 35;
/// Nơi người dùng tự nối khoá thì chờ lâu hơn, vì họ đã chọn nó; lúc đông khách nó xếp hàng gần một phút
const CHO_THU_KHOA: u64 = 100;
/// Sau chừng này thì không bắt đầu thử thêm con nào nữa
const LAU_NHAT: Duration = Duration::from_secs(60);

#[derive(Default)]
struct So {
    ds: Vec<Con>,
    /// Lúc tìm, tính bằng giây từ 1970
    luc: u64,
    /// Con hoặc nơi đang nghỉ, tới lúc nào
    nghi: HashMap<String, Instant>,
    /// Con vừa trả lời quá chậm: tới lúc này thì cứ xếp sau các con khác
    cham_toi: HashMap<String, Instant>,
    /// Những lần vừa hỏi, để không vượt số lượt mỗi phút của hãng
    vua: HashMap<String, Vec<Instant>>,
    /// Con trả lời câu gần nhất
    cuoi: String,
    /// Nơi có nhiều khoá: khoá thứ mấy gọi được con này
    khoa_tot: HashMap<String, usize>,
    /// Nơi vừa báo khoá không dùng được nữa
    khoa_hong: Option<&'static str>,
    /// Số vòng tìm đang chạy, trong đó bao nhiêu vòng đang chấm bài; đã thử bao nhiêu con trên tổng số
    dang: usize,
    cham: usize,
    da: usize,
    tong: usize,
    /// Vòng mới nhất của mỗi nơi. Vòng cũ hơn mà xong sau thì bỏ kết quả của nó.
    vong: HashMap<&'static str, u64>,
    so_vong: u64,
    /// Các lượt hỏi gần đây: lúc hỏi, con nào, mất bao lâu, ra sao. Để biết chậm hay hỏng ở đâu.
    luot: Vec<(Instant, String, f32, String)>,
}
pub struct TimAi {
    may: Agent,
    noi: Vec<(&'static str, String)>,
    tep: PathBuf,
    so: Mutex<So>,
    /// Chờ dài hay ngắn: 1 là như thật, bài kiểm thì cho nhanh hơn
    nhip: f64,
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
            bai: c["bai"].as_array().into_iter().flatten().filter_map(Value::as_str).map(String::from).collect(),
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
fn de_cham(bai: &[Vec<String>]) -> String {
    let ds: Vec<String> =
        bai.iter().zip('A'..='Z').map(|(cau, ten)| format!("Bài {ten}:\n{}", cau.join("\n"))).collect();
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
        TimAi { may, noi, tep, so, nhip: 1.0 }
    }
    fn goc(&self, noi: &str) -> &str {
        self.noi.iter().find(|n| n.0 == noi).map_or("", |n| n.1.as_str())
    }
    /// Con này, hoặc cả nơi cho dùng nó, còn phải nghỉ bao lâu nữa
    fn con_nghi(so: &So, c: &Con) -> Duration {
        let nay = Instant::now();
        let k = c.khoa();
        [c.noi, &k].iter().filter_map(|k| so.nghi.get(*k)).map(|t| t.saturating_duration_since(nay)).max().unwrap_or_default()
    }
    /// Thứ tự hỏi: con người dùng chọn, rồi con đang nhanh, rồi tới điểm chấm
    fn thu_tu(so: &So, khoa: &Khoa, c: &Con) -> (bool, bool, (u8, i32)) {
        let chon = c.khoa() == khoa.dung_truoc;
        (!chon, !chon && Self::dang_cham(so, c), c.hang())
    }
    /// Có đủ khoá để hỏi con này không
    fn du_khoa(khoa: &Khoa, c: &Con) -> bool {
        !noi_cho(c.noi).khoa || !khoa.cua(c.noi).is_empty()
    }
    /// Các con dùng được, con nên hỏi trước đứng trước, kèm còn phải nghỉ bao lâu
    fn xep(&self, khoa: &Khoa, anh: bool) -> Vec<(Con, Duration)> {
        let so = khoa_an_toan(&self.so);
        let mut v: Vec<&Con> = so
            .ds
            .iter()
            .filter(|c| Self::du_khoa(khoa, c) && (!anh || c.anh) && !matches!(c.thu, Some((_, false))))
            .collect();
        v.sort_by_key(|c| Self::thu_tu(&so, khoa, c));
        v.into_iter().map(|c| (c.clone(), Self::con_nghi(&so, c))).collect()
    }
    /// Các con có thể gọi ngay lúc này
    fn ds(&self, khoa: &Khoa, anh: bool) -> Vec<Con> {
        self.xep(khoa, anh).into_iter().filter(|x| x.1.is_zero()).map(|x| x.0).collect()
    }
    /// Có con nào dùng được không, tính cả con đang nghỉ ít phút
    pub fn co(&self, khoa: &Khoa, anh: bool) -> bool {
        self.xep(khoa, anh).iter().any(|x| x.1.as_secs() <= 600)
    }
    /// Con sẽ được gọi trước tiên, kèm tên nơi cho dùng
    pub fn dau(&self, khoa: &Khoa) -> Option<(String, &'static str)> {
        let ds = self.xep(khoa, false);
        let c = ds.iter().find(|x| x.1.is_zero()).or(ds.first())?;
        Some((c.0.ten.clone(), noi_cho(c.0.noi).ten))
    }
    /// Con người dùng chọn dùng trước có gọi được lúc này không
    pub fn co_dung_truoc(&self, khoa: &Khoa, anh: bool) -> bool {
        self.ds(khoa, anh).first().is_some_and(|c| c.khoa() == khoa.dung_truoc)
    }
    /// Có con nào mang mã này không
    pub fn biet(&self, ma: &str) -> bool {
        khoa_an_toan(&self.so).ds.iter().any(|c| c.khoa() == ma)
    }
    pub fn khoa_hong(&self) -> Option<&'static str> {
        khoa_an_toan(&self.so).khoa_hong
    }
    /// Khoá của một nơi vừa đổi: quên những gì biết về khoá cũ
    pub fn doi_khoa(&self, noi: &str) {
        let mut so = khoa_an_toan(&self.so);
        so.khoa_tot.clear();
        so.khoa_hong = so.khoa_hong.filter(|n| *n != noi);
        so.nghi.retain(|k, _| !k.starts_with(noi));
        so.cham_toi.retain(|k, _| !k.starts_with(noi));
    }
    pub fn tinh_trang(&self, khoa: &Khoa) -> Value {
        let so = khoa_an_toan(&self.so);
        let mut ds: Vec<&Con> = so.ds.iter().filter(|c| Self::du_khoa(khoa, c)).collect();
        ds.sort_by_key(|c| Self::thu_tu(&so, khoa, c));
        let ds: Vec<Value> = ds
            .iter()
            .filter(|c| c.thu.is_some() || noi_cho(c.noi).khoa)
            .map(|c| json!({ "ma": c.khoa(), "truoc": c.khoa() == khoa.dung_truoc, "ten": c.ten, "noi": noi_cho(c.noi).ten, "giay": c.thu.map_or(0.0, |t| t.0), "dat": c.thu.is_none_or(|t| t.1), "chua_thu": c.thu.is_none(), "diem": c.diem.unwrap_or(0.0), "nghi": !Self::con_nghi(&so, c).is_zero() }))
            .collect();
        json!({ "ds": ds, "dang": so.dang > 0, "da": so.da, "tong": so.tong, "cham": so.dang > 0 && so.cham == so.dang,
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
    /// Nơi có nhiều khoá thì thử từng khoá, bắt đầu từ khoá lần trước gọi được.
    fn goi(&self, c: &Con, h: &Hoi, khoa: &Khoa, han: u64) -> Result<Result<(String, bool), Hong>, Loi> {
        let noi = noi_cho(c.noi);
        let ds = if noi.khoa { khoa.cua(noi.ma) } else { vec![""] };
        let dau = {
            let mut so = khoa_an_toan(&self.so);
            so.vua.entry(c.khoa()).or_default().push(Instant::now());
            so.khoa_tot.get(&c.khoa()).copied().unwrap_or(0)
        };
        let mut hong = Hong::BoNoi;
        let mut sai = 0;
        for i in 0..ds.len() {
            let thu = (dau + i) % ds.len();
            match self.goi_khoa(c, h, ds[thu], han)? {
                Ok(r) => {
                    let mut so = khoa_an_toan(&self.so);
                    so.khoa_tot.insert(c.khoa(), thu);
                    so.khoa_hong = so.khoa_hong.filter(|n| *n != noi.ma);
                    return Ok(Ok(r));
                }
                Err((ma, e)) => {
                    sai += usize::from(ma == 401 && e == Hong::BoNoi);
                    if e < hong {
                        hong = e;
                    }
                }
            }
        }
        if noi.khoa && sai == ds.len() && sai > 0 {
            khoa_an_toan(&self.so).khoa_hong = Some(noi.ma);
        }
        Ok(Err(hong))
    }
    /// Như `goi`, có ghi lại lượt này mất bao lâu và ra sao
    fn goi_ghi(&self, c: &Con, h: &Hoi, khoa: &Khoa, han: u64) -> Result<Result<(String, bool), Hong>, Loi> {
        let luc = Instant::now();
        let r = self.goi(c, h, khoa, han);
        let kq = match &r {
            Ok(Ok((chu, cut))) => format!("viết {} chữ cái{}", chu.chars().count(), if *cut { ", bị cắt" } else { "" }),
            Ok(Err(e)) => format!("{e:?}"),
            Err(e) => format!("lỗi {}", e.ma),
        };
        let mut so = khoa_an_toan(&self.so);
        if so.luot.len() >= 100 {
            so.luot.remove(0);
        }
        so.luot.push((luc, c.ten.clone(), luc.elapsed().as_secs_f32(), kq));
        drop(so);
        // lúc viết app: ghi lại nguyên văn câu hỏi và câu trả lời để xem AI sai chỗ nào
        if cfg!(debug_assertions) {
            if let (Some(d), Ok(Ok((chu, _)))) = (std::env::var_os("XUONG_VIDEO_GHI_AI"), &r) {
                let hoi = h.loi.last().map_or("", |x| x.1.as_str());
                let tep = Path::new(&d).join(format!("{:.0}_{}.txt", luc.elapsed().as_secs_f32() * 1000.0, c.ten.replace(['/', ' '], "_")));
                let _ = fs::write(tep, format!("{hoi}\n\n=== {} trả lời ===\n{chu}\n", c.ten));
            }
        }
        r
    }
    /// Các lượt hỏi kể từ `tu`, mỗi lượt một dòng
    pub fn cac_luot(&self, tu: Instant) -> Vec<String> {
        let so = khoa_an_toan(&self.so);
        let mut v: Vec<_> = so.luot.iter().filter(|l| l.0 >= tu).collect();
        v.sort_by_key(|l| l.0);
        v.iter().map(|l| format!("giây {:.0}: {} mất {:.1} giây, {}", (l.0 - tu).as_secs_f32(), l.1, l.2, l.3)).collect()
    }
    fn goi_khoa(&self, c: &Con, h: &Hoi, khoa: &str, han: u64) -> Result<Result<(String, bool), (u16, Hong)>, Loi> {
        let mut them = true;
        loop {
            let v = viet(c, h, them);
            let kem = ["reasoning", "reasoning_effort", "chat_template_kwargs", "thinking"]
                .iter()
                .any(|k| v.get(k).is_some());
            let q = self.may.post(format!("{}/chat/completions", self.goc(c.noi)));
            let mut q = q.header("content-type", "application/json");
            if !khoa.is_empty() {
                q = q.header("authorization", format!("Bearer {khoa}"));
            }
            let q = q.config().timeout_global(Some(Duration::from_secs(han))).build();
            let (ma, cho, r) = doc_dap_dan(q.send(v.to_string()))?;
            let (ma, r) = mo_boc(ma, r);
            if ma == 200 {
                return Ok(Ok(doc_chu(&r)));
            }
            if matches!(ma, 400 | 422) && them && kem {
                them = false;
                continue;
            }
            let hong = hieu(noi_cho(c.noi), ma, cho, &r);
            #[cfg(test)]
            println!(
                "  {} báo {ma}, chờ {cho}, hiểu là {hong:?}: {}",
                c.khoa(),
                r.to_string().chars().take(300).collect::<String>()
            );
            return Ok(Err((ma, hong)));
        }
    }
    fn cho_nghi(&self, k: String, bao_lau: Duration) {
        khoa_an_toan(&self.so).nghi.insert(k, Instant::now() + bao_lau);
    }
    /// Hỏi một con. Con người dùng chọn dùng trước mà đang nghẽn thì chờ mấy giây rồi hỏi lại, chưa vội đổi con khác.
    fn hoi_con(&self, c: &Con, h: &Hoi, khoa: &Khoa) -> Result<Result<(String, bool), Hong>, Loi> {
        let luc = Instant::now();
        let mut r = self.goi_ghi(c, h, khoa, LAU);
        for giay in [5.0, 10.0] {
            if c.khoa() == khoa.dung_truoc && matches!(r, Ok(Err(Hong::Ban(g))) if g <= 20.0) {
                thread::sleep(Duration::from_secs_f64(giay * self.nhip));
                r = self.goi_ghi(c, h, khoa, LAU);
            }
        }
        if matches!(&r, Ok(Ok((chu, _))) if !chu.is_empty()) {
            // lúc đi tìm nó đang nghẽn nên chưa thử được, giờ trả lời được là đạt
            let mut so = khoa_an_toan(&self.so);
            if let Some(x) = so.ds.iter_mut().find(|x| x.khoa() == c.khoa() && x.thu.is_none()) {
                x.thu = Some((luc.elapsed().as_secs_f32(), true));
            }
        }
        r
    }
    /// Chờ con này bao lâu rồi mới nhờ thêm con kế. Lúc viết thử nó nhanh thì chờ ít, việc khó thì chờ lâu hơn,
    /// con người dùng tự chọn thì chờ thêm một nửa; con đã biết là chậm thì gần như nhờ luôn.
    fn kien_nhan(&self, c: &Con, h: &Hoi, khoa: &Khoa) -> Duration {
        let (it, nhieu) = if h.kho { (20.0, 40.0) } else { (10.0, 20.0) };
        let thu = c.thu.map_or(8.0, |t| t.0) as f64;
        let g = if c.khoa() == khoa.dung_truoc {
            (thu * 3.0).clamp(it, nhieu) * 1.5
        } else if thu > 25.0 || Self::dang_cham(&khoa_an_toan(&self.so), c) {
            it / 4.0
        } else {
            (thu * 3.0).clamp(it, nhieu)
        };
        Duration::from_secs_f64(g * self.nhip)
    }
    /// Hỏi các AI miễn phí, mạnh trước. Con đang hỏi mà lâu quá thì nhờ thêm con kế, ai xong trước thì lấy bài của con đó.
    /// Trả về câu trả lời và tên con đã trả lời. `con` trả về false khi người dùng đã bấm dừng.
    pub fn hoi(self: &Arc<Self>, h: &Hoi, khoa: &Khoa, con: &dyn Fn() -> bool) -> Result<(String, bool, String), Loi> {
        /// Một con trong câu hỏi này: hỏi được từ lúc nào, đã hỏi mấy lần, đang viết hay đã bỏ
        struct Muc {
            c: Con,
            tu: Instant,
            lan: u8,
            dang: bool,
            bo: bool,
        }
        // chừng 2,2 chữ cái tiếng Việt là một token
        let nang = h.loi.iter().map(|x| x.1.chars().count()).sum::<usize>() as u64 * 10 / 22;
        let mut ds: Vec<Muc> = self
            .xep(khoa, !h.anh.is_empty())
            .into_iter()
            .filter(|(c, _)| nang + 2_000 <= c.vao)
            .map(|(c, nghi)| Muc { c, tu: Instant::now() + nghi, lan: 0, dang: false, bo: false })
            .collect();
        if h.soat {
            // người soát nên là con khác với con vừa viết, miễn là không kém hơn nhiều
            let cuoi = khoa_an_toan(&self.so).cuoi.clone();
            let suc = ds.iter().find(|m| m.c.khoa() == cuoi).map_or(0.0, |m| m.c.suc());
            ds.sort_by_key(|m| m.c.khoa() == cuoi || m.c.suc() + 25.0 < suc);
        }
        let mut cuoi: Option<Loi> = None;
        let (gui, nhan) = mpsc::channel();
        // lúc nào thì nhờ thêm một con nữa
        let mut them = Instant::now();
        let mut goi = 0;
        loop {
            let nay = Instant::now();
            if goi < 8 && nay >= them && ds.iter().filter(|m| m.dang).count() < 3 {
                let ke = ds
                    .iter_mut()
                    .find(|m| !m.dang && !m.bo && m.lan < 3 && m.tu <= nay && self.phai_cho(&m.c) <= 0.0);
                if let Some(m) = ke {
                    goi += 1;
                    (m.dang, m.lan) = (true, m.lan + 1);
                    them = nay + self.kien_nhan(&m.c, h, khoa);
                    let (me, c, h, khoa, gui) = (self.clone(), m.c.clone(), h.clone(), khoa.clone(), gui.clone());
                    thread::spawn(move || {
                        let r = me.hoi_con(&c, &h, &khoa);
                        let _ = gui.send((c, r));
                    });
                }
            }
            if !ds.iter().any(|m| m.dang) {
                // không còn ai đang viết: có con sắp rảnh thì ráng chờ, còn không thì báo lại
                let cho = ds
                    .iter()
                    .filter(|m| !m.bo)
                    .map(|m| m.tu.saturating_duration_since(nay).as_secs_f64().max(self.phai_cho(&m.c)))
                    .fold(f64::MAX, f64::min);
                if goi >= 8 || cho > 3.0 || ds.iter().all(|m| m.bo || m.lan >= 3) {
                    return Err(if cho <= 600.0 {
                        Loi { cho: cho.max(1.0), ..Loi::moi("rate_limited", "AI miễn phí") }
                    } else {
                        cuoi.unwrap_or(Loi { het_luot: true, ..Loi::moi("rate_limited", "AI miễn phí") })
                    });
                }
            }
            if !con() {
                return Err(Loi::moi("aborted", ""));
            }
            let Ok((c, r)) = nhan.recv_timeout(Duration::from_millis(200)) else { continue };
            let Some(i) = ds.iter().position(|m| m.c.khoa() == c.khoa()) else { continue };
            ds[i].dang = false;
            match r {
                Ok(Ok((chu, cut))) if !chu.is_empty() => {
                    khoa_an_toan(&self.so).cuoi = c.khoa();
                    // con nào bị con nhờ sau vượt mặt thì lúc này đang chậm, ít phút tới hỏi con khác trước
                    for m in ds.iter().filter(|m| m.dang) {
                        self.ghi_cham(&m.c);
                    }
                    return Ok((chu, cut, c.ten));
                }
                Ok(Ok(_)) => {
                    cuoi = Some(Loi::moi("empty_completion", c.ten));
                    ds[i].bo = true;
                }
                Ok(Err(Hong::Ban(g))) => {
                    let nghi = Duration::from_secs_f64(g.clamp(1.0, 600.0));
                    self.cho_nghi(c.khoa(), nghi);
                    ds[i].tu = Instant::now() + nghi;
                }
                Ok(Err(Hong::BoCon)) => {
                    self.cho_nghi(c.khoa(), NGHI);
                    ds[i].bo = true;
                }
                Ok(Err(Hong::BoNoi)) => {
                    self.cho_nghi(c.noi.into(), NGHI);
                    ds.iter_mut().filter(|m| m.c.noi == c.noi).for_each(|m| m.bo = true);
                }
                Err(e) => {
                    if e.ma != "mat_mang" {
                        self.ghi_cham(&c);
                    }
                    cuoi = Some(e);
                    ds[i].bo = true;
                }
            }
            // con này không xong thì hỏi ngay con khác, không đợi hết kiên nhẫn
            them = Instant::now();
        }
    }
    /// Con này đang chậm: chừng bốn phút tới xếp nó sau các con khác
    fn ghi_cham(&self, c: &Con) {
        khoa_an_toan(&self.so).cham_toi.insert(c.khoa(), Instant::now() + Duration::from_secs(240));
    }
    fn dang_cham(so: &So, c: &Con) -> bool {
        so.cham_toi.get(&c.khoa()).is_some_and(|t| *t > Instant::now())
    }

    fn xem(&self, noi: &NoiCho, duong: &str, khoa: &str) -> Result<(u16, f64, Value), Loi> {
        let mut q = self.may.get(format!("{}/{duong}", self.goc(noi.ma)));
        if !khoa.is_empty() {
            q = q.header("authorization", format!("Bearer {khoa}"));
        }
        doc_dap(q.config().timeout_global(Some(Duration::from_secs(25))).build().call())
    }
    fn lay_ds(&self, noi: &'static NoiCho, khoa: &Khoa) -> Vec<Con> {
        let ds_khoa = if noi.khoa { khoa.cua(noi.ma) } else { vec![""] };
        let mut v: Vec<Con> = vec![];
        let mut xem_duoc = false;
        for k in &ds_khoa {
            if let Ok((200, _, r)) = self.xem(noi, "models", k) {
                xem_duoc = true;
                let ds = [&r["data"], &r["data"]["data"], &r].into_iter().find_map(Value::as_array);
                v.extend(loc(noi, ds.map_or(&[][..], |a| a)));
            }
        }
        // nơi không cho xem danh sách thì vẫn thử các con đã biết là miễn phí
        for s in noi.chi.iter().filter(|_| !ds_khoa.is_empty() && !xem_duoc) {
            if !v.iter().any(|c| c.ma.eq_ignore_ascii_case(s.ma)) {
                let ma = s.ma.to_string();
                v.push(Con {
                    noi: noi.ma,
                    ten: ten_dep(&ma, ""),
                    manh: manh(&ma),
                    ma,
                    vao: s.vao,
                    ra: s.ra,
                    anh: s.anh,
                    thu: None,
                    diem: None,
                    bai: vec![],
                });
            }
        }
        let mut co = std::collections::HashSet::new();
        v.retain(|c| co.insert(c.ma.clone()));
        v
    }
    /// Thử một khoá mới trước khi lưu
    pub fn thu_khoa(&self, ma: &str, khoa: &str) -> Result<(), Loi> {
        let noi = noi_cho(ma);
        // ai cũng xem được danh sách của OpenRouter, nên phải hỏi đúng chỗ xem khoá
        match self.xem(noi, if noi.ma == "openrouter" { "key" } else { "models" }, khoa)?.0 {
            200 | 429 => Ok(()),
            401 | 403 => Err(Loi::moi("khoa_sai", noi.ten)),
            ma => Err(Loi::moi("upstream_error", format!("{} báo mã {ma}", noi.ten))),
        }
    }
    /// Đi tìm. Danh sách còn mới thì thôi, trừ khi `ep`. Nơi nào đang có vòng khác chạy thì để vòng đó làm.
    /// Các nơi không cần khoá đi chung một vòng; nơi người dùng nối khoá đi riêng, để nơi chậm không bắt ai phải chờ.
    pub fn tim(&self, khoa: &Khoa, ep: bool) {
        let mut chung: Vec<&'static NoiCho> = vec![];
        let mut rieng: Vec<&'static NoiCho> = vec![];
        {
            let so = khoa_an_toan(&self.so);
            let moi = bay_gio().saturating_sub(so.luc) < HAN && so.ds.iter().any(|c| matches!(c.thu, Some((_, true))));
            for n in CAC_NOI.iter().filter(|n| !n.khoa || !khoa.cua(n.ma).is_empty()) {
                let thieu = n.khoa && so.ds.iter().all(|c| c.noi != n.ma);
                if (ep || !moi || thieu) && !so.vong.contains_key(n.ma) {
                    if n.chi.is_empty() { &mut chung } else { &mut rieng }.push(n);
                }
            }
        }
        thread::scope(|s| {
            let mut vong: Vec<Vec<&'static NoiCho>> = rieng.into_iter().map(|n| vec![n]).collect();
            vong.insert(0, chung);
            for v in vong.into_iter().filter(|v| !v.is_empty()) {
                s.spawn(move || self.mot_vong(&v, khoa));
            }
        });
    }
    /// Vừa nối khoá ở một nơi: chỉ thử các con của nơi đó, những con khác giữ nguyên
    pub fn tim_noi(&self, ma: &str, khoa: &Khoa) {
        self.mot_vong(&[noi_cho(ma)], khoa);
    }
    fn mot_vong(&self, noi: &[&'static NoiCho], khoa: &Khoa) {
        let so_vong = {
            let mut so = khoa_an_toan(&self.so);
            if so.dang == 0 {
                (so.da, so.tong) = (0, 0);
            }
            so.dang += 1;
            so.so_vong += 1;
            let v = so.so_vong;
            for n in noi {
                so.vong.insert(n.ma, v);
            }
            v
        };
        let con_moi = |so: &So, noi: &str| so.vong.get(noi) == Some(&so_vong);
        if self.cho_viet_thu(noi, khoa, &con_moi) {
            khoa_an_toan(&self.so).cham += 1;
            self.cham_bai(khoa);
            khoa_an_toan(&self.so).cham -= 1;
        }
        let mut so = khoa_an_toan(&self.so);
        so.dang -= 1;
        so.vong.retain(|_, v| *v != so_vong);
        if noi.iter().any(|n| !n.khoa) && !so.ds.is_empty() {
            so.luc = bay_gio();
        }
        let ds: Vec<Value> = so
            .ds
            .iter()
            .map(|c| json!({ "noi": c.noi, "ma": c.ma, "ten": c.ten, "manh": c.manh, "vao": c.vao, "ra": c.ra, "anh": c.anh, "giay": c.thu.map(|t| t.0), "dat": c.thu.map(|t| t.1), "diem": c.diem, "bai": c.bai }))
            .collect();
        let _ = fs::write(&self.tep, json!({ "luc": so.luc, "ds": ds }).to_string());
    }
    /// Lấy danh sách của các nơi trong vòng này rồi cho từng con viết thử. Trả về false nếu không thấy con nào.
    fn cho_viet_thu(&self, noi: &[&'static NoiCho], khoa: &Khoa, con_moi: &(dyn Fn(&So, &str) -> bool + Sync)) -> bool {
        let mut ds: Vec<Con> = thread::scope(|s| {
            let h: Vec<_> = noi.iter().map(|n| s.spawn(move || self.lay_ds(n, khoa))).collect();
            h.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect()
        });
        ds.sort_by_key(|c| -c.manh);
        // OpenRouter chỉ cho ít lượt mỗi ngày, nên con nào Kilo cũng có thì lấy luôn kết quả bên Kilo
        let sinh_doi = |a: &Con, b: &Con| a.noi == "openrouter" && b.noi == "kilo" && a.ma == b.ma;
        let mut chon: Vec<Con> = vec![];
        {
            let mut so = khoa_an_toan(&self.so);
            ds.retain(|c| con_moi(&so, c.noi));
            if ds.is_empty() {
                return false;
            }
            // dùng được ngay danh sách mới trong lúc còn đang thử; con đã thử lần trước thì tạm giữ kết quả cũ
            for i in 0..ds.len() {
                let cu = so.ds.iter().chain(&ds).find(|x| x.khoa() == ds[i].khoa() || sinh_doi(&ds[i], x)).cloned();
                if let Some(x) = cu {
                    (ds[i].thu, ds[i].diem, ds[i].bai) = (x.thu, x.diem, x.bai);
                }
            }
            so.nghi.retain(|k, _| !noi.iter().any(|n| k.split('/').next() == Some(n.ma)));
            so.ds.retain(|c| !noi.iter().any(|n| n.ma == c.noi));
            so.ds.extend(ds.iter().cloned());
            let mut dem: HashMap<&str, usize> = HashMap::new();
            for c in ds.iter().filter(|c| !so.ds.iter().any(|x| sinh_doi(c, x))) {
                let n = dem.entry(c.noi).or_default();
                *n += 1;
                if *n <= if c.noi == "openrouter" { 6 } else { 14 } {
                    chon.push(c.clone());
                }
            }
            so.tong += chon.len();
        }
        let bat_dau = Instant::now();
        // cho từng con trong danh sách viết thử, sáu con một lúc; trả về các con đang bận
        let mot_luot = |ds: &[Con], dem: bool| -> Vec<Con> {
            let (ke, ban) = (AtomicUsize::new(0), Mutex::new(vec![]));
            thread::scope(|s| {
                for _ in 0..6 {
                    s.spawn(|| {
                        while let Some(c) = ds.get(ke.fetch_add(1, Relaxed)) {
                            let bo = {
                                let so = khoa_an_toan(&self.so);
                                !Self::con_nghi(&so, c).is_zero() || !con_moi(&so, c.noi) || bat_dau.elapsed() > LAU_NHAT
                            };
                            let kq = if bo { Thu::Bo } else { self.thu(c, khoa) };
                            let mut so = khoa_an_toan(&self.so);
                            so.da += usize::from(dem);
                            match kq {
                                Thu::Xong(giay, viet) if con_moi(&so, c.noi) => {
                                    let dat = viet.is_some();
                                    let bai = viet.unwrap_or_default();
                                    for x in so.ds.iter_mut().filter(|x| x.khoa() == c.khoa() || sinh_doi(x, c)) {
                                        (x.thu, x.diem, x.bai) = (Some((giay, dat)), None, bai.clone());
                                    }
                                }
                                Thu::Ban => khoa_an_toan(&ban).push(c.clone()),
                                _ => {}
                            }
                        }
                    });
                }
            });
            ban.into_inner().unwrap_or_default()
        };
        // con đang nghẽn thì chờ rồi cho thử lại; nơi người dùng tự nối khoá thì kiên nhẫn thêm một lần
        let mut ban = mot_luot(&chon, true);
        for cho in [4, 10, 20] {
            if cho == 20 {
                ban.retain(|c| noi_cho(c.noi).khoa);
            }
            if !ban.is_empty() {
                thread::sleep(Duration::from_secs(cho));
                ban = mot_luot(&ban, false);
            }
        }
        true
    }
    /// Chấm chung mọi bài đang có, giám khảo là ba con trả lời nhanh nhất
    fn cham_bai(&self, khoa: &Khoa) {
        let (bai, giam_khao) = {
            let so = khoa_an_toan(&self.so);
            let mut ds: Vec<&Con> = so.ds.iter().filter(|c| !c.bai.is_empty() && Self::du_khoa(khoa, c)).collect();
            ds.sort_by(|a, b| a.thu.map_or(99.0, |t| t.0).total_cmp(&b.thu.map_or(99.0, |t| t.0)));
            let mut bai: Vec<Vec<String>> = vec![];
            for c in &ds {
                if !bai.contains(&c.bai) {
                    bai.push(c.bai.clone());
                }
            }
            bai.truncate(26);
            let gk: Vec<Con> = ds.into_iter().filter(|c| Self::con_nghi(&so, c).is_zero()).take(3).cloned().collect();
            (bai, gk)
        };
        let phieu = self.phieu(&giam_khao, &bai, khoa);
        let mut so = khoa_an_toan(&self.so);
        for (b, ten) in bai.iter().zip('A'..='Z') {
            if let Some(d) = diem_giua(&phieu, ten) {
                so.ds.iter_mut().filter(|x| x.bai == *b).for_each(|x| x.diem = Some(d));
            }
        }
    }
    fn thu(&self, c: &Con, khoa: &Khoa) -> Thu {
        let t = Instant::now();
        let h = Hoi { loi: vec![(true, BAI_THU.into())], ..Default::default() };
        let co_khoa = noi_cho(c.noi).khoa;
        let r = self.goi(c, &h, khoa, if co_khoa { CHO_THU_KHOA } else { CHO_THU });
        let giay = t.elapsed().as_secs_f32();
        match r {
            Ok(Ok((chu, _))) => Thu::Xong(giay, doc_bai(&chu)),
            Ok(Err(Hong::Ban(_))) => Thu::Ban,
            Ok(Err(Hong::BoNoi)) => {
                self.cho_nghi(c.noi.into(), NGHI);
                Thu::Bo
            }
            // chậm là do đang đông khách, chưa phải là dở
            Err(e) if e.ma == "mat_mang" || co_khoa => Thu::Bo,
            Ok(Err(Hong::BoCon)) | Err(_) => Thu::Xong(giay, None),
        }
    }
    /// Các giám khảo chấm cùng lúc, mỗi người một phiếu. Chỉ có một bài thì khỏi chấm.
    fn phieu(&self, giam_khao: &[Con], bai: &[Vec<String>], khoa: &Khoa) -> Vec<Value> {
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
        let n = crate::hang::Noi::default();
        let t = TimAi::moi(crate::hang::may_goi(150), vec![("ovh", n.ovh), ("kilo", n.kilo)], &d);
        t.tim(&Khoa::default(), true);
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
    /// Máy chủ giả: con tên có chữ «cham» trả lời sau 3 giây, «ban» thì báo đông khách, «lan_dau» chỉ bận lần đầu
    /// và hẹn một giây sau quay lại, còn lại trả lời ngay
    fn may_gia() -> (String, Arc<Mutex<Vec<String>>>) {
        use std::io::{Read, Write};
        let nghe = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let goc = format!("http://{}/v1", nghe.local_addr().unwrap());
        let so = Arc::new(Mutex::new(vec![]));
        let ghi = so.clone();
        thread::spawn(move || {
            for mut k in nghe.incoming().flatten() {
                let ghi = ghi.clone();
                thread::spawn(move || {
                    let (mut b, mut t) = (vec![], [0; 4096]);
                    let v: Value = loop {
                        let n = k.read(&mut t).unwrap_or(0);
                        b.extend_from_slice(&t[..n]);
                        let than = b.windows(4).position(|w| w == b"\r\n\r\n").map(|i| &b[i + 4..]);
                        if let Some(v) = than.and_then(|x| serde_json::from_slice(x).ok()) {
                            break v;
                        }
                        if n == 0 {
                            return;
                        }
                    };
                    let ma = v["model"].as_str().unwrap_or("").to_string();
                    let da_hoi = {
                        let mut g = ghi.lock().unwrap();
                        g.push(ma.clone());
                        g.iter().filter(|x| **x == ma).count() > 1
                    };
                    if ma.contains("cham") {
                        thread::sleep(Duration::from_secs(3));
                    }
                    let (dau, than) = if ma.contains("lan_dau") && !da_hoi {
                        ("429 Too Many Requests\r\nretry-after: 1", json!({ "error": { "message": "busy" } }))
                    } else if ma.contains("ban") {
                        ("429 Too Many Requests", json!({ "error": { "message": "busy" } }))
                    } else {
                        ("200 OK", json!({ "choices": [{ "message": { "content": format!("bài của {ma}") }, "finish_reason": "stop" }] }))
                    };
                    let than = than.to_string();
                    let _ = write!(k, "HTTP/1.1 {dau}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{than}", than.len());
                });
            }
        });
        (goc, so)
    }
    /// Các con xếp sẵn từ mạnh tới yếu, chờ chỉ bằng một phần trăm thời gian thật
    fn bo_gia(ten: &str, ds: &[&str]) -> (Arc<TimAi>, Arc<Mutex<Vec<String>>>) {
        let (goc, so) = may_gia();
        let d = std::env::temp_dir().join(format!("xuong_hoi_{ten}_{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let mut t = TimAi::moi(crate::hang::may_goi(30), vec![("kilo", goc)], &d);
        t.nhip = 0.01;
        t.so.lock().unwrap().ds = ds
            .iter()
            .enumerate()
            .map(|(i, ma)| Con {
                noi: "kilo",
                ma: ma.to_string(),
                ten: ma.to_string(),
                manh: 50,
                vao: 100_000,
                ra: 8_000,
                anh: false,
                thu: Some((5.0, true)),
                diem: Some(9.0 - i as f32),
                bai: vec![],
            })
            .collect();
        let _ = fs::remove_dir_all(&d);
        (Arc::new(t), so)
    }
    fn hoi_gia(t: &Arc<TimAi>, con: bool) -> (Result<String, &'static str>, f32) {
        let luc = Instant::now();
        let h = Hoi { loi: vec![(true, "viết đi".into())], ..Default::default() };
        let r = t.hoi(&h, &Khoa::default(), &|| con);
        (r.map(|x| x.0).map_err(|e| e.ma), luc.elapsed().as_secs_f32())
    }
    #[test]
    fn nho_them_khi_cham() {
        let (t, so) = bo_gia("cham", &["a-cham", "b", "c"]);
        let (r, giay) = hoi_gia(&t, true);
        assert_eq!(r, Ok("bài của b".into()));
        assert!(giay < 2.0, "chờ tới {giay} giây");
        assert_eq!(*so.lock().unwrap(), ["a-cham", "b"]);
        // con chậm được nghỉ, câu sau hỏi thẳng con nhanh
        assert_eq!(hoi_gia(&t, true).0, Ok("bài của b".into()));
        assert_eq!(*so.lock().unwrap(), ["a-cham", "b", "b"]);
    }
    #[test]
    fn het_ban_thi_hoi_lai() {
        // con mạnh nhất bận một giây, trong lúc đó con kế viết chậm: hết bận là hỏi lại ngay
        let (t, so) = bo_gia("lan_dau", &["a-lan_dau", "b-cham"]);
        let (r, giay) = hoi_gia(&t, true);
        assert_eq!(r, Ok("bài của a-lan_dau".into()));
        assert!((0.9..2.5).contains(&giay), "mất {giay} giây");
        assert_eq!(*so.lock().unwrap(), ["a-lan_dau", "b-cham", "a-lan_dau"]);
    }
    #[test]
    fn dang_nghi_thi_hen_lai() {
        // mọi con đều đang nghỉ ít phút thì hẹn đúng lúc, không báo hết lượt
        let (t, so) = bo_gia("nghi", &["a", "b"]);
        t.cho_nghi("kilo/a".into(), Duration::from_secs(40));
        t.cho_nghi("kilo/b".into(), Duration::from_secs(20));
        let e = t.hoi(&Hoi { loi: vec![(true, "viết đi".into())], ..Default::default() }, &Khoa::default(), &|| true);
        let e = e.unwrap_err();
        assert!(e.ma == "rate_limited" && !e.het_luot && (15.0..=20.0).contains(&e.cho), "{e:?}");
        assert!(so.lock().unwrap().is_empty());
        assert!(t.co(&Khoa::default(), false));
        t.cho_nghi("kilo".into(), NGHI);
        let e = t.hoi(&Hoi { loi: vec![(true, "viết đi".into())], ..Default::default() }, &Khoa::default(), &|| true);
        assert!(e.unwrap_err().het_luot);
        assert!(!t.co(&Khoa::default(), false));
    }
    #[test]
    fn mot_con_la_du() {
        let (t, so) = bo_gia("nhanh", &["a", "b"]);
        assert_eq!(hoi_gia(&t, true).0, Ok("bài của a".into()));
        assert_eq!(*so.lock().unwrap(), ["a"]);
    }
    #[test]
    fn con_ban_thi_doi() {
        let (t, so) = bo_gia("ban", &["a-ban", "b"]);
        let (r, giay) = hoi_gia(&t, true);
        assert_eq!(r, Ok("bài của b".into()));
        assert!(giay < 1.0, "chờ tới {giay} giây");
        assert_eq!(*so.lock().unwrap(), ["a-ban", "b"]);
        let (t, _) = bo_gia("ban_het", &["a-ban", "b-ban"]);
        assert_eq!(hoi_gia(&t, true).0, Err("rate_limited"));
    }
    #[test]
    fn bam_dung() {
        let (t, _) = bo_gia("dung", &["a-cham"]);
        let (r, giay) = hoi_gia(&t, false);
        assert_eq!(r, Err("aborted"));
        assert!(giay < 1.5, "chờ tới {giay} giây");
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
            ("GLM-5.4", "", "GLM 5.4"),
            ("Qwen4-35B-A3B", "", "Qwen4 35B"),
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
    fn chi_goi_con_mien_phi() {
        let gia0 =
            |id: &str| json!({ "id": id, "context_length": 262144, "pricing": { "prompt": "0", "completion": "0" } });
        let ten = |noi: usize, ds: &[Value]| loc(&CAC_NOI[noi], ds).into_iter().map(|c| c.ma).collect::<Vec<_>>();
        // NVIDIA chỉ cho dùng thử, cửa chung thì bốc trúng con nào không biết trước
        let mut thu = gia0("hang/moi-400b:free");
        thu["description"] = json!("Free endpoint. Trial use only - do not submit personal data.");
        let ds = [
            gia0("nvidia/nemotron-3-ultra-550b-a55b:free"),
            gia0("kilo-auto/free"),
            gia0("openrouter/free"),
            thu,
            gia0("particle-ai/particle-1:free"),
        ];
        assert_eq!(ten(1, &ds), ["particle-ai/particle-1:free"]);
        // FPT để bản miễn phí và bản tính tiền của cùng một con cạnh nhau
        let ds =
            ["Z.ai:GLM-5.4", "GLM-5.4", "DeepSeek-V4.1-Flash", "Qwen4-35B-A3B", "GLM-5.3"].map(|m| json!({ "id": m }));
        let mut v = ten(3, &ds);
        v.sort();
        assert_eq!(v, ["GLM-5.4", "Qwen4-35B-A3B"]);
        // danh sách của FPT không ghi con nào xem được ảnh
        assert!(loc(&CAC_NOI[3], &ds).iter().all(|c| c.anh && c.vao > 1_000_000));
        let ds = ["glm-5.4", "glm-4.7", "glm-4.7-flash", "glm-4.7-flashx"].map(|m| json!({ "id": m }));
        assert_eq!(ten(4, &ds), ["glm-4.7-flash"]);
    }
    #[test]
    fn mo_lop_boc() {
        let trong = json!({ "choices": [{ "message": { "content": "Chào" }, "finish_reason": "stop" }] });
        let (ma, v) = mo_boc(200, json!({ "code": 200, "message": "ok", "data": trong }));
        assert_eq!((ma, doc_chu(&v)), (200, ("Chào".to_string(), false)));
        assert_eq!(mo_boc(200, trong.clone()), (200, trong));
        // mã 200 mà bên trong là lỗi
        assert_eq!(mo_boc(200, json!({ "code": 429, "message": "slow down" })).0, 429);
        assert_eq!(mo_boc(200, json!({ "error": { "message": "boom" } })).0, 502);
        assert_eq!(mo_boc(401, json!({ "error": { "code": 401 } })).0, 401);
    }
    #[test]
    fn ghep_tung_doan() {
        let ghep = |s: &str| ghep_dan(s.lines().map(|l| Ok(l.to_string())));
        let v = ghep("data: {\"choices\":[{\"delta\":{\"role\":\"assistant\",\"reasoning_content\":\"nghĩ\"}}]}\n\ndata: {\"choices\":[{\"delta\":{\"content\":\"Chào \"}}]}\n\ndata: {\"code\":200,\"data\":{\"choices\":[{\"delta\":{\"content\":\"bạn\"},\"finish_reason\":\"stop\"}]}}\n\ndata: {\"choices\":[],\"usage\":{}}\n\ndata: [DONE]\n").unwrap();
        assert_eq!(doc_chu(&v), ("Chào bạn".to_string(), false));
        // đứt giữa chừng thì không lấy nửa câu
        assert!(ghep("data: {\"choices\":[{\"delta\":{\"content\":\"Chào\"}}]}\n").is_err());
        let v = ghep("data: {\"code\":529,\"message\":\"Server error\"}\n").unwrap();
        assert_eq!(mo_boc(200, v).0, 529);
    }
    #[test]
    fn hieu_loi() {
        let (ovh, kilo, or, fpt) = (&CAC_NOI[0], &CAC_NOI[1], &CAC_NOI[2], &CAC_NOI[3]);
        assert_eq!(hieu(ovh, 429, 0.0, &Value::Null), Hong::Ban(31.0));
        let v = json!({ "error_type": "rate_limit_exceeded", "message": "x", "error": { "code": "PROMOTION_MODEL_LIMIT_REACHED", "message": "sign up" } });
        assert_eq!(hieu(kilo, 429, 0.0, &v), Hong::BoNoi);
        let v =
            json!({ "error": { "code": 429, "message": "Rate limit exceeded: free-models-per-day. Add 10 credits" } });
        assert_eq!(hieu(or, 429, 0.0, &v), Hong::BoNoi);
        assert_eq!(hieu(or, 404, 0.0, &json!({ "error": { "message": "No endpoints found" } })), Hong::BoCon);
        assert_eq!(hieu(ovh, 401, 0.0, &Value::Null), Hong::BoNoi);
        // OVHcloud báo chờ gần sáu ngày
        assert_eq!(hieu(ovh, 429, 496385.0, &json!({ "message": "API rate limit exceeded" })), Hong::BoNoi);
        let v = json!({ "error": { "code": "PAID_MODEL_AUTH_REQUIRED", "message": "You need to sign in to use this model." } });
        assert_eq!(hieu(kilo, 401, 0.0, &v), Hong::BoCon);
        // khoá đúng nhưng chỉ được gọi con khác
        let v = json!({ "code": 403, "message": "Forbidden", "description": "Model 'Qwen4-35B-A3B' is not allowed for this API key." });
        assert_eq!(hieu(fpt, 403, 0.0, &v), Hong::BoCon);
        let v = json!({ "code": 401, "message": "Access denied", "description": "Invalid API Key" });
        assert_eq!(hieu(fpt, 401, 0.0, &v), Hong::BoNoi);
        let v = json!({ "code": 529, "message": "Server error", "description": "Server overloaded: all generation slots are busy right now." });
        assert_eq!(hieu(fpt, 529, 0.0, &v), Hong::Ban(20.0));
        // hết tiền thưởng hoặc hết đợt
        assert_eq!(hieu(fpt, 402, 0.0, &Value::Null), Hong::BoNoi);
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
            bai: vec![],
        };
        // tên to mà viết dở thì đứng sau; điểm bằng nhau thì con nhanh đứng trước; chưa thử đứng sau con đã đạt
        let hay = con(43, Some((8.0, true)), Some(9.0)).hang();
        assert!(hay < con(98, Some((3.0, true)), Some(6.0)).hang());
        assert!(hay < con(43, Some((30.0, true)), Some(9.0)).hang());
        assert!(con(43, Some((8.0, true)), Some(3.0)).hang() < con(98, None, None).hang());
    }
}
