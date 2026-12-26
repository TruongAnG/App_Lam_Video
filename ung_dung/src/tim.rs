//! Đọc trang mạng người dùng đưa link và tra Wikipedia, để AI có tư liệu thật mà dựa vào.
use serde_json::Value;
use std::net::{IpAddr, ToSocketAddrs};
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

/// Tìm chuyện trong 30 ngày qua ở kho tin mở GDELT rồi mở từng bài ra đọc
pub fn tin_moi(may: &Agent, goc: &str, ds: &[(String, String)]) -> Vec<Trang> {
    let mut bai: Vec<(String, String, String)> = vec![];
    for (i, (_, tu)) in ds.iter().take(3).enumerate() {
        if i > 0 {
            // kho tin này xin mỗi lần hỏi cách nhau năm giây
            std::thread::sleep(std::time::Duration::from_millis(5_200));
        }
        let q = format!("{tu} (sourcelang:vietnamese OR sourcelang:english)");
        let r = may
            .get(goc)
            .query_pairs([
                ("query", q.as_str()),
                ("mode", "artlist"),
                ("format", "json"),
                ("timespan", "30d"),
                ("maxrecords", "15"),
                ("sort", "hybridrel"),
            ])
            .call();
        let Ok(r) = r else { continue };
        let v: Value =
            serde_json::from_reader(r.into_body().into_with_config().limit(4_000_000).reader()).unwrap_or_default();
        for a in v["articles"].as_array().into_iter().flatten() {
            let l = |k: &str| a[k].as_str().unwrap_or("").trim().to_string();
            let (link, ten, ngay) = (l("url"), l("title"), l("seendate"));
            // cùng một bài đăng lại nhiều nơi thì chỉ lấy một
            if !link.is_empty() && !bai.iter().any(|b| b.0 == link || b.1 == ten) {
                bai.push((link, ten, ngay));
            }
        }
        if bai.len() >= 8 {
            break;
        }
    }
    bai.truncate(8);
    std::thread::scope(|s| {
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
    })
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
mod thu {
    use super::*;
    /// Hỏi thật, để biết hai nơi này còn trả lời đúng khuôn app đang đọc
    #[test]
    #[ignore = "gọi Wikipedia và GDELT thật"]
    fn mang_that() {
        let (n, may) = (crate::hang::Noi::default(), crate::hang::may_goi(30));
        let tu = |v: &[(&str, &str)]| -> Vec<(String, String)> {
            v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
        };
        let w = wikipedia(&may, &|t| n.wiki.replace("{}", t), &tu(&[("vi", "mèo nhà"), ("en", "cat behavior")]));
        let t = tin_moi(&may, &n.tin, &tu(&[("en", "electric cars"), ("en", "Vietnam tourism")]));
        for x in w.iter().chain(&t) {
            println!(
                "{} | {} | {} chữ | {}",
                x.ten,
                x.link,
                x.chu.chars().count(),
                x.chu.chars().take(120).collect::<String>().replace('\n', " ")
            );
        }
        assert!(w.len() == 2 && w.iter().all(|x| x.chu.len() > 500), "Wikipedia");
        assert!(!t.is_empty(), "GDELT");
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
