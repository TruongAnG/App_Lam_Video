//! Dựng cảnh từ lời có sẵn mà không cần AI: tách câu, khớp hình theo từ, chọn cách bày, bối cảnh, dáng người.
use crate::{
    canh::*,
    chu::bo_dau,
    hinh,
    loi_van::{doc_so, tach_cau},
    tu_dien,
};
use std::collections::HashMap;

/// Từ hay gặp nhưng không gợi hình gì (viết không dấu)
const BO: &[&str] = &[
    "va", "la", "cua", "cho", "nhung", "cac", "mot", "co", "khong", "thi", "ma", "da", "se", "duoc", "bi", "nay", "do",
    "khi", "voi", "de", "trong", "ra", "vao", "len", "xuong", "di", "den", "tu", "ban", "toi", "no", "ho", "ta",
    "minh", "rat", "qua", "nhat", "hon", "cung", "van", "con", "neu", "vi", "sao", "gi", "nhu", "the", "nao", "ai",
    "hai", "ba", "bon", "nam", "sau", "bay", "tam", "chin", "muoi", "of", "and", "to", "in", "is", "it", "a", "an",
    "you", "that", "for", "on", "are", "with", "as", "this", "have", "from", "they", "we", "be", "or", "by", "not",
    "but", "what", "can", "your", "when", "just", "like", "its", "so", "at", "one", "all", "how", "than", "then",
    "more", "back", "end", "top", "up", "ok", "no",
];
/// Điểm của từ nằm trong bảng soạn tay, luôn thắng tên hình
const SOAN: i32 = 40;

type Bang = HashMap<String, (String, i32)>;
struct Khop {
    vi_tri: usize,
    diem: i32,
    hinh: String,
    tu: String,
}
/// Bảng tra từ sang hình và sang bối cảnh, dựng một lần
#[derive(Default)]
pub struct Tra {
    viet: Bang,
    anh: Bang,
    noi: Vec<(&'static str, &'static str)>,
}

fn tach(s: &str) -> Vec<String> {
    s.to_lowercase()
        .split_whitespace()
        .map(|x| x.trim_matches(|c: char| !c.is_alphanumeric()).to_string())
        .filter(|x| !x.is_empty())
        .collect()
}
/// Câu viết thường, dấu câu thành khoảng trắng, để dò cả cụm từ
fn phang(s: &str) -> String {
    let t: String = s.to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect();
    format!(" {} ", t.split_whitespace().collect::<Vec<_>>().join(" "))
}
fn khop(b: &Bang, w: &[String]) -> Vec<Khop> {
    let (mut o, mut i) = (vec![], 0);
    while i < w.len() {
        let mut nhay = 1;
        for k in (1..=4.min(w.len() - i)).rev() {
            let c = w[i..i + k].join(" ");
            let so_it = || c.strip_suffix('s').filter(|_| k == 1).and_then(|c| b.get(c));
            let Some((h, d)) = b.get(&c).or_else(so_it) else { continue };
            if k == 1 && *d < SOAN && (c.chars().count() < 2 || BO.contains(&bo_dau(&c).as_str())) {
                continue;
            }
            nhay = k;
            if !h.is_empty() {
                o.push(Khop { vi_tri: i, diem: d + k as i32 * 5, hinh: h.clone(), tu: c });
            }
            break;
        }
        i += nhay;
    }
    o
}

