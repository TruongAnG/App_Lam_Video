//! Đổi số, tiền, ngày giờ, đơn vị trong câu tiếng Anh thành chữ trước khi đọc, để giọng máy không nuốt số.
const DV: [&str; 20] = [
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
];
const CHUC: [&str; 10] = ["", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
const THANG: [&str; 12] = [
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];
fn duoi_nghin(n: u64) -> String {
    let (t, d) = (n / 100, n % 100);
    let mut o = vec![];
    if t > 0 {
        o.push(format!("{} hundred", DV[t as usize]));
    }
    if d > 0 && d < 20 {
        o.push(DV[d as usize].into());
    } else if d >= 20 {
        o.push(if d % 10 == 0 {
            CHUC[(d / 10) as usize].into()
        } else {
            format!("{}-{}", CHUC[(d / 10) as usize], DV[(d % 10) as usize])
        });
    }
    o.join(" ")
}
pub fn so_anh(n: u64) -> String {
    if n == 0 {
        return "zero".into();
    }
    let ten = ["", " thousand", " million", " billion", " trillion", " quadrillion", " quintillion"];
    let mut p = vec![];
    let mut m = n;
    while m > 0 {
        p.push(m % 1000);
        m /= 1000;
    }
    (0..p.len())
        .rev()
        .filter(|i| p[*i] > 0)
        .map(|i| format!("{}{}", duoi_nghin(p[i]), ten[i.min(6)]))
        .collect::<Vec<_>>()
        .join(" ")
}
/// Số thứ tự: 1 → first, 21 → twenty-first
pub fn thu_anh(n: u64) -> String {
    let s = so_anh(n);
    let i = s.rfind([' ', '-']).map_or(0, |i| i + 1);
    let (a, b) = s.split_at(i);
    let b = match b {
        "one" => "first".into(),
        "two" => "second".into(),
        "three" => "third".into(),
        "five" => "fifth".into(),
        "eight" => "eighth".into(),
        "nine" => "ninth".into(),
        "twelve" => "twelfth".into(),
        b if b.ends_with('y') => format!("{}ieth", &b[..b.len() - 1]),
        b => format!("{b}th"),
    };
    format!("{a}{b}")
}
fn nam_anh(n: u64) -> String {
    let (a, b) = (n / 100, n % 100);
    if (2000..2010).contains(&n) {
        so_anh(n)
    } else if b == 0 {
        format!("{} hundred", so_anh(a))
    } else if b < 10 {
        format!("{} oh {}", so_anh(a), so_anh(b))
    } else {
        format!("{} {}", so_anh(a), so_anh(b))
    }
}
fn nhieu(s: &str) -> String {
    if let Some(g) = s.strip_suffix('y') {
        format!("{g}ies")
    } else if s.ends_with('x') {
        format!("{s}es")
    } else {
        format!("{s}s")
    }
}
/// Đơn vị viết tắt: ký hiệu, số ít, số nhiều
const DON_VI: &[(&str, &str, &str)] = &[
    ("km/h", "kilometre per hour", "kilometres per hour"),
    ("mph", "mile per hour", "miles per hour"),
    ("km²", "square kilometre", "square kilometres"),
    ("m²", "square metre", "square metres"),
    ("km", "kilometre", "kilometres"),
    ("cm", "centimetre", "centimetres"),
    ("mm", "millimetre", "millimetres"),
    ("kg", "kilogram", "kilograms"),
    ("mg", "milligram", "milligrams"),
    ("ml", "millilitre", "millilitres"),
    ("ft", "foot", "feet"),
    ("lb", "pound", "pounds"),
    ("lbs", "pound", "pounds"),
    ("GB", "gigabyte", "gigabytes"),
    ("MB", "megabyte", "megabytes"),
    ("TB", "terabyte", "terabytes"),
    ("kWh", "kilowatt hour", "kilowatt hours"),
    ("°C", "degree Celsius", "degrees Celsius"),
    ("°F", "degree Fahrenheit", "degrees Fahrenheit"),
    ("°", "degree", "degrees"),
    ("m", "metre", "metres"),
    ("g", "gram", "grams"),
    ("L", "litre", "litres"),
    ("%", "percent", "percent"),
];
pub fn chuan_anh(s: &str) -> String {
    let c: Vec<char> = s
        .chars()
        .map(|c| match c {
            '’' | '‘' => '\'',
            '–' | '—' | '−' => '-',
            c => c,
        })
        .collect();
    let mut o = String::new();
    let mut i = 0;
    let so = |x: Option<&char>| x.is_some_and(|x| x.is_ascii_digit());
    while i < c.len() {
        let tien = match c[i] {
            '$' => Some(("dollar", "cent")),
            '£' => Some(("pound", "penny")),
            '€' => Some(("euro", "cent")),
            _ => None,
        };
        if tien.is_some() && so(c.get(i + 1)) {
            i += 1;
        } else if !c[i].is_ascii_digit() {
            match c[i] {
                '&' => o.push_str(" and "),
                '=' => o.push_str(" equals "),
                '×' => o.push_str(" times "),
                '÷' => o.push_str(" divided by "),
                '+' if so(c.get(i + 1)) || c.get(i + 1) == Some(&' ') => o.push_str(" plus "),
                '~' if so(c.get(i + 1)) => o.push_str("about "),
                '#' if so(c.get(i + 1)) => o.push_str("number "),
                '<' if so(c.get(i + 1)) => o.push_str("less than "),
                '>' if so(c.get(i + 1)) => o.push_str("more than "),
                '-' if c.get(i + 1) == Some(&'-') || (o.ends_with(' ') && c.get(i + 1) == Some(&' ')) => {
                    while o.ends_with(' ') {
                        o.pop();
                    }
                    o.push(',');
                    while c.get(i + 1) == Some(&'-') {
                        i += 1;
                    }
                }
                '-' if so(c.get(i + 1)) && (o.is_empty() || o.ends_with(' ')) => o.push_str("minus "),
                '-' if so(c.get(i + 1)) => o.push(' '),
                '*' | '_' | '#' | '~' | '`' | '“' | '”' | '«' | '»' | '"' => {}
                '…' => o.push_str("..."),
                x => o.push(x),
            }
            i += 1;
            continue;
        }
        // số: 1,726 hoặc 4.7 hoặc 6:05
        let a = i;
        while i < c.len()
            && (c[i].is_ascii_digit()
                || (c[i] == ',' && so(c.get(i + 1)) && so(c.get(i + 2)) && so(c.get(i + 3)) && !so(c.get(i + 4))))
        {
            i += 1;
        }
        let tho: String = c[a..i].iter().collect();
        let phay = tho.contains(',');
        let t = tho.replace(',', "");
        let n: u64 = if t.len() <= 18 { t.parse().unwrap_or(0) } else { 0 };
        let tung = |s: &str| s.chars().map(|d| DV[(d as usize).wrapping_sub(48) % 10]).collect::<Vec<_>>().join(" ");
        if o.chars().last().is_some_and(|x| x.is_alphanumeric()) {
            o.push(' ');
        }
        let het = |k: usize| c.get(k).is_none_or(|x| !x.is_alphanumeric());
        // giờ 6:05
        if c.get(i) == Some(&':') && so(c.get(i + 1)) && so(c.get(i + 2)) && het(i + 3) && n < 24 {
            let p: u64 = c[i + 1..i + 3].iter().collect::<String>().parse().unwrap_or(0);
            o.push_str(&so_anh(n));
            if p == 0 {
                let sau: String = c[i + 3..].iter().take(4).collect::<String>().to_lowercase();
                if !sau.trim_start().starts_with(['a', 'p']) {
                    o.push_str(" o'clock");
                }
            } else if p < 10 {
                o.push_str(&format!(" oh {}", so_anh(p)));
            } else {
                o.push_str(&format!(" {}", so_anh(p)));
            }
            i += 3;
            continue;
        }
        // phân số 3/4
        if c.get(i) == Some(&'/') && so(c.get(i + 1)) && tien.is_none() {
            let mut j = i + 1;
            while so(c.get(j)) {
                j += 1;
            }
            if c.get(j) != Some(&'/') {
                let m: u64 = c[i + 1..j].iter().collect::<String>().parse().unwrap_or(0);
                o.push_str(&match (n, m) {
                    (1, 2) => "one half".into(),
                    (1, 4) => "one quarter".into(),
                    (n, 4) if n < 4 => format!("{} quarters", so_anh(n)),
                    (n, m) if n < m && m <= 20 => {
                        let t = thu_anh(m);
                        format!("{} {}", so_anh(n), if n == 1 { t } else { nhieu(&t) })
                    }
                    (n, m) => format!("{} out of {}", so_anh(n), so_anh(m)),
                });
                i = j;
                continue;
            }
        }
        // phần lẻ
        let mut le = String::new();
        if c.get(i) == Some(&'.') && so(c.get(i + 1)) {
            let mut j = i + 1;
            while so(c.get(j)) {
                le.push(c[j]);
                j += 1;
            }
            i = j;
        }
        let duoi: String = c[i..(i + 14).min(c.len())].iter().collect();
        let thuong = duoi.to_lowercase();
        let truoc = o.trim_end().trim_end_matches(',').rsplit([' ', ',']).next().unwrap_or("").to_lowercase();
        // tiền: $1.5 million, $3.50
        if let Some((mot, xu)) = tien {
            let lon =
                ["thousand", "million", "billion", "trillion"].iter().find(|l| thuong.trim_start().starts_with(**l));
            let ngan = [("k", "thousand"), ("m", "million"), ("bn", "billion"), ("b", "billion")]
                .iter()
                .find(|l| thuong.starts_with(l.0) && het(i + l.0.len()));
            let xu_le = le.len() == 2 && lon.is_none() && ngan.is_none();
            o.push_str(&so_anh(n));
            if !le.is_empty() && !xu_le {
                o.push_str(&format!(" point {}", tung(&le)));
            }
            if let Some(l) = lon {
                o.push_str(&format!(" {l}"));
                i += c[i..].iter().take_while(|x| **x == ' ').count() + l.len();
            } else if let Some(l) = ngan {
                o.push_str(&format!(" {}", l.1));
                i += l.0.len();
            }
            let it = n == 1 && lon.is_none() && ngan.is_none() && (le.is_empty() || xu_le);
            o.push_str(&format!(" {}", if it { mot.to_string() } else { nhieu(mot) }));
            if xu_le && le != "00" {
                let x: u64 = le.parse().unwrap_or(0);
                o.push_str(&format!(
                    " and {} {}",
                    so_anh(x),
                    if x == 1 {
                        xu.to_string()
                    } else if xu == "penny" {
                        "pence".into()
                    } else {
                        nhieu(xu)
                    }
                ));
            }
            if c.get(i).is_some_and(|x| x.is_alphabetic()) {
                o.push(' ');
            }
            continue;
        }
        // số thứ tự và thập niên
        if le.is_empty() && ["st", "nd", "rd", "th"].iter().any(|d| thuong.starts_with(d)) && het(i + 2) {
            o.push_str(&thu_anh(n));
            i += 2;
            continue;
        }
        let nam = le.is_empty() && !phay && t.len() == 4 && ((1100..2000).contains(&n) || (2000..2100).contains(&n));
        if le.is_empty() && thuong.starts_with('s') && het(i + 1) && n % 10 == 0 && (nam || (20..100).contains(&n)) {
            let g = if nam { format!("{} {}", so_anh(n / 100), so_anh(n % 100)) } else { so_anh(n) };
            o.push_str(&nhieu(&g));
            i += 1;
            continue;
        }
        // ngày: August 30 hoặc 30 August
        let la_thang =
            |w: &str| THANG.contains(&w) || (w.len() == 3 && w != "may" && THANG.iter().any(|t| t.starts_with(w)));
        let sau: String = thuong.trim_start().chars().take_while(|x| x.is_alphabetic()).collect();
        if le.is_empty() && (1..=31).contains(&n) && t.len() <= 2 && c.get(i) != Some(&'%') {
            if la_thang(&truoc) {
                o.push_str(&thu_anh(n));
                continue;
            }
            if duoi.starts_with(' ') && la_thang(&sau) && sau != "may" {
                if truoc != "the" {
                    o.push_str("the ");
                }
                o.push_str(&format!("{} of", thu_anh(n)));
                continue;
            }
        }
        if nam {
            o.push_str(&nam_anh(n));
        } else if t.len() > 18 || (t.len() > 1 && t.starts_with('0')) {
            o.push_str(&tung(&t));
        } else {
            o.push_str(&so_anh(n));
        }
        if !le.is_empty() {
            o.push_str(&format!(" point {}", tung(&le)));
        }
        // đơn vị ngay sau số
        let trong = if duoi.starts_with(' ') { 1 } else { 0 };
        let q: String = duoi.chars().skip(trong).collect();
        if let Some((k, it, nh)) = DON_VI
            .iter()
            .filter(|d| {
                q.starts_with(d.0)
                    && (!d.0.chars().last().unwrap().is_alphanumeric() || het(i + trong + d.0.chars().count()))
            })
            .max_by_key(|d| d.0.len())
        {
            o.push_str(&format!(" {}", if n == 1 && le.is_empty() { it } else { nh }));
            i += trong + k.chars().count();
            continue;
        }
        // khoảng 25-30, 28-year-old, 2x, 3D
        if c.get(i) == Some(&'-') && so(c.get(i + 1)) {
            o.push_str(" to ");
            i += 1;
        } else if c.get(i) == Some(&'-') && c.get(i + 1).is_some_and(|x| x.is_alphabetic()) {
            o.push(' ');
            i += 1;
        } else if thuong.starts_with('x') && het(i + 1) {
            o.push_str(" times");
            i += 1;
        } else if c.get(i).is_some_and(|x| x.is_alphabetic()) {
            o.push(' ');
        }
    }
    o.split_whitespace().collect::<Vec<_>>().join(" ").replace(" ,", ",").replace(" .", ".")
}
#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn doc_so() {
        for (a, b) in [
            ("At kilometre 688, Hue.", "At kilometre six hundred eighty-eight, Hue."),
            ("a trip of 1,726 kilometres", "a trip of one thousand seven hundred twenty-six kilometres"),
            ("Paris, August 1911.", "Paris, August nineteen eleven."),
            (
                "On August 30, 1916, he came back. All 28 were alive.",
                "On August thirtieth, nineteen sixteen, he came back. All twenty-eight were alive.",
            ),
            ("In 2021 and 2005, 1990s", "In twenty twenty-one and two thousand five, nineteen nineties"),
            (
                "It costs $100, or $3.50, or $1.5 million.",
                "It costs one hundred dollars, or three dollars and fifty cents, or one point five million dollars.",
            ),
            ("6% a year, 4.7 km away", "six percent a year, four point seven kilometres away"),
            ("at 6:05 or 7:00", "at six oh five or seven o'clock"),
            ("25-30 seconds", "twenty-five to thirty seconds"),
            ("a 28-year-old", "a twenty-eight year-old"),
            ("the 21st and 12th", "the twenty-first and twelfth"),
            ("3/4 of 1/2", "three quarters of one half"),
            ("1,000,000 years", "one million years"),
            ("20°C and 1 km", "twenty degrees Celsius and one kilometre"),
            ("Mark 2 in 3D", "Mark two in three D"),
            ("No numbers here.", "No numbers here."),
            ("salt & pepper — nice", "salt and pepper, nice"),
            ("#1 rule", "number one rule"),
            ("30 August 1916", "the thirtieth of August nineteen sixteen"),
            ("3, 4, 5 makes", "three, four, five makes"),
            ("007 agent", "zero zero seven agent"),
        ] {
            assert_eq!(chuan_anh(a), b, "{a}");
        }
    }
}
