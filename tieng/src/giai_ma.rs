//! Đọc tệp âm thanh (mp3, m4a, wav, flac, ogg) và đổi tần số lấy mẫu.
use symphonia::core::{
    codecs::audio::AudioDecoderOptions,
    errors::Error,
    formats::{probe::Hint, FormatOptions, TrackType},
    io::MediaSourceStream,
    meta::MetadataOptions,
};
/// Một đoạn tiếng: mỗi kênh một dãy mẫu
#[derive(Clone, Debug, Default)]
pub struct Am {
    pub hz: u32,
    pub k: Vec<Vec<f32>>,
}
impl Am {
    pub fn moi(hz: u32, x: Vec<f32>) -> Am {
        Am { hz, k: vec![x] }
    }
    pub fn so_mau(&self) -> usize {
        self.k.first().map_or(0, |k| k.len())
    }
    pub fn dai(&self) -> f32 {
        self.so_mau() as f32 / self.hz.max(1) as f32
    }
    /// Gộp mọi kênh thành một
    pub fn mono(&self) -> Vec<f32> {
        match self.k.len() {
            0 => vec![],
            1 => self.k[0].clone(),
            n => (0..self.so_mau()).map(|i| self.k.iter().map(|k| k[i]).sum::<f32>() / n as f32).collect(),
        }
    }
    pub fn ve_hz(&self, hz: u32) -> Am {
        if hz == self.hz {
            return self.clone();
        }
        Am { hz, k: self.k.iter().map(|k| doi_hz(k, self.hz, hz)).collect() }
    }
}
/// Giải mã cả tệp
pub fn giai_ma(b: Vec<u8>) -> Result<Am, String> {
    let s = MediaSourceStream::new(Box::new(std::io::Cursor::new(b)), Default::default());
    let mut f = symphonia::default::get_probe()
        .probe(&Hint::new(), s, FormatOptions::default(), MetadataOptions::default())
        .map_err(|_| "Mình không đọc được loại tệp này. Bạn thử mp3, wav hoặc m4a nhé.".to_string())?;
    let t = f.default_track(TrackType::Audio).ok_or("Tệp này không có tiếng.")?;
    let id = t.id;
    let p = t.codec_params.as_ref().and_then(|p| p.audio()).ok_or("Tệp này không có tiếng.")?;
    let mut d = symphonia::default::get_codecs()
        .make_audio_decoder(p, &AudioDecoderOptions::default())
        .map_err(|_| "Mình chưa đọc được kiểu nén của tệp này. Bạn đổi sang mp3 hoặc wav nhé.".to_string())?;
    let mut o = Am::default();
    let mut v: Vec<Vec<f32>> = vec![];
    while let Ok(Some(p)) = f.next_packet() {
        if p.track_id != id {
            continue;
        }
        match d.decode(&p) {
            Ok(a) => {
                o.hz = a.spec().rate();
                a.copy_to_vecs_planar(&mut v);
                if o.k.len() < v.len() {
                    let n = o.so_mau();
                    o.k.resize(v.len(), vec![0.0; n]);
                }
                for (k, x) in o.k.iter_mut().zip(&v) {
                    k.extend_from_slice(x);
                }
            }
            Err(Error::DecodeError(_)) => {}
            Err(_) => break,
        }
    }
    if o.so_mau() == 0 {
        return Err("Tệp này không có tiếng nào.".into());
    }
    o.k.truncate(2);
    Ok(o)
}
/// Đổi tần số lấy mẫu bằng hàm sinc có cửa sổ
pub fn doi_hz(x: &[f32], tu: u32, toi: u32) -> Vec<f32> {
    if tu == toi {
        return x.to_vec();
    }
    doi_nhip(x, tu as f64 / toi as f64)
}
/// Phát nhanh `r` lần: ngắn lại và cao giọng lên
pub fn doi_nhip(x: &[f32], r: f64) -> Vec<f32> {
    if x.is_empty() || (r - 1.0).abs() < 1e-6 {
        return x.to_vec();
    }
    let fc = (1.0 / r).min(1.0) * 0.96;
    let nua = (14.0 / fc).ceil();
    const M: usize = 256;
    let bang: Vec<f32> = (0..=(nua as usize + 1) * M)
        .map(|i| {
            let t = i as f64 / M as f64;
            if t >= nua {
                return 0.0;
            }
            let s = if t < 1e-9 {
                1.0
            } else {
                let a = std::f64::consts::PI * t * fc;
                a.sin() / a
            };
            let c = std::f64::consts::PI * t / nua;
            let w = 0.42 + 0.5 * c.cos() + 0.08 * (2.0 * c).cos();
            (s * w * fc) as f32
        })
        .collect();
    let n = (x.len() as f64 / r).floor() as usize;
    let nua = nua as isize;
    (0..n)
        .map(|i| {
            let p = i as f64 * r;
            let g = p.floor() as isize;
            let l = (p - g as f64) as f32;
            let (a, b) = ((g - nua + 1).max(0), (g + nua).min(x.len() as isize - 1));
            let mut s = 0.0;
            for j in a..=b {
                let t = ((j - g) as f32 - l).abs() * M as f32;
                let k = t as usize;
                let f = t - k as f32;
                s += x[j as usize] * (bang[k] + (bang[k + 1] - bang[k]) * f);
            }
            s
        })
        .collect()
}
/// Cắt khoảng im ở hai đầu, chừa lại `chua` giây
pub fn cat_im(x: &[f32], hz: u32, chua: f32) -> Vec<f32> {
    let b = (hz as usize / 100).max(1);
    let m: Vec<f32> = x.chunks(b).map(|c| (c.iter().map(|v| v * v).sum::<f32>() / c.len() as f32).sqrt()).collect();
    let to = m.iter().fold(0.0f32, |a, v| a.max(*v));
    if to < 1e-4 {
        return x.to_vec();
    }
    let ng = to * 0.03;
    let (Some(a), Some(z)) = (m.iter().position(|v| *v > ng), m.iter().rposition(|v| *v > ng)) else {
        return x.to_vec();
    };
    let c = (chua * hz as f32) as usize;
    x[(a * b).saturating_sub(c)..((z + 1) * b + c).min(x.len())].to_vec()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn doi_tan_so_giu_nguyen_am() {
        let f = 440.0f32;
        let x: Vec<f32> = (0..24000).map(|i| (i as f32 / 24000.0 * f * std::f32::consts::TAU).sin()).collect();
        let y = doi_hz(&x, 24000, 44100);
        assert!((y.len() as i32 - 44100).abs() < 3);
        let e = (2000..42000)
            .map(|i| {
                let d = y[i] - (i as f32 / 44100.0 * f * std::f32::consts::TAU).sin();
                d * d
            })
            .sum::<f32>()
            / 40000.0;
        assert!(e.sqrt() < 0.01, "sai {}", e.sqrt());
    }
    #[test]
    fn cat_dau_cuoi_im() {
        let mut x = vec![0.0; 44100];
        x.extend((0..22050).map(|i| (i as f32 * 0.05).sin() * 0.5));
        x.extend(vec![0.0; 44100]);
        let y = cat_im(&x, 44100, 0.05);
        assert!((y.len() as f32 / 44100.0 - 0.6).abs() < 0.03, "{}", y.len());
    }
}