impl Tra {
    pub fn moi() -> Tra {
        let mut t = Tra::default();
        tu_dien::moi_tu(|h, w, anh| {
            let b = if anh { &mut t.anh } else { &mut t.viet };
            b.insert(w.into(), (h.into(), SOAN));
        });
        // tên hình trong kho phải khớp trọn; từ khoá phụ chỉ nhận cụm từ hai tiếng trở lên
        let them = |b: &mut Bang, e: &str, s: &str, d: i32| {
            let s = s.trim().to_lowercase();
            if s.chars().count() < 2 || s.split_whitespace().count() > 3 {
                return;
            }
            let moi = (e.to_string(), d);
            let o = b.entry(s).or_insert_with(|| moi.clone());
            let hang = |x: &(String, i32)| (-x.1, x.0.chars().count(), x.0.clone());
            if hang(&moi) < hang(o) {
                *o = moi;
            }
        };
        hinh::moi_muc(|e, ten, khoa, anh| {
            them(&mut t.viet, e, ten, 12);
            for k in khoa.split(['|', ',']).filter(|k| k.trim().contains(' ')) {
                them(&mut t.viet, e, k, 6);
            }
            them(&mut t.anh, e, anh, 12);
        });
        for (ma, ds) in tu_dien::NOI {
            t.noi.extend(ds.split(',').map(|c| (c.trim(), *ma)));
        }
        t.noi.sort_by_key(|(c, _)| std::cmp::Reverse(c.chars().count()));
        t
    }
    /// Các hình hợp với một câu, theo thứ tự xuất hiện: (hình, từ gợi)
    pub fn hop(&self, s: &str, n: usize) -> Vec<(String, String)> {
        let w = tach(s);
        let (viet, anh) = (khop(&self.viet, &w), khop(&self.anh, &w));
        let tong = |v: &[Khop]| v.iter().map(|k| k.diem).sum::<i32>();
        let mut v = if tong(&anh) > tong(&viet) { anh } else { viet };
        v.sort_by_key(|k| std::cmp::Reverse(k.diem));
        let mut giu: Vec<Khop> = vec![];
        for k in v {
            if giu.len() < n && !giu.iter().any(|g| g.hinh == k.hinh) {
                giu.push(k);
            }
        }
        giu.sort_by_key(|k| k.vi_tri);
        giu.into_iter().map(|k| (k.hinh, k.tu)).collect()
    }
    /// Bối cảnh hợp với câu, nếu câu có nhắc tới
    pub fn noi(&self, s: &str) -> Option<&'static str> {
        let l = phang(s);
        self.noi.iter().find(|(c, _)| l.contains(&format!(" {c} "))).map(|x| x.1)
    }
}

/// Lời nhắc tới việc gì thì nhân vật làm dáng đó
const DANG: &[(&str, &str)] = &[
    ("ngu", "ngủ, giấc ngủ, buồn ngủ, đi ngủ, sleep, sleeping, asleep"),
    ("khoc", "khóc, bật khóc, cry, crying"),
    ("mua", "nhảy múa, múa, dance, dancing"),
    ("chay", "chạy, chạy trốn, bỏ chạy, đuổi theo, vội, run, running, chase, hurry"),
    ("di", "đi bộ, bước đi, đi dạo, walk, walking"),
    ("nhay", "nhảy, nhảy lên, jump, jumping"),
    ("om_dau", "đau đầu, hoảng loạn, trời ơi, thất bại, phá sản, headache, panic, failed"),
    ("nga", "ngã, vấp, trượt chân, fell, fall down, slip"),
    ("run", "lạnh, sợ, sợ hãi, run rẩy, cold, freezing, afraid, scared"),
    ("lau_mo_hoi", "nóng, mệt, mệt mỏi, kiệt sức, vất vả, hot, tired, exhausted"),
    ("dien_thoai", "điện thoại, nhắn tin, lướt mạng, phone, smartphone, texting"),
    ("an", "ăn, uống, bữa ăn, bữa cơm, bữa sáng, eat, eating, drink, drinking"),
    ("ngoi", "ngồi, làm việc, học bài, sit, sitting, working"),
    ("bay", "bay lên, biết bay, fly, flying"),
    ("day", "đẩy, push"),
    ("tim", "yêu, tình yêu, love"),
    ("gio_tay", "thắng, chiến thắng, thành công, hoan hô, vô địch, ăn mừng, win, won, victory, celebrate"),
    ("suy_nghi", "nghĩ, suy nghĩ, tự hỏi, thắc mắc, think, thinking, wonder"),
    ("nhun_vai", "không biết, không ai biết, chưa rõ, nobody knows, no idea"),
    ("vay", "xin chào, chào bạn, tạm biệt, hẹn gặp lại, hello, goodbye, see you"),
];
const MAT: &[(&str, &str)] = &[
    ("ngu", "ngủ, giấc ngủ, buồn ngủ, sleep, asleep"),
    ("khoc", "khóc, bật khóc, cry, crying"),
    ("gian", "giận, tức giận, bực, cáu, ghét, angry, hate"),
    ("so", "sợ, sợ hãi, nguy hiểm, scared, afraid, danger"),
    ("soc", "bất ngờ, ngạc nhiên, kinh ngạc, hoảng loạn, trời ơi, không ngờ, surprised, shocked, unexpected"),
    ("dau", "đau, đau đầu, bị thương, pain, hurt"),
    ("buon", "buồn, cô đơn, thất bại, nghèo, sad, lonely, failed, poor"),
    ("met", "mệt, mệt mỏi, kiệt sức, vất vả, tired, exhausted"),
    ("tham", "đói, ngon, thèm, hungry, tasty, delicious"),
    ("yeu", "yêu, tình yêu, thích, love"),
    ("phe", "thư giãn, nghỉ ngơi, bình tĩnh, relax, calm"),
    ("nghi", "nghĩ, suy nghĩ, tự hỏi, thắc mắc, think, wonder"),
    ("cuoi", "vui, cười, hạnh phúc, thành công, chiến thắng, happy, laugh, success, win"),
];
/// Dáng (hoặc nét mặt) hợp với lời, kèm các từ đã gợi ra nó
fn theo_loi(l: &str, ds: &[(&'static str, &'static str)]) -> (Option<&'static str>, &'static str) {
    ds.iter()
        .find(|(_, v)| v.split(',').any(|c| l.contains(&format!(" {} ", c.trim()))))
        .map_or((None, ""), |x| (Some(x.0), x.1))
}

