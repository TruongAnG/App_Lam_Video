//! Đọc giọng trên máy, giống hệt cách bản web làm. Dùng để đọc sẵn lời cho video mẫu.
use crate::{dung, goc, goi};
use giong::{trung::Trung, Giong};
use loi::loi_van;
use std::{
    collections::HashMap,
    io::Write,
    path::Path,
    process::{Command, Stdio},
};
use tieng::{
    giai_ma::{cat_im, doi_hz, doi_nhip},
    HZ,
};

#[derive(Default)]
pub struct Dan {
    viet: Option<Giong>,
    trung: Option<Trung>,
}
/// Cách đọc: số thứ tự giọng trong bộ, cao độ, độ nhanh, trộn với giọng khác, số vòng làm mịn
#[derive(Clone, Copy)]
pub struct Cach {
    pub so: usize,
    pub cao: f64,
    pub nhanh: f32,
    pub tron: Option<usize>,
    pub buoc: usize,
}

fn bo(ten: &str) -> HashMap<String, Vec<u8>> {
    goi::mo(&goc().join("app").join(ten)).unwrap_or_else(|e| dung(e))
}
fn mo_viet() -> Giong {
    let mut b = bo("giong");
    let mut l = |k: &str| b.remove(k).unwrap_or_default();
    Giong::nap(l("duration_predictor"), l("text_encoder"), l("vector_estimator"), l("vocoder"), &l("idx"), &l("voice"))
        .unwrap_or_else(|e| dung(e))
}
fn mo_trung() -> Trung {
    let mut b = bo("giong_trung");
    let mut l = |k: &str| b.remove(k).unwrap_or_default();
    let (tokens, tu_dien) = (l("tokens"), l("lexicon"));
    Trung::nap(l("model"), &String::from_utf8_lossy(&tokens), &String::from_utf8_lossy(&tu_dien), &l("voices"))
        .unwrap_or_else(|e| dung(e))
}

impl Dan {
    fn mot_cau(&mut self, s: &str, ngu: &str, c: Cach, nhanh: f32, hat: u64) -> Vec<f32> {
        if ngu == "zh" {
            let y = self.trung.get_or_insert_with(mo_trung).doc(s, c.so, nhanh).unwrap_or_else(|e| dung(e));
            return doi_hz(&y, giong::trung::HZ as u32, HZ);
        }
        let g = self.viet.get_or_insert_with(mo_viet);
        let a = &g.chat[c.so % g.chat.len()];
        let chat = c.tron.map_or_else(|| a.clone(), |b| a.tron(&g.chat[b % g.chat.len()], 0.5));
        g.doc(&loi_van::chuan_doc(s, ngu), ngu, &chat, c.buoc, nhanh, hat).unwrap_or_else(|e| dung(e))
    }
    /// Đọc một đoạn lời
    pub fn doc(&mut self, loi: &str, ngu: &str, c: Cach) -> Vec<f32> {
        let nhanh = c.nhanh / c.cao as f32;
        let hat = loi::nhip::bam_chu(loi) as u64;
        let mut x: Vec<f32> = vec![];
        for (i, s) in loi_van::tach_cau(loi).iter().enumerate() {
            if i > 0 {
                x.extend(vec![0.0; (HZ as f32 * 0.16) as usize]);
            }
            x.extend(cat_im(&self.mot_cau(s, ngu, c, nhanh, hat), HZ, 0.05));
        }
        if (c.cao - 1.0).abs() > 0.005 {
            doi_nhip(&x, c.cao)
        } else {
            x
        }
    }
}

/// Ghi mp3 một kênh bằng ffmpeg
pub fn mp3(f: &Path, x: &[f32], kbps: u32) {
    let mut p = Command::new("ffmpeg")
        .args(["-y", "-loglevel", "error", "-f", "f32le", "-ar", &HZ.to_string(), "-ac", "1", "-i", "-"])
        .args(["-c:a", "libmp3lame", "-b:a", &format!("{kbps}k"), "-write_xing", "1"])
        .arg(f)
        .stdin(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| dung(format!("Cần cài ffmpeg để ghi mp3 ({e})")));
    let b: Vec<u8> = x.iter().flat_map(|v| v.clamp(-1.0, 1.0).to_le_bytes()).collect();
    p.stdin.take().unwrap().write_all(&b).unwrap();
    p.wait().unwrap();
}
