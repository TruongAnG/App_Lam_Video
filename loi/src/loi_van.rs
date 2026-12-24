//! Lời đọc: đếm âm tiết, chia mốc từng từ, đọc số thành chữ tiếng Việt, tách bài thành câu.
use crate::canh::*;
use std::cell::Cell;
thread_local! { static SO_ANH: Cell<bool> = const { Cell::new(false) }; }
/// Cách viết số theo ngôn ngữ của video: tiếng Việt 1.726,5; tiếng Anh và tiếng Trung 1,726.5
pub fn dat_ngu(ngu: &str) {
    SO_ANH.with(|c| c.set(matches!(ngu, "en" | "zh")));
}
pub fn so_kieu_anh() -> bool {
    SO_ANH.with(|c| c.get())
}
pub fn doc_so(s: &str) -> Option<f32> {
    let s = s.trim();
    let mut t: String = s
        .chars()
        .skip_while(|c| !c.is_ascii_digit() && *c != '-')
        .take_while(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '-'))
        .collect();
    while t.ends_with(['.', ',']) {
        t.pop();
    }
    if t.is_empty() {
        return None;
    }
    if so_kieu_anh() {
        return t.replace(',', "").parse().ok();
    }
    let cham = t.matches('.').count();
    let phay = t.matches(',').count();
    let nhom = |t: &str, c: char| t.split(c).skip(1).all(|p| p.len() == 3);
    let t = if cham > 0 && phay > 0 {
        if t.rfind('.') > t.rfind(',') {
            t.replace(',', "")
        } else {
            t.replace('.', "").replace(',', ".")
        }
    } else if phay > 0 {
        if nhom(&t, ',') && phay > 1 {
            t.replace(',', "")
        } else {
            t.replace(',', ".")
        }
    } else if cham > 0 && nhom(&t, '.') {
        t.replace('.', "")
    } else {
        t
    };
    t.parse().ok()
}
const CS: [&str; 10] = ["không", "một", "hai", "ba", "bốn", "năm", "sáu", "bảy", "tám", "chín"];
fn ba_so(n: u64, du: bool) -> String {
    let (t, c, d) = ((n / 100) as usize, (n / 10 % 10) as usize, (n % 10) as usize);
    let mut o = vec![];
    if t > 0 || du {
        o.push(CS[t].to_string());
        o.push("trăm".into());
    }
    if c == 0 {
        if d > 0 {
            if t > 0 || du {
                o.push("lẻ".into());
            }
            o.push(CS[d].into());
        }
    } else {
        if c == 1 {
            o.push("mười".into())
        } else {
            o.push(CS[c].into());
            o.push("mươi".into());
        }
        if d > 0 {
            o.push(
                match d {
                    1 if c > 1 => "mốt",
                    4 if c > 1 => "tư",
                    5 => "lăm",
                    _ => CS[d],
                }
                .into(),
            );
        }
    }
    o.join(" ")
}
/// Đọc số nguyên thành chữ tiếng Việt
pub fn so_viet(n: u64) -> String {
    if n == 0 {
        return "không".into();
    }
    let mut p = vec![];
    let mut m = n;
    while m > 0 {
        p.push(m % 1000);
        m /= 1000;
    }
    let ten = ["", "nghìn", "triệu", "tỷ", "nghìn tỷ", "triệu tỷ"];
    let mut o = vec![];
    let cao = p.len() - 1;
    for i in (0..p.len()).rev() {
        if p[i] == 0 {
            continue;
        }
        let s = ba_so(p[i], i < cao);
        o.push(if i > 0 { format!("{s} {}", ten[i.min(5)]) } else { s });
    }
    o.join(" ")
}
/// Chuẩn hoá lời tiếng Việt trước khi đọc: số, phần trăm, đơn vị, ngày giờ
pub fn chuan_viet(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let mut o = String::new();
    let mut i = 0;
    while i < c.len() {
        if c[i].is_ascii_digit() {
            let a = i;
            while i < c.len()
                && (c[i].is_ascii_digit()
                    || (matches!(c[i], '.' | ',') && i + 1 < c.len() && c[i + 1].is_ascii_digit()))
            {
                i += 1;
            }
            let t: String = c[a..i].iter().collect();
            if !o.is_empty() && o.chars().last().map(|x| x.is_alphabetic()).unwrap_or(false) {
                o.push(' ');
            }
            let nhom = |t: &str, k: char| t.contains(k) && t.split(k).skip(1).all(|p| p.len() == 3);
            let (nguyen, le) = if nhom(&t, '.') {
                let t2 = t.replace('.', "");
                match t2.split_once(',') {
                    Some((a, b)) => (a.to_string(), b.to_string()),
                    None => (t2, String::new()),
                }
            } else {
                match t.split_once([',', '.']) {
                    Some((a, b)) if !b.contains([',', '.']) => (a.to_string(), b.to_string()),
                    _ => (t.replace(['.', ','], ""), String::new()),
                }
            };
            if c.get(i) == Some(&'h') && i + 1 < c.len() && c[i + 1].is_ascii_digit() {
                let mut j = i + 1;
                while j < c.len() && c[j].is_ascii_digit() {
                    j += 1;
                }
                let p: String = c[i + 1..j].iter().collect();
                if p.len() == 2 {
                    let v: u64 = p.parse().unwrap_or(0);
                    o.push_str(&so_viet(nguyen.parse().unwrap_or(0)));
                    o.push_str(" giờ");
                    if v > 0 {
                        o.push(' ');
                        o.push_str(&so_viet(v));
                    }
                    i = j;
                    continue;
                }
            }
            match nguyen.parse::<u64>() {
                Ok(n) if nguyen.len() <= 15 => {
                    if nguyen.len() > 1 && nguyen.starts_with('0') {
                        o.push_str(&nguyen.chars().map(|d| CS[d as usize - 48]).collect::<Vec<_>>().join(" "))
                    } else {
                        o.push_str(&so_viet(n))
                    }
                }
                _ => o.push_str(&nguyen.chars().map(|d| CS[d as usize - 48]).collect::<Vec<_>>().join(" ")),
            }
            if !le.is_empty() {
                o.push_str(" phẩy ");
                if le.len() <= 2 && !le.starts_with('0') {
                    o.push_str(&so_viet(le.parse().unwrap_or(0)))
                } else {
                    o.push_str(&le.chars().map(|d| CS[d as usize - 48]).collect::<Vec<_>>().join(" "))
                }
            }
            let mut j = i;
            while j < c.len() && c[j] == ' ' {
                j += 1;
            }
            let duoi: String = c[j..(j + 6).min(c.len())].iter().collect();
            let het = |n: usize| c.get(j + n).map(|x| !x.is_alphanumeric()).unwrap_or(true);
            let dv: &[(&str, &str)] = &[
                ("%", "phần trăm"),
                ("km/h", "ki lô mét trên giờ"),
                ("km²", "ki lô mét vuông"),
                ("km2", "ki lô mét vuông"),
                ("km", "ki lô mét"),
                ("cm", "xen ti mét"),
                ("mm", "mi li mét"),
                ("m²", "mét vuông"),
                ("m2", "mét vuông"),
                ("kg", "ki lô gam"),
                ("mg", "mi li gam"),
                ("ml", "mi li lít"),
                ("°C", "độ xê"),
                ("°", "độ"),
                ("m", "mét"),
                ("g", "gam"),
                ("l", "lít"),
                ("$", "đô la"),
                ("€", "ơ rô"),
                ("₫", "đồng"),
                ("đ", "đồng"),
            ];
            if let Some((k, v)) = dv
                .iter()
                .find(|(k, _)| duoi.starts_with(k) && (k.chars().all(|c| !c.is_alphabetic()) || het(k.chars().count())))
            {
                o.push(' ');
                o.push_str(v);
                i = j + k.chars().count();
            }
            if c.get(i) == Some(&'-') && c.get(i + 1).map(|x| x.is_ascii_digit()).unwrap_or(false) {
                o.push_str(" đến ");
                i += 1;
            } else if c.get(i).map(|x| x.is_alphabetic()).unwrap_or(false) {
                o.push(' ');
            }
            continue;
        }
        match c[i] {
            '&' => o.push_str(" và "),
            '+' if c.get(i + 1).map(|x| *x == ' ' || x.is_ascii_digit()).unwrap_or(false) => o.push_str(" cộng "),
            '=' => o.push_str(" bằng "),
            '×' => o.push_str(" nhân "),
            '÷' => o.push_str(" chia "),
            '/' => o.push_str(" trên "),
            '*' | '_' | '#' | '~' | '`' => {}
            '…' => o.push_str("..."),
            '“' | '”' | '«' | '»' | '"' => {}
            ch => o.push(ch),
        }
        i += 1;
    }
    o.split_whitespace().collect::<Vec<_>>().join(" ")
}
/// Chuẩn hoá lời trước khi đọc theo từng thứ tiếng
pub fn chuan_doc(s: &str, ngu: &str) -> String {
    match ngu {
        "vi" => chuan_viet(s),
        "en" => crate::doc_anh::chuan_anh(s),
        _ => s.to_string(),
    }
}
/// Trọng số thời gian của một từ: số âm tiết, cộng chỗ nghỉ ở dấu câu
pub fn nang(w: &str, ngu: &str) -> f32 {
    let l: Vec<char> = w.chars().filter(|c| c.is_alphanumeric()).collect();
    let am = if l.is_empty() {
        0.0
    } else if l.iter().any(|c| c.is_ascii_digit()) {
        l.iter().filter(|c| c.is_ascii_digit()).count() as f32 * 1.4
    } else if ngu == "vi" {
        1.0
    } else if l.iter().any(|c| *c as u32 > 0x2e80) {
        l.len() as f32 * 0.8
    } else {
        let na = |c: char| "aeiouyàâáãäåèéêëìíîïòóôõöøùúûüаеёиоуыэюя".contains(c.to_ascii_lowercase());
        let mut n = 0;
        let mut t = false;
        for c in &l {
            let v = na(*c);
            if v && !t {
                n += 1;
            }
            t = v;
        }
        (n.max(1) as f32) * 0.8 + 0.25
    };
    am + if w.ends_with(['.', '!', '?', '…', '。', '！', '？']) {
        1.5
    } else if w.ends_with([',', ';', ':', '—', '、', '，']) {
        0.7
    } else {
        0.0
    }
}
/// Tách chữ hiển thị: chữ Nhật, Trung chia theo cụm
pub fn tach_tu(s: &str) -> Vec<String> {
    let mut o = vec![];
    for w in s.split_whitespace() {
        let n = w.chars().count();
        if n > 7
            && w.chars().filter(|c| (*c as u32) > 0x2e80 && !(0xac00..0xd7b0).contains(&(*c as u32))).count() * 2 > n
        {
            let c: Vec<char> = w.chars().collect();
            let mut t = String::new();
            for (i, x) in c.iter().enumerate() {
                t.push(*x);
                if t.chars().count() >= 4 && !c.get(i + 1).map(|y| "、。，！？」』".contains(*y)).unwrap_or(false)
                    || "。、！？，".contains(*x)
                {
                    o.push(std::mem::take(&mut t));
                }
            }
            if !t.is_empty() {
                o.push(t);
            }
        } else {
            o.push(w.to_string());
        }
    }
    o
}
/// Đoán độ dài lời khi chưa có giọng
pub fn doan_dai(s: &str, ngu: &str, toc: f32) -> f32 {
    let n: f32 = tach_tu(s).iter().map(|w| nang(w, ngu)).sum();
    (n * 0.245 / toc.max(0.4)).max(0.8)
}
/// Chia mốc từng từ. Có tiếng thì bám theo chỗ có tiếng và chỗ nghỉ, không thì chia theo âm tiết
pub fn moc_tu(s: &str, ngu: &str, song: Option<(&[f32], f32)>, dai: f32) -> Vec<Tu> {
    let w = tach_tu(s);
    if w.is_empty() {
        return vec![];
    }
    let n: Vec<f32> = w.iter().map(|x| nang(x, ngu).max(0.15)).collect();
    let tong: f32 = n.iter().sum();
    let mut o = vec![];
    if let Some((x, sr)) = song {
        let k = (sr * 0.01) as usize;
        let e: Vec<f32> =
            x.chunks(k.max(1)).map(|c| (c.iter().map(|v| v * v).sum::<f32>() / c.len() as f32).sqrt()).collect();
        let dinh = e.iter().cloned().fold(0.0, f32::max);
        let co: Vec<bool> = e.iter().map(|v| *v > dinh * 0.035).collect();
        let a = co.iter().position(|v| *v).unwrap_or(0) as f32 * 0.01;
        let b = co.iter().rposition(|v| *v).map(|v| v + 1).unwrap_or(e.len()) as f32 * 0.01;
        // các quãng nghỉ dài hơn 0,16 giây
        let mut nghi = vec![];
        let mut i = (a * 100.0) as usize;
        while i < (b * 100.0) as usize && i < co.len() {
            if !co[i] {
                let j0 = i;
                while i < co.len() && !co[i] {
                    i += 1;
                }
                if i - j0 >= 16 {
                    nghi.push((j0 as f32 * 0.01, i as f32 * 0.01));
                }
            } else {
                i += 1;
            }
        }
        let mut cau: Vec<(usize, usize)> = vec![];
        let mut d = 0;
        for (i, x) in w.iter().enumerate() {
            if x.ends_with(['.', '!', '?', '…', ',', ';', ':', '。', '、', '！', '？', '，']) && i + 1 < w.len()
            {
                cau.push((d, i + 1));
                d = i + 1;
            }
        }
        cau.push((d, w.len()));
        let du: f32 = b - a;
        let tn: f32 = n.iter().sum();
        let mut bien = vec![a];
        let mut tich = 0.0;
        let mut dung = 0;
        for (c0, c1) in &cau[..cau.len() - 1] {
            tich += n[*c0..*c1].iter().sum::<f32>();
            let doan = a + du * tich / tn;
            if let Some((j, q)) = nghi
                .iter()
                .enumerate()
                .skip(dung)
                .filter(|(_, q)| ((q.0 + q.1) / 2.0 - doan).abs() < 0.9f32.max(du * 0.12))
                .min_by(|x, y| {
                    ((x.1 .0 + x.1 .1) / 2.0 - doan).abs().total_cmp(&((y.1 .0 + y.1 .1) / 2.0 - doan).abs())
                })
            {
                bien.push(q.0);
                bien.push(q.1);
                dung = j + 1;
            } else {
                let t = doan.max(*bien.last().unwrap() + 0.05);
                bien.push(t);
                bien.push(t);
            }
        }
        bien.push(b);
        for (ci, (c0, c1)) in cau.iter().enumerate() {
            let (t0, t1) = (bien[ci * 2], bien[ci * 2 + 1].max(bien[ci * 2] + 0.05));
            let m: Vec<f32> = (*c0..*c1)
                .map(|i| {
                    if i + 1 == *c1 {
                        nang(w[i].trim_end_matches(|c: char| !c.is_alphanumeric()), ngu).max(0.15)
                    } else {
                        n[i]
                    }
                })
                .collect();
            let s: f32 = m.iter().sum();
            let mut t = t0;
            for (j, i) in (*c0..*c1).enumerate() {
                let q = (t1 - t0) * m[j] / s;
                o.push(Tu { s: w[i].clone(), a: t, b: t + q });
                t += q;
            }
        }
        return o;
    }
    let mut t = 0.0;
    for (i, x) in w.iter().enumerate() {
        let q = dai * n[i] / tong;
        o.push(Tu { s: x.clone(), a: t, b: t + q });
        t += q;
    }
    o
}
/// Độ mở miệng 30 lần mỗi giây, lấy từ độ to của tiếng
pub fn mieng(x: &[f32], sr: f32) -> Vec<f32> {
    let k = (sr / 30.0) as usize;
    let e: Vec<f32> =
        x.chunks(k.max(1)).map(|c| (c.iter().map(|v| v * v).sum::<f32>() / c.len() as f32).sqrt()).collect();
    let mut s = e.clone();
    s.sort_by(|a, b| a.total_cmp(b));
    let to = s.get(s.len() * 92 / 100).copied().unwrap_or(0.1).max(0.01);
    let mut t = 0.0f32;
    e.iter()
        .map(|v| {
            let m = ((v / to - 0.12) / 0.88).clamp(0.0, 1.0);
            t = if m > t { t * 0.3 + m * 0.7 } else { t * 0.45 + m * 0.55 };
            t
        })
        .collect()
}
/// Tách bài viết thành các câu vừa một cảnh
pub fn tach_cau(s: &str) -> Vec<String> {
    let mut cau = vec![];
    for doan in s.lines() {
        let doan = doan.trim().trim_start_matches(['-', '*', '•', '#']).trim();
        if doan.is_empty() {
            continue;
        }
        let c: Vec<char> = doan.chars().collect();
        let mut t = String::new();
        for i in 0..c.len() {
            t.push(c[i]);
            let het = matches!(c[i], '.' | '!' | '?' | '…' | '。' | '！' | '？')
                && !c
                    .get(i + 1)
                    .map(|x| x.is_alphanumeric() || matches!(x, '.' | '!' | '?' | '"' | '”' | '…'))
                    .unwrap_or(false);
            if het {
                cau.push(std::mem::take(&mut t).trim().to_string());
            }
        }
        if !t.trim().is_empty() {
            cau.push(t.trim().to_string());
        }
    }
    let mut o: Vec<String> = vec![];
    for s in cau {
        if s.is_empty() {
            continue;
        }
        let n = s.split_whitespace().count();
        if n <= 4 && o.last().map(|l| l.split_whitespace().count() + n <= 18).unwrap_or(false) {
            let l = o.last_mut().unwrap();
            l.push(' ');
            l.push_str(&s);
        } else if n > 26 {
            let w: Vec<&str> = s.split_whitespace().collect();
            let mut t: Vec<&str> = vec![];
            for (i, x) in w.iter().enumerate() {
                t.push(x);
                if (t.len() >= 9 && x.ends_with([',', ';', ':']) && w.len() - i > 5) || t.len() >= 24 {
                    o.push(t.join(" "));
                    t.clear();
                }
            }
            if !t.is_empty() {
                o.push(t.join(" "));
            }
        } else {
            o.push(s);
        }
    }
    o
}
pub use crate::dung_san::{dung_cau, dung_san, hoa_dau, ten_video, Tra};
#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn so() {
        for (n, s) in [
            (5, "năm"),
            (15, "mười lăm"),
            (21, "hai mươi mốt"),
            (24, "hai mươi tư"),
            (105, "một trăm lẻ năm"),
            (1000, "một nghìn"),
            (1975, "một nghìn chín trăm bảy mươi lăm"),
            (2005, "hai nghìn không trăm lẻ năm"),
            (3_200_000, "ba triệu hai trăm nghìn"),
            (1_000_000_000, "một tỷ"),
        ] {
            assert_eq!(so_viet(n), s);
        }
    }
    #[test]
    fn cau() {
        assert_eq!(
            chuan_viet("Cao 8.848 m, nặng 3,5 kg, lúc 7h30"),
            "Cao tám nghìn tám trăm bốn mươi tám mét, nặng ba phẩy năm ki lô gam, lúc bảy giờ ba mươi"
        );
        assert_eq!(chuan_viet("90% là 10-20 phút"), "chín mươi phần trăm là mười đến hai mươi phút");
    }
    #[test]
    fn doc() {
        assert_eq!(doc_so("8.848"), Some(8848.0));
        assert_eq!(doc_so("3,5"), Some(3.5));
        assert_eq!(doc_so("1.5"), Some(1.5));
        assert_eq!(doc_so("12,000,000"), Some(12_000_000.0));
        assert_eq!(doc_so("90%"), Some(90.0));
    }
}