const DON_VI: &[&str] = &[
    "tiếng",
    "giờ",
    "phút",
    "giây",
    "ngày",
    "tuần",
    "tháng",
    "năm",
    "tuổi",
    "người",
    "lần",
    "km",
    "kg",
    "m",
    "cm",
    "mét",
    "tấn",
    "lít",
    "gram",
    "đồng",
    "nghìn",
    "ngàn",
    "triệu",
    "tỷ",
    "tỉ",
    "độ",
    "con",
    "cái",
    "loài",
    "nước",
    "bước",
    "phần",
    "trăm",
    "hours",
    "minutes",
    "seconds",
    "days",
    "weeks",
    "months",
    "years",
    "people",
    "times",
    "kilometres",
    "kilometers",
    "metres",
    "meters",
    "tonnes",
    "tons",
    "litres",
    "liters",
    "thousand",
    "million",
    "billion",
    "percent",
    "degrees",
    "steps",
    "species",
    "countries",
    "dollars",
];
/// Con số đáng cho hiện to: (số, đơn vị, phần lời đứng trước)
fn con_so(c: &str) -> Option<(String, String, String)> {
    let w: Vec<&str> = c.split_whitespace().collect();
    let la_so = |s: &str| s.chars().next().is_some_and(|x| x.is_ascii_digit());
    let i = w.iter().position(|x| la_so(x))?;
    // «12 tới 16 tiếng» lấy số sau
    let i = if w.get(i + 1).is_some_and(|x| matches!(*x, "tới" | "đến" | "-" | "to"))
        && w.get(i + 2).is_some_and(|x| la_so(x))
    {
        i + 2
    } else {
        i
    };
    let so = w[i].trim_end_matches(['.', ',', '!', '?', ';', ':']);
    let (so, phan) = match so.strip_suffix('%') {
        Some(s) => (s, "%"),
        None => (so, ""),
    };
    if doc_so(so)? < 10.0 && phan.is_empty() || !so.chars().all(|x| x.is_ascii_digit() || matches!(x, '.' | ',')) {
        return None;
    }
    let gon = |s: &&&str| s.trim_end_matches(['.', ',', '!', '?', ';', ':']).to_lowercase();
    let dv: Vec<String> =
        w[i + 1..].iter().take(2).map(|s| gon(&s)).take_while(|s| DON_VI.contains(&s.as_str())).collect();
    let truoc = if i <= 5 { w[..i].join(" ") } else { String::new() };
    Some((so.into(), if phan.is_empty() { dv.join(" ") } else { phan.into() }, truoc))
}

