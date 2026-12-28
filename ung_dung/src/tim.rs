//! Đọc trang mạng người dùng đưa link, tra Wikipedia và tìm chuyện mới, để AI có tư liệu thật mà dựa vào.
use crate::nen::ngay_tu;
use serde_json::Value;
use std::{
    net::{IpAddr, ToSocketAddrs},
    time::{Duration, Instant},
};
use ureq::{http::Uri, Agent};

/// Một trang đã đọc
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Trang {
    pub ten: String,
    pub link: String,
    pub chu: String,
}
/// Chữ lấy từ một trang người dùng đưa, và từ một bài Wikipedia
const DAI_TRANG: usize = 14_000;
const DAI_BAI: usize = 5_000;

/// Địa chỉ ngoài mạng riêng: không cho trang lạ dẫn app vào bộ phát wifi hay máy khác trong nhà
fn cong_khai(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(a) => {
            let [b, c, ..] = a.octets();
            !(a.is_private()
                || a.is_loopback()
                || a.is_link_local()
                || a.is_unspecified()
                || a.is_multicast()
                || a.is_broadcast()
                || a.is_documentation()
                || b == 0
                || b >= 240
                || (b == 100 && (64..128).contains(&c)))
        }
        IpAddr::V6(a) => match a.to_ipv4_mapped() {
            Some(b) => cong_khai(b.into()),
            None => {
                let d = a.segments()[0];
                !(a.is_loopback()
                    || a.is_unspecified()
                    || a.is_multicast()
                    || d & 0xfe00 == 0xfc00
                    || d & 0xffc0 == 0xfe80)
            }
        },
    }
}
fn di_duoc(u: &Uri) -> Result<(), String> {
    let cong = match u.scheme_str() {
        Some("https") => 443,
        Some("http") => 80,
        _ => return Err("Link phải bắt đầu bằng https://".into()),
    };
    let nha = u.host().ok_or("Link này thiếu tên trang")?.trim_matches(['[', ']']).to_string();
    let ds: Vec<_> = (nha.as_str(), u.port_u16().unwrap_or(cong))
        .to_socket_addrs()
        .map_err(|_| format!("Không tìm thấy trang {nha}"))?
        .collect();
    if ds.is_empty() || !ds.iter().all(|a| cong_khai(a.ip())) {
        return Err(format!("App không mở địa chỉ trong mạng riêng ({nha})"));
    }
    Ok(())
}
/// Link nhảy trang có thể viết tắt; ghép lại cho đủ
fn ghep(goc: &Uri, toi: &str) -> Option<Uri> {
    if toi.starts_with("http://") || toi.starts_with("https://") {
        return toi.parse().ok();
    }
    let (kieu, nha) = (goc.scheme_str()?, goc.authority()?);
    if let Some(t) = toi.strip_prefix("//") {
        return format!("{kieu}://{t}").parse().ok();
    }
    let duong = if toi.starts_with('/') { toi.to_string() } else { format!("/{toi}") };
    format!("{kieu}://{nha}{duong}").parse().ok()
}

