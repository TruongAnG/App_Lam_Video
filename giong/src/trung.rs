//! Giọng tiếng Trung: model Kokoro v1.1-zh (Apache-2.0), hơn 100 giọng nam nữ, chạy bằng Rust thuần.
//! Chữ Hán → tách từ theo từ điển → chú âm và thanh điệu → sóng âm 24 kHz.
use rten::{Model, NodeId, ValueOrView};
use rten_tensor::prelude::*;
use rten_tensor::{NdTensor, Tensor};
use std::collections::HashMap;
pub const HZ: usize = 24000;
/// Mỗi giọng là một bảng 510 hàng × 256 số, chọn hàng theo độ dài câu
pub struct Trung {
    m: Model,
    tu: HashMap<String, Vec<i32>>,
    dai_nhat: usize,
    ky: HashMap<char, i32>,
    giong: Vec<Vec<f32>>,
    vao: [NodeId; 3],
    ra: NodeId,
}
const HANG: usize = 510;
impl Trung {
    /// `ky` là bảng ký hiệu "ㄧ 127", `tu_dien` là từ điển "你好 ㄋ ㄧ 2 ㄏ ㄠ 3", `giong` là các bảng giọng nối nhau
    pub fn nap(model: Vec<u8>, ky: &str, tu_dien: &str, giong: &[u8]) -> Result<Trung, String> {
        let m = rten::ModelOptions::with_all_ops()
            .shape_inference(rten::ShapeInferenceMode::Off)
            .load(model)
            .map_err(|e| format!("giọng Trung: {e}"))?;
        let mut k = HashMap::new();
        for l in ky.lines() {
            let l = l.trim_end_matches('\r');
            let Some(i) = l.rfind(' ') else { continue };
            if let (Some(c), Ok(n)) = (l[..i].chars().next(), l[i + 1..].parse()) {
                k.insert(c, n);
            }
        }
        let mut tu = HashMap::new();
        let mut d = 1;
        for l in tu_dien.lines() {
            let mut p = l.split_whitespace();
            let Some(w) = p.next() else { continue };
            let ids: Vec<i32> = p.filter_map(|x| x.chars().next().and_then(|c| k.get(&c).copied())).collect();
            d = d.max(w.chars().count());
            tu.entry(w.to_string()).or_insert(ids);
        }
        let v: Vec<f32> = giong.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
        let id = |t: &str| m.node_id(t).map_err(|e| e.to_string());
        let vao = [id("tokens")?, id("style")?, id("speed")?];
        let ra = id("audio")?;
        Ok(Trung {
            vao,
            ra,
            m,
            tu,
            dai_nhat: d.min(10),
            ky: k,
            giong: v.chunks_exact(HANG * 256).map(|c| c.to_vec()).collect(),
        })
    }
    pub fn so_giong(&self) -> usize {
        self.giong.len()
    }
    /// Đổi câu thành các chuỗi ký hiệu, cắt ở dấu câu khi quá dài
    pub fn am(&self, s: &str) -> Vec<Vec<i32>> {
        let c: Vec<char> = chuan(s).chars().collect();
        let mut o = vec![vec![]];
        let mut i = 0;
        let them = |o: &mut Vec<Vec<i32>>, v: &[i32]| {
            if o.last().unwrap().len() + v.len() > 480 {
                o.push(vec![]);
            }
            o.last_mut().unwrap().extend_from_slice(v);
        };
        while i < c.len() {
            if la_han(c[i]) {
                let mut n = self.dai_nhat.min(c.len() - i);
                loop {
                    let w: String = c[i..i + n].iter().collect();
                    if let Some(v) = self.tu.get(&w) {
                        let mut v = v.clone();
                        if n == 1 && matches!(c[i], '不' | '一') {
                            let sau =
                                c.get(i + 1).and_then(|x| self.tu.get(&x.to_string())).and_then(|v| v.last().copied());
                            let bon = self.ky.get(&'4').copied();
                            let hai = self.ky[&'2'];
                            if let Some(t) = v.last_mut() {
                                if sau.is_some() && sau == bon {
                                    *t = hai
                                } else if c[i] == '一' && sau.is_some() && c.get(i.wrapping_sub(1)) != Some(&'第') {
                                    *t = bon.unwrap_or(*t)
                                }
                            }
                        }
                        them(&mut o, &v);
                        i += n;
                        break;
                    }
                    n -= 1;
                    if n == 0 {
                        i += 1;
                        break;
                    }
                }
                continue;
            }
            if let Some(k) = self.ky.get(&c[i]) {
                let cau = matches!(c[i], '.' | '!' | '?');
                if !(c[i] == ' ' && o.last().unwrap().is_empty()) {
                    them(&mut o, &[*k]);
                }
                if cau && o.last().unwrap().len() > 200 {
                    o.push(vec![]);
                }
            }
            i += 1;
        }
        o.retain(|v| v.len() > 1);
        o
    }
    pub fn doc(&self, s: &str, giong: usize, nhanh: f32) -> Result<Vec<f32>, String> {
        let g = self.giong.get(giong).ok_or("không có giọng này")?;
        let mut o: Vec<f32> = vec![];
        for a in self.am(s) {
            let n = a.len();
            let mut ids = vec![0i32];
            ids.extend(a);
            ids.push(0);
            let l = ids.len();
            let k = n.min(HANG - 1);
            let t = NdTensor::from_data([1, l], ids);
            let st = NdTensor::from_data([1, 256], g[k * 256..(k + 1) * 256].to_vec());
            let sp = NdTensor::from_data([1], vec![nhanh.clamp(0.5, 2.0)]);
            let vao: Vec<(NodeId, ValueOrView)> =
                vec![(self.vao[0], t.view().into()), (self.vao[1], st.view().into()), (self.vao[2], sp.view().into())];
            let [r] = self.m.run_n(vao, [self.ra], None).map_err(|e| e.to_string())?;
            let r: Tensor<f32> = r.try_into().map_err(|e| format!("{e:?}"))?;
            o.extend(r.iter().copied());
        }
        Ok(o)
    }
}
fn la_han(c: char) -> bool {
    ('\u{4e00}'..'\u{a000}').contains(&c) || ('\u{3400}'..'\u{4dc0}').contains(&c)
}
const CS: [&str; 10] = ["零", "一", "二", "三", "四", "五", "六", "七", "八", "九"];
fn bon_so(n: u64) -> String {
    let mut o = String::new();
    let mut khong = false;
    for (i, d) in [1000u64, 100, 10, 1].into_iter().enumerate() {
        let c = (n / d % 10) as usize;
        if c == 0 {
            khong = !o.is_empty();
            continue;
        }
        if khong {
            o.push('零');
            khong = false;
        }
        if !(i == 2 && c == 1 && o.is_empty()) {
            o.push_str(CS[c]);
        }
        o.push_str(["千", "百", "十", ""][i]);
    }
    o
}
/// Đọc số nguyên thành chữ Hán
pub fn so_trung(n: u64) -> String {
    if n == 0 {
        return "零".into();
    }
    let mut p = vec![];
    let mut m = n;
    while m > 0 {
        p.push(m % 10000);
        m /= 10000;
    }
    let mut o = String::new();
    let mut khong = false;
    for i in (0..p.len()).rev() {
        if p[i] == 0 {
            khong = !o.is_empty();
            continue;
        }
        if !o.is_empty() && (khong || p[i] < 1000) {
            o.push('零');
        }
        khong = false;
        o.push_str(&bon_so(p[i]));
        o.push_str(["", "万", "亿", "万亿"][i.min(3)]);
    }
    o
}
/// Đổi dấu câu, số, phần trăm sang dạng đọc được
pub fn chuan(s: &str) -> String {
    let c: Vec<char> = s
        .chars()
        .map(|c| match c {
            '，' | '、' => ',',
            '。' | '．' => '.',
            '！' => '!',
            '？' => '?',
            '；' => ';',
            '：' => ':',
            '（' => '(',
            '）' => ')',
            '《' | '》' | '「' | '」' | '『' | '』' => '"',
            '～' | '~' => '-',
            '·' => ' ',
            c if ('\u{ff01}'..'\u{ff5f}').contains(&c) => char::from_u32(c as u32 - 0xfee0).unwrap_or(c),
            c => c,
        })
        .collect();
    let mut o = String::new();
    let mut i = 0;
    while i < c.len() {
        if c[i].is_ascii_digit() {
            let a = i;
            while i < c.len()
                && (c[i].is_ascii_digit()
                    || (matches!(c[i], '.' | ',') && c.get(i + 1).map(|x| x.is_ascii_digit()).unwrap_or(false)))
            {
                i += 1;
            }
            let t: String = c[a..i].iter().filter(|x| **x != ',').collect();
            let pt = c.get(i) == Some(&'%');
            if pt {
                o.push_str("百分之");
                i += 1;
            }
            let (n, l) =
                t.split_once('.').map(|(a, b)| (a.to_string(), b.to_string())).unwrap_or((t.clone(), String::new()));
            let tung = |s: &str| s.chars().map(|d| CS[d as usize - 48]).collect::<String>();
            if n.len() == 4 && l.is_empty() && c.get(i) == Some(&'年')
                || n.len() > 12
                || (n.len() > 1 && n.starts_with('0'))
            {
                o.push_str(&tung(&n));
            } else {
                let v = n.parse::<u64>().unwrap_or(0);
                if v == 2
                    && matches!(c.get(i), Some('个' | '只' | '天' | '次' | '种' | '年' | '人' | '分' | '位' | '杯'))
                {
                    o.push('两')
                } else {
                    o.push_str(&so_trung(v))
                }
            }
            if !l.is_empty() {
                o.push('点');
                o.push_str(&tung(&l));
            }
            continue;
        }
        o.push(c[i]);
        i += 1;
    }
    let o = o.trim().to_string();
    if o.ends_with(['.', '!', '?']) {
        o
    } else {
        o + "."
    }
}
#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn so() {
        for (n, s) in [
            (5u64, "五"),
            (10, "十"),
            (15, "十五"),
            (105, "一百零五"),
            (1000, "一千"),
            (10050, "一万零五十"),
            (120000, "十二万"),
            (100000000, "一亿"),
        ] {
            assert_eq!(so_trung(n), s);
        }
        assert_eq!(chuan("2024年，30%的人"), "二零二四年,百分之三十的人.");
    }
}
