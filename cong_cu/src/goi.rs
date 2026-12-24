//! Gói bộ giọng thành các tệp vừa cỡ đặt cạnh trang: nén gzip, chia khúc dưới 30 MB,
//! bọc thành mô-đun WebAssembly chỉ mang dữ liệu (xem `giong::goi`).
use flate2::{write::GzEncoder, Compression};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::HashMap, fs, io::Write, path::Path};

const TOI_DA: usize = 30_000_000;
/// Tám giọng Trung được giữ lại trong 103 giọng gốc, xếp theo mã zf1–zf4 rồi zm1–zm4
const GIONG_TRUNG: [usize; 8] = [18, 43, 38, 57, 70, 58, 78, 102];
/// Mỗi giọng của Kokoro là 510 hàng, 256 số thực
const MOT_GIONG: usize = 510 * 256 * 4;

fn nen(b: &[u8]) -> Vec<u8> {
    let mut g = GzEncoder::new(vec![], Compression::best());
    g.write_all(b).unwrap();
    g.finish().unwrap()
}

fn ghi(ra: &Path, mo_ta: &str, ds: Vec<(&str, Vec<u8>)>) {
    fs::create_dir_all(ra).unwrap();
    println!("Đang gói giọng…");
    let goi: Vec<(&str, usize, Vec<u8>)> = std::thread::scope(|s| {
        let t: Vec<_> = ds.into_iter().map(|(ten, b)| s.spawn(move || (ten, b.len(), nen(&b)))).collect();
        t.into_iter().map(|t| t.join().unwrap()).collect()
    });
    let mut muc = vec![];
    for (ten, co, b) in goi {
        let n = b.len().div_ceil(TOI_DA).max(1);
        let mut tep = vec![];
        for (i, khuc) in b.chunks(b.len().div_ceil(n).max(1)).enumerate() {
            let f = if n > 1 { format!("{ten}_{}.wasm", i + 1) } else { format!("{ten}.wasm") };
            let s = giong::goi::boc(khuc);
            fs::write(ra.join(&f), &s).unwrap();
            tep.push(json!([f, s.len()]));
        }
        let ma: String = Sha256::digest(&b).iter().map(|x| format!("{x:02x}")).collect();
        muc.push(json!({ "ten": ten, "co": co, "tep": tep, "sha256_nen": ma }));
    }
    let muc = json!({ "mo_ta": mo_ta, "muc": muc });
    fs::write(ra.join("muc_luc.json"), serde_json::to_string_pretty(&muc).unwrap()).unwrap();
}

fn doc(d: &Path, f: &str) -> Vec<u8> {
    fs::read(d.join(f)).unwrap_or_else(|e| crate::dung(format!("{}: {e}", d.join(f).display())))
}

pub fn supertonic(tu: &Path, ra: &Path) {
    let ds = [
        ("duration_predictor", "duration_predictor.int8.onnx"),
        ("text_encoder", "text_encoder.int8.onnx"),
        ("vector_estimator", "vector_estimator.int8.onnx"),
        ("vocoder", "vocoder.int8.onnx"),
        ("idx", "unicode_indexer.bin"),
        ("voice", "voice.bin"),
    ];
    let mo_ta = "Mô hình đọc giọng Supertonic 3 (bản int8). Mã nguồn MIT, mô hình OpenRAIL-M, của Supertone Inc. Dữ liệu là tệp ONNX nén gzip, chia khúc, nằm trong phần tự do tên giong của mô-đun WebAssembly.";
    ghi(ra, mo_ta, ds.map(|(ten, f)| (ten, doc(tu, f))).to_vec());
}

pub fn kokoro(tu: &Path, ra: &Path) {
    let v = doc(tu, "voices.bin");
    let giong = GIONG_TRUNG.iter().flat_map(|i| v[i * MOT_GIONG..(i + 1) * MOT_GIONG].to_vec()).collect();
    let mo_ta = "Mô hình đọc giọng Kokoro v1.1-zh (bản int8), giấy phép Apache-2.0, của hexgrad; tám giọng chọn từ 103 giọng gốc. Dữ liệu nén gzip, chia khúc, nằm trong phần tự do tên giong của mô-đun WebAssembly.";
    ghi(
        ra,
        mo_ta,
        vec![
            ("model", doc(tu, "model.int8.onnx")),
            ("tokens", doc(tu, "tokens.txt")),
            ("lexicon", doc(tu, "lexicon-zh.txt")),
            ("voices", giong),
        ],
    );
}

/// Đọc lại một bộ đã gói, để làm video mẫu ngay trên máy
pub fn mo(d: &Path) -> Result<HashMap<String, Vec<u8>>, String> {
    let thieu = |f: &Path, e: std::io::Error| format!("{}: {e}. Chạy `cargo giong` trước.", f.display());
    let f = d.join("muc_luc.json");
    let muc: Value = serde_json::from_slice(&fs::read(&f).map_err(|e| thieu(&f, e))?).map_err(|e| e.to_string())?;
    let mut ra = HashMap::new();
    for x in muc["muc"].as_array().ok_or("mục lục giọng hỏng")? {
        let mut g = flate2::write::GzDecoder::new(vec![]);
        for t in x["tep"].as_array().ok_or("mục lục giọng hỏng")? {
            let f = d.join(t[0].as_str().unwrap_or(""));
            let b = fs::read(&f).map_err(|e| thieu(&f, e))?;
            g.write_all(giong::goi::mo(&b).ok_or("tệp giọng hỏng")?).map_err(|e| e.to_string())?;
        }
        ra.insert(x["ten"].as_str().unwrap_or("").to_string(), g.finish().map_err(|e| e.to_string())?);
    }
    Ok(ra)
}