/// Mở một link và lấy phần chữ của trang
pub fn doc_trang(may: &Agent, link: &str) -> Result<Trang, String> {
    let mut u: Uri = link.trim().parse().map_err(|_| "Link này viết chưa đúng".to_string())?;
    for _ in 0..6 {
        di_duoc(&u)?;
        let mut r = may
            .get(&u)
            .config()
            .max_redirects(0)
            .max_redirects_will_error(false)
            .build()
            .header("accept", "text/html,text/plain;q=0.8")
            .header("accept-language", "vi,en;q=0.7")
            .call()
            .map_err(|_| "Trang này không mở được".to_string())?;
        let ma = r.status().as_u16();
        let dau = |k: &str| r.headers().get(k).and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
        if (300..400).contains(&ma) {
            u = ghep(&u, &dau("location")).ok_or("Trang này chuyển đi đâu không rõ")?;
            continue;
        }
        if ma != 200 {
            return Err(format!("Trang này không cho đọc (mã {ma})"));
        }
        let loai = dau("content-type").to_lowercase();
        if !(loai.is_empty() || loai.contains("html") || loai.starts_with("text/")) {
            return Err("Link này không phải trang chữ".into());
        }
        let b = r
            .body_mut()
            .with_config()
            .limit(6_000_000)
            .read_to_vec()
            .map_err(|_| "Trang này nặng quá, không đọc hết được".to_string())?;
        let s = String::from_utf8_lossy(&b);
        let (ten, chu) =
            if loai.starts_with("text/plain") { (String::new(), s.trim().to_string()) } else { boc_chu(&s) };
        if chu.chars().count() < 80 {
            return Err("Trang này không có chữ để đọc, có thể nó cần đăng nhập".into());
        }
        let ten = if ten.is_empty() { u.host().unwrap_or("").to_string() } else { ten };
        return Ok(Trang { ten, link: u.to_string(), chu: cat(&chu, DAI_TRANG) });
    }
    Err("Trang này chuyển qua chuyển lại nhiều quá".into())
}
fn cat(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// Tra Wikipedia theo các từ khoá (thứ tiếng, từ), mỗi từ lấy một bài khớp nhất
pub fn wikipedia(may: &Agent, goc: &(dyn Fn(&str) -> String + Sync), ds: &[(String, String)]) -> Vec<Trang> {
    let hoi = |ngu: &str, them: &[(&str, &str)]| -> Option<Value> {
        let r = may
            .get(goc(ngu))
            .query_pairs([("action", "query"), ("format", "json"), ("formatversion", "2")])
            .query_pairs(them.iter().copied())
            .call()
            .ok()?;
        if r.status().as_u16() != 200 {
            return None;
        }
        serde_json::from_reader(r.into_body().into_with_config().limit(4_000_000).reader()).ok()
    };
    let mot = |ngu: &str, tu: &str| -> Option<Trang> {
        let v = hoi(ngu, &[("list", "search"), ("srsearch", tu), ("srlimit", "1"), ("srprop", "")])?;
        let ten = v["query"]["search"][0]["title"].as_str()?.to_string();
        let v = hoi(
            ngu,
            &[
                ("prop", "extracts|info"),
                ("inprop", "url"),
                ("explaintext", "1"),
                ("exsectionformat", "plain"),
                ("redirects", "1"),
                ("titles", &ten),
            ],
        )?;
        let t = &v["query"]["pages"][0];
        let chu = t["extract"].as_str()?.trim();
        let link = t["fullurl"].as_str()?;
        (!chu.is_empty()).then(|| Trang {
            ten: format!("{} - Wikipedia", t["title"].as_str().unwrap_or(&ten)),
            link: link.into(),
            chu: cat(chu, DAI_BAI),
        })
    };
    let ra: Vec<Option<Trang>> = std::thread::scope(|s| {
        let v: Vec<_> = ds.iter().map(|(n, t)| s.spawn(|| mot(n, t))).collect();
        v.into_iter().map(|t| t.join().ok().flatten()).collect()
    });
    let mut kq: Vec<Trang> = vec![];
    for t in ra.into_iter().flatten() {
        if !kq.iter().any(|k| k.link == t.link) {
            kq.push(t);
        }
    }
    kq
}

/// Một bài trong kho tin: link, tên, ngày kho tin thấy nó (20261227T…)
type Bai = (String, String, String);
/// Kho tin không trả lời: có phải nó đang chặn vì bận không, và lý do
pub type Hong = (bool, String);

/// JSON của kho tin hay lẫn ký tự điều khiển và dấu chéo ngược đứng sai chỗ, để nguyên thì mất cả danh sách
fn sua_json(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let ma = |i: usize| -> Option<u32> {
        let h =
            c.get(i..i + 6).filter(|h| h[0] == '\\' && h[1] == 'u' && h[2..].iter().all(char::is_ascii_hexdigit))?;
        u32::from_str_radix(&h[2..].iter().collect::<String>(), 16).ok()
    };
    let mut ra = String::with_capacity(s.len());
    let mut i = 0;
    while i < c.len() {
        if c[i] != '\\' {
            ra.push(if c[i].is_control() { ' ' } else { c[i] });
            i += 1;
            continue;
        }
        // (giữ mấy ký tự, bỏ mấy ký tự)
        let (giu, bo) = match (ma(i), c.get(i + 1)) {
            (Some(0xD800..=0xDBFF), _) if matches!(ma(i + 6), Some(0xDC00..=0xDFFF)) => (12, 0),
            (Some(0xD800..=0xDFFF), _) => (0, 6),
            (Some(_), _) => (6, 0),
            (None, Some('"' | '\\' | '/' | 'b' | 'f' | 'n' | 'r' | 't')) => (2, 0),
            _ => (0, 1),
        };
        ra.extend(&c[i..i + giu]);
        i += giu + bo;
    }
    ra
}
/// Hỏi kho tin GDELT một câu. Nó báo lỗi bằng chữ thường, có khi vẫn kèm mã 200, nên phải đọc chữ mới biết.
fn hoi_kho_tin(may: &Agent, goc: &str, q: &str) -> Result<Vec<Bai>, Hong> {
    let r = may
        .get(goc)
        .query_pairs([
            ("query", q),
            ("mode", "artlist"),
            ("format", "json"),
            ("timespan", "30d"),
            ("maxrecords", "15"),
            ("sort", "hybridrel"),
        ])
        .call()
        .map_err(|e| (false, e.to_string()))?;
    let ma = r.status().as_u16();
    let b = r.into_body().into_with_config().limit(4_000_000).read_to_vec().map_err(|e| (false, e.to_string()))?;
    let s = String::from_utf8_lossy(&b);
    if ma == 200 && s.trim().is_empty() {
        return Ok(vec![]);
    }
    let v: Value = match serde_json::from_str(&sua_json(&s)) {
        Ok(v) if ma == 200 => v,
        _ => {
            let ban = ma == 429 || ma >= 500 || s.to_lowercase().contains("limit requests");
            return Err((ban, format!("mã {ma}: {}", cat(&gon(&s), 160))));
        }
    };
    let l = |a: &Value, k: &str| a[k].as_str().unwrap_or("").trim().to_string();
    let ds = v["articles"].as_array().into_iter().flatten().map(|a| (l(a, "url"), l(a, "title"), l(a, "seendate")));
    Ok(ds.filter(|b| !b.0.is_empty()).collect())
}
/// Chờ, nhưng người dùng bấm dừng là thôi ngay. Trả về còn làm tiếp hay không.
fn cho(t: Duration, con: &dyn Fn() -> bool) -> bool {
    let het = Instant::now() + t;
    while con() && Instant::now() < het {
        std::thread::sleep(Duration::from_millis(100).min(t));
    }
    con()
}
/// Kho tin chặn theo địa chỉ mạng, hỏi càng nhiều thì chặn càng lâu. Vì vậy gộp các cụm từ vào một câu,
/// và chỉ hỏi thêm đúng một lần nữa: hỏi lại khi nó đang bận, hoặc hỏi rộng hơn khi có ít bài quá.
fn tim_bai(
    may: &Agent,
    goc: &str,
    ds: &[(String, String)],
    con: &dyn Fn() -> bool,
    nghi: Duration,
) -> Result<Vec<Bai>, Hong> {
    // cụm ngắn quá thì kho tin không nhận cả câu
    let cum = ds.iter().map(|x| gon(&x.1.replace(|c: char| !c.is_alphanumeric() && c != '-', " ")));
    let cum: Vec<String> = cum.filter(|c| c.chars().count() > 4).take(3).collect();
    let Some(rong) = cum.last() else { return Ok(vec![]) };
    let v: Vec<String> = cum.iter().map(|c| format!("\"{c}\"")).collect();
    // chỉ một cụm thì không được để trong ngoặc
    let mut q = if v.len() == 1 { v[0].clone() } else { format!("({})", v.join(" OR ")) };
    let mut bai: Vec<Bai> = vec![];
    for lan in 0..2 {
        if lan > 0 && !cho(nghi, con) {
            break;
        }
        match hoi_kho_tin(may, goc, &format!("{q} (sourcelang:vietnamese OR sourcelang:english)")) {
            Ok(v) => {
                for b in v {
                    // cùng một bài đăng lại nhiều nơi thì chỉ lấy một
                    if !bai.iter().any(|c| c.0 == b.0 || c.1 == b.1) {
                        bai.push(b);
                    }
                }
                if bai.len() >= 4 {
                    break;
                }
                q = rong.replace('-', " ");
            }
            Err((true, _)) if lan == 0 => {}
            Err(e) if bai.is_empty() => return Err(e),
            Err(_) => break,
        }
    }
    Ok(bai)
}
/// Tìm chuyện trong 30 ngày qua ở kho tin mở GDELT rồi mở từng bài ra đọc. Kho tin không chịu trả lời thì báo lý do.
pub fn tin_moi(
    may: &Agent,
    goc: &str,
    ds: &[(String, String)],
    con: &dyn Fn() -> bool,
    nghi: Duration,
) -> Result<Vec<Trang>, Hong> {
    let mut bai = tim_bai(may, goc, ds, con, nghi)?;
    bai.truncate(8);
    Ok(std::thread::scope(|s| {
        let v: Vec<_> = bai
            .iter()
            .map(|(link, ten, ngay)| {
                s.spawn(move || {
                    let mut t = doc_trang(may, link).ok()?;
                    if !ten.is_empty() {
                        t.ten = ten.clone();
                    }
                    let ngay: Vec<char> = ngay.chars().take(8).collect();
                    let ngay = if ngay.len() == 8 {
                        let c = |a: usize, b: usize| ngay[a..b].iter().collect::<String>();
                        format!("Đăng khoảng ngày {}/{}/{}\n", c(6, 8), c(4, 6), c(0, 4))
                    } else {
                        String::new()
                    };
                    t.chu = format!("{ngay}{}", cat(&t.chu, DAI_BAI));
                    Some(t)
                })
            })
            .collect();
        v.into_iter().filter_map(|t| t.join().ok().flatten()).take(6).collect()
    }))
}

const THANG: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
/// Chuyện trong 30 ngày qua do Wikipedia tiếng Anh ghi lại từng ngày, hỏi một lần là có cả tháng.
/// `nay` là số ngày kể từ 1/1/1970. Chỉ giữ chuyện dính tới các cụm từ, gom theo tháng, mới nhất trước.
pub fn chuyen_ngay(may: &Agent, goc: &str, nay: i64, ds: &[(String, String)]) -> Vec<Trang> {
    let ngay: Vec<(i64, u32, u32)> = (0..30).map(|i| ngay_tu(nay - i)).collect();
    let ten: Vec<String> =
        ngay.iter().map(|(n, t, d)| format!("Portal:Current events/{n} {} {d}", THANG[*t as usize - 1])).collect();
    let r = may
        .get(goc)
        .query_pairs([
            ("action", "query"),
            ("format", "json"),
            ("formatversion", "2"),
            ("prop", "revisions"),
            ("rvprop", "content"),
            ("rvslots", "main"),
            ("titles", &ten.join("|")),
        ])
        .call();
    let v: Value = match r {
        Ok(r) if r.status().as_u16() == 200 => {
            serde_json::from_reader(r.into_body().into_with_config().limit(8_000_000).reader()).unwrap_or_default()
        }
        _ => return vec![],
    };
    let mut muc: Vec<(usize, String)> = vec![];
    for p in v["query"]["pages"].as_array().into_iter().flatten() {
        let Some(i) = ten.iter().position(|t| p["title"] == t.as_str()) else { continue };
        let chu = p["revisions"][0]["slots"]["main"]["content"].as_str().unwrap_or("");
        muc.extend(doc_ngay(chu).into_iter().map(|c| (i, c)));
    }
    let mut chon = hop_nhat(&muc, ds);
    chon.sort_by_key(|i| muc[*i].0);
    let mut ra: Vec<Trang> = vec![];
    for (i, chu) in chon.into_iter().map(|i| &muc[i]) {
        let (n, t, d) = ngay[*i];
        let link = format!("https://en.wikipedia.org/wiki/Portal:Current_events/{}_{n}", THANG[t as usize - 1]);
        if ra.last().is_none_or(|x| x.link != link) {
            ra.push(Trang { ten: format!("Chuyện tháng {t}/{n} - Wikipedia"), link, chu: String::new() });
        }
        let x = &mut ra.last_mut().expect("vừa thêm").chu;
        if x.chars().count() < DAI_BAI {
            x.push_str(&format!("{d:02}/{t:02}/{n}: {chu}\n"));
        }
    }
    ra
}
/// Đọc một ngày trong trang «Current events». Mỗi dòng bắt đầu bằng dấu sao: dòng có link báo là một chuyện,
/// dòng không có là tên đề tài của các dòng lùi sâu hơn ở dưới.
fn doc_ngay(s: &str) -> Vec<String> {
    let mut s = s.to_string();
    while let Some(a) = s.find("<!--") {
        let b = s[a..].find("-->").map_or(s.len(), |k| a + k + 3);
        s.replace_range(a..b, "");
    }
    let (mut de, mut ra): (Vec<(usize, String)>, Vec<String>) = (vec![], vec![]);
    for l in s.lines().map(str::trim) {
        let sau = l.chars().take_while(|c| matches!(c, '*' | ':' | '#')).count();
        let chu = if sau > 0 { bo_dau_wiki(&l[sau..]) } else { String::new() };
        de.retain(|d| d.0 < sau);
        if chu.is_empty() {
            continue;
        }
        if l.contains("[http") || (chu.ends_with('.') && chu.len() > 60) {
            let ten: Vec<&str> = de.iter().rev().take(2).rev().map(|d| d.1.as_str()).collect();
            ra.push(if ten.is_empty() { chu } else { format!("{}: {chu}", ten.join(", ")) });
        } else {
            de.push((sau, chu));
        }
    }
    ra
}
/// Bỏ dấu của Wikipedia trong một dòng, giữ phần chữ người đọc thấy. Tên báo trong ngoặc ở cuối cũng bỏ.
fn bo_dau_wiki(s: &str) -> String {
    /// Thay từng cặp dấu mở đóng, cặp nằm trong cùng trước. Mỗi vòng chữ ngắn đi nên chắc chắn dừng.
    fn cap(s: &str, mo: &str, dong: &str, doi: fn(&str) -> String) -> String {
        let mut s = s.to_string();
        while let Some(b) = s.find(dong) {
            let a = s[..b].rfind(mo);
            let moi = a.map_or(String::new(), |a| doi(&s[a + mo.len()..b]));
            s.replace_range(a.unwrap_or(b)..b + dong.len(), &moi);
        }
        s
    }
    let s = cap(s, "{{", "}}", |x| {
        let mut v = x.split('|').map(str::trim);
        let ten = v.next().unwrap_or("");
        let v: Vec<&str> = v.filter(|a| !a.contains('=')).collect();
        match (ten.to_lowercase().as_str(), v.as_slice()) {
            ("co2", _) => "CO2".into(),
            (_, []) => " ".into(),
            ("convert" | "cvt", [a, "to" | "and" | "-" | "–" | "x", b, don_vi, ..]) => format!("{a}-{b} {don_vi}"),
            ("convert" | "cvt", [a, don_vi, ..]) => format!("{a} {don_vi}"),
            ("lang", [.., a]) => a.to_string(),
            (_, [a, ..]) if ten.len() <= 3 && ten.chars().all(|c| c.is_ascii_uppercase()) => format!("{ten} {a}"),
            (_, [a, ..]) => a.to_string(),
        }
    });
    let mut s = cap(&s, "[[", "]]", |x| match x.split_once(':') {
        Some(("File" | "Image" | "Category", _)) => String::new(),
        _ => x.rsplit('|').next().unwrap_or(x).to_string(),
    });
    while let Some(a) = s.find("[http") {
        let b = s[a..].find(']').map_or(s.len(), |k| a + k);
        let chu = s[a..b].split_once(' ').map_or("", |x| x.1.trim());
        let chu = if chu.trim_start_matches('\'').starts_with('(') { String::new() } else { chu.to_string() };
        s.replace_range(a..(b + 1).min(s.len()), &chu);
    }
    let s = s.replace("'''", "").replace("''", "");
    gon(&boc(&s, &s.to_ascii_lowercase()))
}
/// Chọn tối đa 24 chuyện có đủ chữ của ít nhất một cụm từ, dính nhiều cụm và mới hơn thì đứng trước.
/// Trả về vị trí trong `muc`. Nơi này ghi đủ chuyện trên đời, dính một chữ mà nhận thì toàn chuyện lạc đề.
fn hop_nhat(muc: &[(usize, String)], ds: &[(String, String)]) -> Vec<usize> {
    const BO: &[&str] = &["the", "of", "in", "on", "for", "and", "to", "an", "with", "new", "news", "latest", "recent"];
    let tach = |s: &str| -> Vec<String> {
        let s = s.to_lowercase();
        let v = s.split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 1 && !BO.contains(w));
        v.map(|w| w.strip_suffix("ies").map_or(w.trim_end_matches('s').into(), |x| format!("{x}y"))).collect()
    };
    // Vietnamese với Vietnam, tourist với tourism là một; earthquake với earth, mission với missile thì không
    let giong = |a: &str, b: &str| {
        let (n, dai) = (a.len().min(b.len()), a.len().max(b.len()));
        let chung = a.bytes().zip(b.bytes()).take_while(|(x, y)| x == y).count();
        a == b || (n >= 5 && chung == n && dai <= n + 3) || (chung >= 6 && dai <= chung + 1)
    };
    let cum: Vec<Vec<String>> = ds.iter().map(|x| tach(&x.1)).filter(|c| !c.is_empty()).collect();
    let mut chon: Vec<(usize, usize)> = vec![];
    for (i, m) in muc.iter().enumerate() {
        let chu = tach(&m.1);
        let du = |c: &&Vec<String>| {
            let co = c.iter().filter(|w| chu.iter().any(|x| giong(w, x))).count();
            // cụm từ ba chữ trở lên thì được thiếu một
            co >= c.len() - usize::from(c.len() > 2)
        };
        let n = cum.iter().filter(du).count();
        if n > 0 {
            chon.push((n, i));
        }
    }
    chon.sort_by_key(|c| (std::cmp::Reverse(c.0), muc[c.1].0));
    chon.truncate(24);
    chon.into_iter().map(|c| c.1).collect()
}

