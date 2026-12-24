//! Giọng đọc: chạy model Supertonic 3 (31 ngôn ngữ, 10 giọng) hoàn toàn bằng Rust.
//! Bốn bước: đoán độ dài → mã hoá chữ → khử nhiễu vài vòng → dựng thành sóng âm 44,1 kHz.
use rten::{Model, NodeId, ValueOrView};
use rten_tensor::prelude::*;
use rten_tensor::{NdTensor, Tensor};
use unicode_normalization::UnicodeNormalization;

pub mod goi;
pub mod trung;
pub const HZ: usize = 44100;
const KHOI: usize = 3072;
const KENH: usize = 144;

/// Một giọng: hai bảng số mô tả chất giọng và nhịp nói. Trộn hai giọng được bằng `tron`.
#[derive(Clone)]
pub struct Chat {
    pub ttl: Vec<f32>,
    pub dp: Vec<f32>,
}
impl Chat {
    pub fn tron(&self, b: &Chat, t: f32) -> Chat {
        let m = |x: &[f32], y: &[f32]| x.iter().zip(y).map(|(p, q)| p + (q - p) * t).collect();
        Chat { ttl: m(&self.ttl, &b.ttl), dp: m(&self.dp, &b.dp) }
    }
}
pub struct Giong {
    dai: Model,
    chu: Model,
    khu: Model,
    song: Model,
    bang: Vec<i32>,
    pub chat: Vec<Chat>,
}

fn so(b: &[u8]) -> Vec<f32> {
    b.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()
}
fn mau(s: &mut u64) -> f32 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    ((*s >> 40) as f32 + 0.5) / 16777216.0
}

/// Làm sạch câu chữ trước khi đọc: tách dấu, đổi ngoặc và gạch nối lạ, thêm dấu chấm cuối.
pub fn chuan(t: &str, ngu: &str) -> String {
    let mut s = String::with_capacity(t.len() * 2);
    for c in t.nfkd() {
        s.push(match c {
            '–' | '‑' | '—' => '-',
            '“' | '”' | '„' | '«' | '»' => '"',
            '‘' | '’' | '´' | '`' => '\'',
            '_' | '[' | ']' | '|' | '/' | '#' | '→' | '←' | '\n' | '\t' | '…' => ' ',
            c => c,
        });
    }
    let mut s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if !s.ends_with(|c: char| ".!?;:,'\")}".contains(c)) {
        s.push('.');
    }
    format!("<{ngu}>{s}</{ngu}>")
}
fn nap1(b: Vec<u8>, ten: &str) -> Result<Model, String> {
    Model::load(b).map_err(|e| format!("{ten}: {e}"))
}
fn id(m: &Model, t: &str) -> NodeId {
    m.node_id(t).unwrap_or_else(|_| panic!("thiếu nút {t}"))
}