/// Từ nối: cắt chữ trên hình ngay trước những từ này nghe vẫn trọn ý
const NOI_CAU: &[&str] = &[
    "vì", "nhưng", "thì", "lúc", "khi", "để", "mà", "nếu", "và", "nên", "rồi", "hoặc", "because", "but", "when", "so",
    "and", "if", "while", "then", "that",
];
/// Từ mở đầu phần kể về chủ ngữ; đứng trước nó là một cụm tên gọi
const VI_NGU: &[&str] = &[
    "rất",
    "hay",
    "đã",
    "đang",
    "sẽ",
    "là",
    "có",
    "không",
    "cũng",
    "bị",
    "được",
    "vẫn",
    "luôn",
    "thường",
    "phải",
    "cần",
    "muốn",
    "vừa",
    "chỉ",
    "lại",
    "is",
    "are",
    "was",
    "were",
    "has",
    "have",
    "had",
    "will",
    "can",
    "often",
    "always",
    "never",
];
/// Chữ gọn để hiện trên hình. Câu dài mà không có chỗ cắt trọn ý thì để trống, vì phụ đề đã có lời.
fn chu_gon(s: &str, n: usize) -> String {
    let gon = |s: &str| s.trim().trim_end_matches(['.', ',', ';', ':', '…']).to_string();
    let w: Vec<&str> = s.split_whitespace().collect();
    if w.len() <= n {
        return gon(s);
    }
    let cat = |i: &usize| {
        w[*i - 1].ends_with([',', ':', ';', '.', '!', '?']) || NOI_CAU.contains(&w[*i].to_lowercase().as_str())
    };
    let ten = |i: &usize| VI_NGU.contains(&w[*i].to_lowercase().as_str());
    (2..=n).rev().find(cat).or_else(|| (2..=n).find(ten)).map(|i| gon(&w[..i].join(" "))).unwrap_or_default()
}
pub fn hoa_dau(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|x| x.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// Tên cho video lấy từ câu đầu của bài
pub fn ten_video(bai: &str) -> String {
    let dong = bai.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or_default();
    let het = dong
        .match_indices(['.', '!', '?'])
        .map(|(i, d)| i + d.len())
        .find(|i| dong[*i..].starts_with(' '))
        .unwrap_or(dong.len());
    let c = &dong[..het];
    if c.split_whitespace().count() <= 12 {
        return c.trim().trim_end_matches(['.', ',', ';', ':']).to_string();
    }
    let gon = chu_gon(c, 12);
    if gon.is_empty() {
        c.split_whitespace().take(10).collect::<Vec<_>>().join(" ") + "…"
    } else {
        gon
    }
}

/// Dựng cảnh cho cả bài
pub fn dung_san(bai: &str, tra: &Tra) -> Vec<Canh> {
    dung_cau(&tach_cau(bai), tra)
}
/// Dựng cảnh cho các câu đã tách sẵn, mỗi câu đúng một cảnh
pub fn dung_cau(cau: &[String], tra: &Tra) -> Vec<Canh> {
    let n = cau.len();
    let mut noi = cau.iter().find_map(|c| tra.noi(c)).unwrap_or("troi");
    let mut truoc = "";
    let dang_san = ["dung", "chi", "suy_nghi", "gio_tay", "nhun_vai", "chi_len", "khoanh_tay", "vay"];
    let dung = |(i, c): (usize, &String)| {
        let l = phang(c);
        noi = tra.noi(c).unwrap_or(noi);
        let so = con_so(c);
        let hoi = c.trim_end().ends_with('?');
        let ((dang, viec), (mat, cam)) = (theo_loi(&l, DANG), theo_loi(&l, MAT));
        // việc nhân vật đang diễn thì thôi không bày thêm hình: đã ngồi thì khỏi vẽ cái ghế cạnh bên
        let da_dien = |k: &str| [viec, cam].iter().any(|v| v.split(',').any(|c| c.trim() == k));
        let mut hop = tra.hop(c, 5);
        if dang.is_some() || mat.is_some() {
            hop.retain(|(_, k)| !da_dien(k));
        }
        hop.truncate(4);
        let gon = chu_gon(c, 6);
        let bo = if i == 0 {
            "mo_man"
        } else if i + 1 == n && n > 2 {
            "ket"
        } else if so.is_some() && truoc != "so_lon" {
            "so_lon"
        } else if hop.len() >= 3 {
            ["nhieu_hinh", "chuoi"][i % 2]
        } else if hop.is_empty() && !gon.is_empty() && dang.is_none() && truoc != "chu_lon" {
            "chu_lon"
        } else if hoi || hop.is_empty() || dang.is_some() {
            "nhan_vat"
        } else {
            ["nhan_vat", "vat_the", "nhan_vat", "phong_to"][i % 4]
        };
        truoc = bo;
        let (gt, dv, dau) = so.unwrap_or_default();
        // cả câu ngắn thì phụ đề đã hiện đủ, chỉ nhắc lại ở cảnh mở, cảnh kết và cảnh toàn chữ
        let ca_cau = c.split_whitespace().count() <= 6;
        let chu = match bo {
            "so_lon" => dau,
            "mo_man" | "ket" | "chu_lon" => gon,
            _ if ca_cau => String::new(),
            _ => gon,
        };
        let nguoi = matches!(bo, "nhan_vat" | "mo_man" | "ket").then(|| NguoiDat {
            dang: dang
                .unwrap_or(if hoi {
                    "suy_nghi"
                } else if bo == "ket" {
                    "vay"
                } else {
                    dang_san[i % 8]
                })
                .into(),
            mat: mat
                .unwrap_or(if hoi {
                    "nghi"
                } else if c.ends_with('!') {
                    "cuoi"
                } else {
                    ["vui", "binh_thuong"][i % 2]
                })
                .into(),
            noi: "1".into(),
            ..Default::default()
        });
        Canh {
            loi: c.clone(),
            bo_cuc: bo.into(),
            boi_canh: noi.into(),
            chu,
            hinh: hop.into_iter().map(|(e, k)| HinhDat { e, chu: hoa_dau(&k), luc: k, ..Default::default() }).collect(),
            nguoi: nguoi.into_iter().collect(),
            so: So { gt, dv },
            may_quay: ["vao", "ra", "phai", "trai"][i % 4].into(),
            ..Default::default()
        }
    };
    cau.iter().enumerate().map(dung).collect()
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn khop_tu() {
        let t = Tra::moi();
        let h = |s: &str| t.hop(s, 4).into_iter().map(|x| x.0).collect::<Vec<_>>().join("");
        assert_eq!(h("Mẹ đi chợ mua cá."), "👩🛒🐟");
        assert_eq!(h("Con mèo nhà tôi rất hay gạt ly nước."), "🐈🫗");
        assert_eq!(h("Đầu tư chứng khoán là hành động mạo hiểm"), "📈");
        assert_eq!(h("My cats love fish"), "🐈❤🐟");
        assert_eq!(h("Vì sao mọi người bình thường?"), "");
        assert_eq!(t.noi("Vì sao mèo hay gạt đồ?"), None);
        assert_eq!(t.noi("Các nhà khoa học vừa tìm ra"), Some("phong_lab"));
        assert_eq!(t.noi("Đáy biển sâu lắm"), Some("duoi_nuoc"));
    }
    #[test]
    fn chu() {
        assert_eq!(chu_gon("Nó làm vậy lúc tôi ngồi làm việc.", 6), "Nó làm vậy");
        assert_eq!(chu_gon("Con mèo nhà tôi rất hay gạt ly nước.", 6), "Con mèo nhà tôi");
        assert_eq!(chu_gon("Hôm sau nó lại làm.", 6), "Hôm sau nó lại làm");
        assert_eq!(chu_gon("Ngoài khơi xa tít mù tắp ấy sóng đánh dạt dào", 6), "");
    }
    #[test]
    fn so() {
        assert_eq!(
            con_so("Mèo ngủ chừng 12 tới 16 tiếng mỗi ngày."),
            Some(("16".into(), "tiếng".into(), "Mèo ngủ chừng 12 tới".into()))
        );
        assert_eq!(con_so("Khoảng 90% là nước"), Some(("90".into(), "%".into(), "Khoảng".into())));
        assert_eq!(con_so("Có 3 người"), None);
        assert_eq!(con_so("Hơn 8 triệu người").map(|x| x.1), None);
        assert_eq!(con_so("Tới 120 triệu người xem").map(|x| x.1), Some("triệu người".into()));
    }
    #[test]
    fn dung() {
        let c = dung_san("Con mèo nhà tôi rất hay gạt ly nước.\nNó làm vậy lúc tôi ngồi làm việc.\nMèo ngủ tới 16 tiếng mỗi ngày.\nTôi vỗ tay thì nó chạy.\nHôm sau nó lại làm.", &Tra::moi());
        let b: Vec<_> = c.iter().map(|c| c.bo_cuc.as_str()).collect();
        assert_eq!(b, ["mo_man", "nhan_vat", "so_lon", "nhan_vat", "ket"]);
        assert_eq!((c[2].so.gt.as_str(), c[2].so.dv.as_str(), c[2].chu.as_str()), ("16", "tiếng", "Mèo ngủ tới"));
        assert_eq!(c[1].nguoi[0].dang, "ngoi");
        assert!(c[1].hinh.is_empty());
        assert_eq!(ten_video("Con mèo nhà tôi rất hay gạt ly nước.\nNó chạy."), "Con mèo nhà tôi rất hay gạt ly nước");
        assert_eq!(c[3].nguoi[0].dang, "chay");
    }
}