/// Bóc phần chữ của một trang HTML. Trả về (tên trang, chữ).
pub fn boc_chu(html: &str) -> (String, String) {
    let thuong = html.to_ascii_lowercase();
    let khuc = |mo: &str, dong: &str| -> Option<(usize, usize)> {
        let a = thuong.find(mo)?;
        let a = a + thuong[a..].find('>')? + 1;
        Some((a, a + thuong[a..].rfind(dong)?))
    };
    let ten = thuong
        .find("<title")
        .and_then(|a| Some(a + thuong[a..].find('>')? + 1))
        .and_then(|a| Some(gon(&chu_thuong(&html[a..a + thuong[a..].find("</title")?]))))
        .unwrap_or_default();
    // có phần bài viết thì chỉ lấy phần đó, khỏi dính thanh bên và quảng cáo
    let mut chu = String::new();
    for (mo, dong) in [("<article", "</article"), ("<main", "</main"), ("<body", "</body")] {
        if let Some((a, b)) = khuc(mo, dong) {
            chu = boc(&html[a..b], &thuong[a..b]);
            if chu.chars().count() > 400 {
                break;
            }
        }
    }
    if chu.is_empty() {
        chu = boc(html, &thuong);
    }
    (cat(&ten, 200), chu)
}
/// `t` là bản chữ thường của `s`, dài bằng nhau từng byte
fn boc(s: &str, t: &str) -> String {
    const BO: &[&str] = &[
        "script", "style", "noscript", "svg", "template", "nav", "footer", "aside", "form", "iframe", "button",
        "select",
    ];
    const KHOI: &[&str] = &[
        "p",
        "div",
        "br",
        "li",
        "ul",
        "ol",
        "h1",
        "h2",
        "h3",
        "h4",
        "h5",
        "h6",
        "tr",
        "table",
        "section",
        "article",
        "header",
        "blockquote",
        "figcaption",
        "figure",
        "dt",
        "dd",
        "pre",
        "hr",
    ];
    let mut ra = String::new();
    let mut i = 0;
    while i < s.len() {
        let Some(k) = t[i..].find('<') else {
            ra.push_str(&s[i..]);
            break;
        };
        ra.push_str(&s[i..i + k]);
        i += k;
        if t[i..].starts_with("<!--") {
            i = t[i..].find("-->").map_or(s.len(), |k| i + k + 3);
            continue;
        }
        let sau = t[i + 1..].trim_start_matches('/');
        let ten: &str = &sau[..sau.find(|c: char| !c.is_ascii_alphanumeric()).unwrap_or(sau.len())];
        if ten.is_empty() && !t[i + 1..].starts_with(['/', '!', '?']) {
            // dấu bé hơn nằm giữa câu chữ, không phải thẻ
            ra.push('<');
            i += 1;
            continue;
        }
        let het = t[i..].find('>').map_or(s.len(), |k| i + k + 1);
        if BO.contains(&ten) && !t[i..].starts_with("</") && !t[i..het].ends_with("/>") {
            let dong = format!("</{ten}");
            i = t[het..].find(&dong).map_or(s.len(), |k| {
                let d = het + k;
                t[d..].find('>').map_or(s.len(), |k| d + k + 1)
            });
            continue;
        }
        if KHOI.contains(&ten) {
            ra.push('\n');
        } else if ten == "td" || ten == "th" {
            ra.push(' ');
        }
        i = het;
    }
    ra = chu_thuong(&ra);
    ra.lines().map(gon).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n")
}
/// Gộp khoảng trắng
fn gon(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}
/// Đổi các mã như &amp; &agrave; &#7841; thành chữ
fn chu_thuong(s: &str) -> String {
    const TEN: &[(&str, &str)] = &[
        ("amp", "&"),
        ("lt", "<"),
        ("gt", ">"),
        ("quot", "\""),
        ("apos", "'"),
        ("nbsp", " "),
        ("ndash", "-"),
        ("mdash", "-"),
        ("hellip", "…"),
        ("ldquo", "“"),
        ("rdquo", "”"),
        ("lsquo", "‘"),
        ("rsquo", "’"),
        ("laquo", "«"),
        ("raquo", "»"),
        ("bull", "•"),
        ("middot", "·"),
        ("deg", "°"),
        ("times", "×"),
        ("copy", "©"),
        ("reg", "®"),
        ("trade", "™"),
        ("agrave", "à"),
        ("aacute", "á"),
        ("acirc", "â"),
        ("atilde", "ã"),
        ("egrave", "è"),
        ("eacute", "é"),
        ("ecirc", "ê"),
        ("igrave", "ì"),
        ("iacute", "í"),
        ("ograve", "ò"),
        ("oacute", "ó"),
        ("ocirc", "ô"),
        ("otilde", "õ"),
        ("ugrave", "ù"),
        ("uacute", "ú"),
        ("yacute", "ý"),
        ("Agrave", "À"),
        ("Aacute", "Á"),
        ("Acirc", "Â"),
        ("Atilde", "Ã"),
        ("Egrave", "È"),
        ("Eacute", "É"),
        ("Ecirc", "Ê"),
        ("Igrave", "Ì"),
        ("Iacute", "Í"),
        ("Ograve", "Ò"),
        ("Oacute", "Ó"),
        ("Ocirc", "Ô"),
        ("Otilde", "Õ"),
        ("Ugrave", "Ù"),
        ("Uacute", "Ú"),
        ("Yacute", "Ý"),
    ];
    let mut ra = String::with_capacity(s.len());
    let mut con = s;
    while let Some(k) = con.find('&') {
        ra.push_str(&con[..k]);
        con = &con[k..];
        let doi = con[1..].find(';').filter(|n| (1..=10).contains(n)).and_then(|n| {
            let m = &con[1..1 + n];
            let c = if let Some(h) = m.strip_prefix("#x").or(m.strip_prefix("#X")) {
                char::from_u32(u32::from_str_radix(h, 16).ok()?)?.to_string()
            } else if let Some(d) = m.strip_prefix('#') {
                char::from_u32(d.parse().ok()?)?.to_string()
            } else {
                TEN.iter().find(|t| t.0 == m)?.1.to_string()
            };
            Some((c, n + 2))
        });
        match doi {
            Some((c, n)) => {
                ra.push_str(&c);
                con = &con[n..];
            }
            None => {
                ra.push('&');
                con = &con[1..];
            }
        }
    }
    ra + con
}