/// Nhịp hợp từng thứ tiếng: hệ số tốc độ (các giọng được chỉnh theo tiếng Việt) và số chữ cái mỗi giây không nên vượt
fn nhip(ngu: &str) -> (f32, f32) {
    match ngu {
        "vi" => (1.0, 15.5),
        "en" => (0.9, 16.0),
        "ja" | "ko" | "zh" | "ar" | "hi" => (0.93, f32::MAX),
        _ => (0.93, 17.0),
    }
}
impl Giong {
    pub fn nap(
        dai: Vec<u8>,
        chu: Vec<u8>,
        khu: Vec<u8>,
        song: Vec<u8>,
        bang: &[u8],
        giong: &[u8],
    ) -> Result<Giong, String> {
        let bang = bang.chunks_exact(4).map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
        let v = so(&giong[48..]);
        let n = v.len() / (12800 + 128);
        let chat = (0..n)
            .map(|i| Chat {
                ttl: v[i * 12800..(i + 1) * 12800].to_vec(),
                dp: v[n * 12800 + i * 128..n * 12800 + (i + 1) * 128].to_vec(),
            })
            .collect();
        Ok(Giong {
            dai: nap1(dai, "đoán độ dài")?,
            chu: nap1(chu, "mã hoá chữ")?,
            khu: nap1(khu, "khử nhiễu")?,
            song: nap1(song, "dựng sóng")?,
            bang,
            chat,
        })
    }
    fn chay(m: &Model, vao: Vec<(&str, ValueOrView)>, ra: &str) -> Result<Tensor<f32>, String> {
        let vao = vao.into_iter().map(|(t, v)| (id(m, t), v)).collect();
        let [r] = m.run_n(vao, [id(m, ra)], None).map_err(|e| e.to_string())?;
        r.try_into().map_err(|e| format!("{e:?}"))
    }
    /// Đọc một câu. `buoc` là số vòng khử nhiễu (5 nhanh, 8 đẹp hơn); `nhanh` là tốc độ nói.
    pub fn doc(&self, cau: &str, ngu: &str, g: &Chat, buoc: usize, nhanh: f32, hat: u64) -> Result<Vec<f32>, String> {
        let s = chuan(cau, ngu);
        let ids: Vec<i32> = s.encode_utf16().map(|c| self.bang.get(c as usize).copied().unwrap_or(-1)).collect();
        let n = ids.len();
        let ti = NdTensor::from_data([1, n], ids);
        let tm = NdTensor::<f32, 3>::full([1, 1, n], 1.0);
        let st = NdTensor::from_data([1, 50, 256], g.ttl.clone());
        let sd = NdTensor::from_data([1, 8, 16], g.dp.clone());
        let d = Self::chay(
            &self.dai,
            vec![("text_ids", ti.view().into()), ("style_dp", sd.view().into()), ("text_mask", tm.view().into())],
            "duration",
        )?;
        let (he, tran) = nhip(ngu);
        let nhanh = nhanh.max(0.3);
        let chu = cau.chars().filter(|c| c.is_alphanumeric()).count() as f32;
        // câu ngắn hay bị đoán quá gấp: giữ cho số chữ mỗi giây không vượt mức nghe kịp
        let d = (d.iter().next().copied().unwrap_or(1.0) / (nhanh * he)).max(chu / (tran * nhanh / 1.17));
        let emb = Self::chay(
            &self.chu,
            vec![("text_ids", ti.view().into()), ("style_ttl", st.view().into()), ("text_mask", tm.view().into())],
            "text_emb",
        )?;
        let dai = (d * HZ as f32).floor().max(1.0) as usize;
        let l = dai.div_ceil(KHOI);
        let mut h = hat.wrapping_mul(0x9E3779B97F4A7C15) | 1;
        for _ in 0..8 {
            mau(&mut h);
        }
        let x: Vec<f32> = (0..KENH * l)
            .map(|_| (-2.0 * mau(&mut h).max(1e-4).ln()).sqrt() * (std::f32::consts::TAU * mau(&mut h)).cos())
            .collect();
        let mut x = Tensor::from_data(&[1, KENH, l], x);
        let lm = NdTensor::<f32, 3>::full([1, 1, l], 1.0);
        let tong = NdTensor::from_data([1], vec![buoc as f32]);
        for k in 0..buoc {
            let k = NdTensor::from_data([1], vec![k as f32]);
            x = Self::chay(
                &self.khu,
                vec![
                    ("noisy_latent", x.view().into()),
                    ("text_emb", emb.view().into()),
                    ("style_ttl", st.view().into()),
                    ("latent_mask", lm.view().into()),
                    ("text_mask", tm.view().into()),
                    ("current_step", k.view().into()),
                    ("total_step", tong.view().into()),
                ],
                "denoised_latent",
            )?;
        }
        let w = Self::chay(&self.song, vec![("latent", x.view().into())], "wav_tts")?;
        let mut w: Vec<f32> = w.iter().copied().collect();
        w.truncate(dai);
        Ok(w)
    }
}