#[cfg(test)]
pub(crate) mod thu {
    use super::*;
    use std::sync::{Arc, Mutex};
    /// Máy chủ giả: `tra` nhận link đã giải mã và phần thân của câu hỏi, trả về mã và chữ
    pub(crate) fn may_chu(tra: impl Fn(&str, &str) -> (u16, String) + Send + 'static) -> String {
        use std::io::{Read, Write};
        let nghe = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let goc = format!("http://{}", nghe.local_addr().unwrap());
        std::thread::spawn(move || {
            for mut k in nghe.incoming().flatten() {
                let (mut b, mut t) = (vec![], [0; 4096]);
                let (dau, than) = loop {
                    let n = k.read(&mut t).unwrap_or(0);
                    b.extend_from_slice(&t[..n]);
                    let s = String::from_utf8_lossy(&b).into_owned();
                    let Some((dau, than)) = s.split_once("\r\n\r\n").filter(|_| n > 0) else {
                        if n == 0 {
                            break (String::new(), String::new());
                        }
                        continue;
                    };
                    let dai = dau
                        .to_lowercase()
                        .split("content-length: ")
                        .nth(1)
                        .map_or(0, |x| x.split("\r\n").next().unwrap().parse::<usize>().unwrap());
                    if than.len() >= dai {
                        break (dau.to_string(), than.to_string());
                    }
                };
                let link = dau.split(' ').nth(1).unwrap_or("").replace('+', " ");
                let mut so = link.split('%');
                let mut giai = so.next().unwrap_or("").as_bytes().to_vec();
                for x in so {
                    giai.push(u8::from_str_radix(&x[..2], 16).unwrap());
                    giai.extend_from_slice(&x.as_bytes()[2..]);
                }
                let (ma, chu) = tra(&String::from_utf8_lossy(&giai), &than);
                let dai = chu.len();
                let _ = write!(k, "HTTP/1.1 {ma} X\r\ncontent-length: {dai}\r\nconnection: close\r\n\r\n{chu}");
            }
        });
        goc
    }
    fn cum(v: &[(&str, &str)]) -> Vec<(String, String)> {
        v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }
    /// Hỏi kho tin giả, nó trả lời lần lượt theo danh sách. Trả về kết quả và các câu nó đã nhận.
    fn kho_gia(dap: &[(u16, &str)], tu: &[(&str, &str)]) -> (Result<Vec<Bai>, Hong>, Vec<String>) {
        let nhan = Arc::new(Mutex::new(vec![]));
        let (g, dap) = (nhan.clone(), dap.iter().map(|d| (d.0, d.1.to_string())).collect::<Vec<_>>());
        let goc = may_chu(move |u, _| {
            let mut g = g.lock().unwrap();
            g.push(u.split("query=").nth(1).unwrap().split('&').next().unwrap().to_string());
            dap[g.len() - 1].clone()
        });
        let r = tim_bai(&crate::hang::may_goi(5), &goc, &cum(tu), &|| true, Duration::from_millis(1));
        let v = nhan.lock().unwrap().clone();
        (r, v)
    }
    #[test]
    fn kho_tin() {
        const NGU: &str = "(sourcelang:vietnamese OR sourcelang:english)";
        const CHAN: (u16, &str) = (429, "Please limit requests to one every 5 seconds or contact someone.");
        let tu = [("en", "EV battery-swap"), ("en", "AI"), ("en", "electric cars")];
        // bài viết có dấu chéo ngược sai, ký tự điều khiển, nửa ký tự hình: vẫn phải đọc được
        let bai = "{\"articles\": [{\"url\": \"https://a.vn/1\", \"title\": \"It\\'s \\ud83d here\u{1} \\u00e0\", \"seendate\": \"20261227T101500Z\"},\
            {\"url\": \"https://a.vn/2\", \"title\": \"Hai \\ud83d\\ude97\"}, {\"url\": \"https://b.vn/2\", \"title\": \"Hai \\ud83d\\ude97\"},\
            {\"url\": \"https://a.vn/3\", \"title\": \"Ba\"}, {\"url\": \"https://a.vn/4\", \"title\": \"C:\\\\x \\\"y\\\"\"}, {\"title\": \"thiếu link\"}]}";
        let (r, q) = kho_gia(&[CHAN, (200, bai)], &tu);
        let r = r.unwrap();
        assert_eq!(
            r.iter().map(|b| b.0.as_str()).collect::<Vec<_>>(),
            ["https://a.vn/1", "https://a.vn/2", "https://a.vn/3", "https://a.vn/4"]
        );
        assert_eq!(gon(&r[0].1), "It's here à");
        assert_eq!((r[1].1.as_str(), r[3].1.as_str(), r[0].2.as_str()), ("Hai 🚗", "C:\\x \"y\"", "20261227T101500Z"));
        assert_eq!(q, vec![format!("(\"EV battery-swap\" OR \"electric cars\") {NGU}"); 2]);
        // chặn cả hai lần: thôi, không hỏi thêm
        let (r, q) = kho_gia(&[CHAN, CHAN], &tu);
        assert!(matches!(&r, Err((true, c)) if c.starts_with("mã 429: Please limit")) && q.len() == 2, "{r:?}");
        // câu báo lỗi kèm mã 200 không phải là «không có bài nào», và hỏi lại cũng vô ích
        let (r, q) = kho_gia(&[(200, "The specified phrase is too short.\n")], &tu);
        assert!(matches!(&r, Err((false, c)) if c.contains("too short")) && q.len() == 1, "{r:?}");
        // ít bài thì hỏi rộng hơn đúng một lần, lần đó hỏng thì vẫn giữ bài đã có
        let it = "{\"articles\": [{\"url\": \"https://a.vn/1\", \"title\": \"Một\"}]}";
        let (r, q) = kho_gia(&[(200, it), CHAN], &[("en", "car-free day")]);
        assert_eq!((r.unwrap().len(), q), (1, vec![format!("\"car-free day\" {NGU}"), format!("car free day {NGU}")]));
        assert_eq!(kho_gia(&[], &[("en", "AI")]).0, Ok(vec![]));
    }
    #[test]
    fn chuyen_tung_ngay() {
        let hai_bay = "{{Current events|year=2026|month=12|day=27|content=\n\n<!-- All news items below this line -->\n'''Armed conflicts and attacks'''\n\
            *[[Red Sea crisis]]\n**[[2026 Yemen offensives]], [[Siege of Taiz]]\n***Five civilians are injured by shelling in [[Taiz]], [[Yemen]]. [https://a.vn/1 (''Al Jazeera'')]\n\n\
            ;Science and technology\n*A [[SpaceX Starship|Starship]] rocket carrying {{convert|100|t|lb|abbr=on}} of cargo flies {{convert|5|to|10|km}} above [[Texas]]&nbsp;today. [https://a.vn/2 (Reuters)] [https://a.vn/3 (AP)]\n\
            <!-- \n*Hidden rocket line. [https://a.vn/4 (AP)]\n-->\n*[[2026 in spaceflight]]\n**{{USS|Cole|DDG-67}} tracks a second rocket; CO<sub>2</sub> levels rise. [https://a.vn/5 (AP)]\n<!-- All news items above this line -->}}";
        assert_eq!(
            doc_ngay(hai_bay),
            [
                "Red Sea crisis, 2026 Yemen offensives, Siege of Taiz: Five civilians are injured by shelling in Taiz, Yemen.",
                "A Starship rocket carrying 100 t of cargo flies 5-10 km above Texas today.",
                "2026 in spaceflight: USS Cole tracks a second rocket; CO2 levels rise."
            ]
        );
        let goc = may_chu(move |u, _| {
            assert!(u.contains("|Portal:Current events/2026 November 29"), "{u}");
            let t = |n: &str, c: &str| serde_json::json!({"title": format!("Portal:Current events/{n}"), "revisions": [{"slots": {"main": {"content": c}}}]});
            let cu = "*Japan launches rockets with a new engine. [https://a.vn/6 (AP)]\n*An election is held in [[Peru]]. [https://a.vn/7 (AP)]";
            let v = serde_json::json!({"query": {"pages": [t("2026 November 30", cu), t("2026 December 27", hai_bay), {"title": "Portal:Current events/2026 December 28", "missing": true}]}});
            (200, v.to_string())
        });
        let may = crate::hang::may_goi(5);
        let hoi = |tu: &[(&str, &str)]| chuyen_ngay(&may, &goc, 20_815, &cum(tu));
        let v = hoi(&[("en", "rocket launches"), ("en", "rockets"), ("en", "electric cars")]);
        assert_eq!(
            v.iter().map(|t| t.ten.as_str()).collect::<Vec<_>>(),
            ["Chuyện tháng 12/2026 - Wikipedia", "Chuyện tháng 11/2026 - Wikipedia"]
        );
        assert_eq!(v[1].link, "https://en.wikipedia.org/wiki/Portal:Current_events/November_2026");
        assert_eq!(v[1].chu, "30/11/2026: Japan launches rockets with a new engine.\n");
        assert!(v[0].chu.starts_with("27/12/2026: A Starship rocket") && v[0].chu.lines().count() == 2, "{}", v[0].chu);
        // chỉ dính một chữ thì không nhận: tên lửa không có trong «rocket science», bầu cử không phải xe điện
        for tu in ["gold price", "rocket science", "electric cars", "spa", "the news"] {
            assert!(hoi(&[("en", tu)]).is_empty(), "{tu}");
        }
        assert_eq!(hoi(&[("en", "SpaceX Starship rocket")]).len(), 1, "cụm ba chữ được thiếu một");
        // dấu mở đóng lệch nhau: không được hoảng, không được lặp mãi
        for x in [
            "}}",
            "{{",
            "[[a",
            "a]]",
            "[http",
            "[http://x",
            "{{convert|5}}",
            "{{|}}",
            "[[|]]",
            "<!-- {{ [[ *",
            "'''''",
            "* [[a|b]]]] {{x|[[y}}",
        ] {
            doc_ngay(&format!("*{x} [http://a (b)]\n{x}"));
        }
    }
    /// Hỏi thật, để biết hai nơi này còn trả lời đúng khuôn app đang đọc
    #[test]
    #[ignore = "gọi Wikipedia và GDELT thật"]
    fn mang_that() {
        let (n, may) = (crate::hang::Noi::default(), crate::hang::may_goi(30));
        let w = wikipedia(&may, &|t| n.wiki.replace("{}", t), &cum(&[("vi", "mèo nhà"), ("en", "cat behavior")]));
        let nay = (crate::nen::bay_gio() / 86_400_000.0) as i64;
        let ngay = chuyen_ngay(&may, &n.wiki.replace("{}", "en"), nay, &cum(&[("en", "earthquake")]));
        let t = tin_moi(&may, &n.tin, &cum(&[("en", "electric cars"), ("en", "Vietnam tourism")]), &|| true, n.cho_tin);
        for x in w.iter().chain(&ngay).chain(t.iter().flatten()) {
            println!(
                "{} | {} | {} chữ | {}",
                x.ten,
                x.link,
                x.chu.chars().count(),
                x.chu.chars().take(120).collect::<String>().replace('\n', " ")
            );
        }
        assert!(w.len() == 2 && w.iter().all(|x| x.chu.len() > 500), "Wikipedia");
        assert!(!ngay.is_empty(), "chuyện từng ngày của Wikipedia");
        // kho tin chặn theo địa chỉ mạng thì đành chịu, app đã có nơi khác; còn kiểu hỏng khác là phải xem lại
        match t {
            Err((true, e)) => println!("GDELT đang chặn: {e}"),
            t => assert!(!t.unwrap().is_empty(), "GDELT"),
        }
    }
    #[test]
    fn mang_rieng() {
        for a in [
            "127.0.0.1",
            "10.0.0.5",
            "192.168.1.1",
            "172.16.3.4",
            "169.254.169.254",
            "100.64.0.1",
            "0.0.0.0",
            "::1",
            "fe80::1",
            "fd00::1",
            "::ffff:127.0.0.1",
        ] {
            assert!(!cong_khai(a.parse().unwrap()), "{a}");
        }
        for a in ["8.8.8.8", "113.161.1.1", "2606:4700::1111"] {
            assert!(cong_khai(a.parse().unwrap()), "{a}");
        }
        assert!(di_duoc(&"http://127.0.0.1:8080/".parse().unwrap()).is_err());
        assert!(di_duoc(&"file:///etc/passwd".parse().unwrap_or_default()).is_err());
    }
    #[test]
    fn boc_html() {
        let h = "<!DOCTYPE html><HTML><head><title>M&egrave;o &amp; ly nước</title><style>p{color:red}</style></head><body><nav>Trang chủ<a>Liên hệ</a></nav>\
            <article><h1>Vì sao mèo gạt đồ</h1><p>Mèo   ngủ <b>12</b>-16 ti&#7871;ng.</p><script>if (a<b) { x('</p>') }</script><ul><li>Một</li><li>Hai &lt; ba</li></ul><!-- bỏ <p>--></article><footer>2026</footer></body></HTML>";
        let (t, c) = boc_chu(h);
        assert_eq!(t, "Mèo & ly nước");
        assert_eq!(c, "Vì sao mèo gạt đồ\nMèo ngủ 12-16 tiếng.\nMột\nHai < ba");
        // thẻ hở, trang cụt: không được hoảng
        for x in ["<p", "<", "a<b và c", "<script>dở", "<article>", "&#xZZ; &", "<title>", "Ünïcödé <P>İstanbul</P>"]
        {
            boc_chu(x);
        }
        assert_eq!(boc_chu("3 < 5 và <b>7</b>").1, "3 < 5 và 7");
    }
    #[test]
    fn ghep_link() {
        let g: Uri = "https://a.vn/x/y?z=1".parse().unwrap();
        assert_eq!(ghep(&g, "/moi").unwrap().to_string(), "https://a.vn/moi");
        assert_eq!(ghep(&g, "//b.vn/c").unwrap().to_string(), "https://b.vn/c");
        assert_eq!(ghep(&g, "http://c.vn/").unwrap().to_string(), "http://c.vn/");
    }
}
