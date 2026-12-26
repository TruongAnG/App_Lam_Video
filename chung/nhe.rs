//! Lời nhờ ngắn cho AI chạy trong máy. Nó nhỏ hơn AI trên mạng nhiều, nên mỗi lần chỉ nhờ một việc và để nó trả lời
//! bằng từng dòng chữ thường, không bắt viết JSON. Hình thì vẫn dựa vào phần tự khớp theo từ của app.
use crate::{
    du_lieu as dl,
    to_ai::{Huong, KichBan, TuLieu, YTuong, Y},
};
use loi::{
    canh::*,
    kieu, loi_van, mem,
    nguoi::{self, NhanVat},
};
use serde_json::{json, Value};

/// Các dòng có chữ, bỏ gạch đầu dòng, số thứ tự, dấu in đậm mà AI hay thêm vào
fn dong(s: &str) -> Vec<String> {
    let sach = |l: &str| {
        let mut t = l.trim().trim_start_matches(['-', '*', '•', '#', '>', '–']).trim();
        let sau_so = t.trim_start_matches(|c: char| c.is_ascii_digit());
        if sau_so.len() < t.len() {
            if let Some(r) = sau_so.strip_prefix(['.', ')', ':']).filter(|r| r.starts_with(' ')) {
                t = r.trim();
            }
        }
        t.replace("**", "").replace('`', "").trim().trim_matches(['"', '“', '”']).trim().to_string()
    };
    s.lines().map(sach).filter(|t| !t.is_empty()).collect()
}
fn cat(s: &str, n: usize) -> String {
    s.trim().chars().take(n).collect()
}

// ---------- tư liệu ----------
/// Máy chủ ghép thêm vài trang tra được vào cuối lời nhờ này
pub fn tim(de: &De) -> String {
    format!(
        "Đề tài của một video ngắn: {}\nĐọc các trang ở cuối, chọn 5 tới 8 điều cụ thể, lạ và sát đề tài nhất: con số, năm, tên, cơ chế.\n- Mỗi dòng một điều, viết lại bằng lời của bạn trong một câu tiếng Việt ngắn.\n- Cuối dòng ghi số của trang trong ngoặc vuông.\n- Chỉ lấy điều có trong trang. Điều không dính tới đề tài thì bỏ.\nVí dụ: Mèo nhà ngủ 12 tới 16 tiếng mỗi ngày. [1]\nChỉ viết các dòng đó, không viết gì khác.",
        cat(&de.y, 600)
    )
}
pub fn doc_tim(s: &str, nguon: &[(String, String)]) -> Option<TuLieu> {
    let y = dong(s).into_iter().filter_map(|l| {
        let (noi, so) = match l.rsplit_once('[') {
            Some((a, b)) => (a.trim().to_string(), b.trim_end_matches(['.', ']', ' ']).parse::<usize>().unwrap_or(0)),
            None => (l, 0),
        };
        let (ten_nguon, nguon) = so.checked_sub(1).and_then(|i| nguon.get(i)).cloned().unwrap_or_default();
        (noi.split_whitespace().count() >= 5 && !noi.ends_with(':')).then(|| Y {
            noi,
            nguon,
            ten_nguon,
            chac: "vừa".into(),
        })
    });
    Some(TuLieu { y: y.take(10).collect(), ..Default::default() })
}

// ---------- định dạng, tên video ----------
/// Câu hỏi đã nói rõ cách kể thì khỏi hỏi AI: «vì sao» là giải thích, «nếu» là giả định…
fn doan_cach_ke(y: &str) -> Option<&'static str> {
    let l = format!(" {} ", y.to_lowercase().replace(|c: char| !c.is_alphanumeric(), " "));
    let co = |ds: &str| ds.split(',').any(|t| l.contains(&format!(" {} ", t.trim())));
    let dem = l.split_whitespace().take(3).any(|w| w.parse::<u32>().is_ok_and(|n| (2..=50).contains(&n)));
    let ma = if co("nếu, sẽ ra sao, chuyện gì xảy ra, điều gì xảy ra, giả sử, what if, what happens")
        || y.contains("如果")
    {
        "gia_dinh"
    } else if co("so sánh, vs, khác nhau, khác gì, giống nhau, cái nào hơn, difference, compare, better")
        || y.contains("区别")
    {
        "so_sanh"
    } else if co("top, những điều, những cách, danh sách, bí quyết")
        || (dem
            && co(
                "cách, điều, mẹo, loại, thứ, món, nơi, sự thật, lý do, con, ways, things, facts, reasons, tips, places",
            ))
    {
        "danh_sach"
    } else if co("vì sao, tại sao, làm sao, thế nào, là gì, hoạt động, why, how, what is")
        || y.contains("为什么")
        || y.contains("怎么")
    {
        "giai_thich"
    } else if co("kể chuyện, câu chuyện, chuyện về, cuộc đời, truyền thuyết, sự tích, story") {
        "ke_chuyen"
    } else {
        return None;
    };
    dl::dinh_dang(ma).map(|d| d.ma)
}
/// Cách kể người dùng chọn, không chọn thì đoán từ đề bài
fn cach_ke(de: &De) -> Option<&'static dl::DinhDang> {
    dl::dinh_dang(&de.dinh_dang).or_else(|| doan_cach_ke(&de.y).and_then(dl::dinh_dang))
}
pub fn y(de: &De, ngu: &str) -> String {
    let dd = match cach_ke(de) {
        Some(d) => format!("Cách kể đã chọn: {}: {}", d.ma, d.ten),
        None => format!(
            "Các cách kể:\n{}",
            dl::DINH_DANG
                .iter()
                .chain(dl::DINH_DANG_THEM)
                .map(|d| format!("{}: {}, {}", d.ma, d.ten, d.muc_tieu.to_lowercase()))
                .collect::<Vec<_>>()
                .join("\n")
        ),
    };
    let (k, khuon) = if de.tu_chon_kieu {
        let ds = kieu::KIEU.iter().map(|k| format!("{}: {}", k.ma, k.ten)).collect::<Vec<_>>().join("\n");
        (format!("\nCác kiểu hình:\n{ds}"), "mã cách kể | mã kiểu hình | tên video | góc kể")
    } else {
        (String::new(), "mã cách kể | tên video | góc kể")
    };
    let de_ = if de.y.trim().is_empty() { cat(&de.tu_lieu, 1500) } else { cat(&de.y, 600) };
    format!(
        "Chọn cách kể cho một video ngắn. Đề tài: {de_}\n{dd}{k}\nTrả lời đúng một dòng theo khuôn: {khuon}\nTên video viết bằng {}, dưới 9 từ, gây tò mò mà không nói quá. Góc kể là một câu ngắn.",
        dl::ten_ngu(ngu)
    )
}
pub fn doc_y(s: &str, de: &De) -> Option<YTuong> {
    let l = dong(s).into_iter().find(|l| l.contains('|'))?;
    let p: Vec<&str> = l.split('|').map(str::trim).filter(|x| !x.is_empty()).collect();
    let sau = if de.tu_chon_kieu { 2 } else { 1 };
    let ten = p.get(sau)?.trim_matches(['"', '«', '»', '“', '”']).to_string();
    let goc = p.get(sau + 1).map(|x| x.to_string()).unwrap_or_default();
    Some(YTuong {
        dinh_dang: cach_ke(de).map_or(p[0], |d| d.ma).into(),
        kieu: if de.tu_chon_kieu { p[1].into() } else { String::new() },
        huong: vec![Huong { ten, goc, diem: 7.0, ..Default::default() }],
        ..Default::default()
    })
}

// ---------- kịch bản ----------
pub fn viet(de: &De, ngu: &str, t: &TuLieu, y: &YTuong, n: u32, dv: &str) -> String {
    let h = y.huong.get(y.chon).cloned().unwrap_or_default();
    let dd = dl::dinh_dang(&y.dinh_dang);
    let mut tl = String::new();
    if !de.tu_lieu.trim().is_empty() {
        tl += &format!("Tư liệu của người dùng, giữ đúng tên riêng và con số:\n{}\n", cat(&de.tu_lieu, 6_000));
    }
    if !t.y.is_empty() {
        tl += "Điều đã tìm được:\n";
        t.y.iter().take(10).for_each(|y| tl += &format!("- {}\n", y.noi));
    }
    if tl.is_empty() {
        tl = "Không có tư liệu: chỉ nói điều ai cũng biết là đúng, đừng đưa con số hay tên riêng.\n".into();
    }
    format!(
        "Viết lời đọc cho video ngắn dài khoảng {} giây, chừng {n} {dv}, bằng {}.\nĐề tài: {}\nGóc kể: {} {}\nCách kể: {}\n{tl}Cách viết:\n- Mỗi dòng một câu ngắn, 5 tới 12 {dv}, tả được bằng hình. Viết khoảng {} dòng.\n- Hai câu đầu nói thẳng điều lạ nhất, có từ chính của đề tài. Không chào hỏi, không giới thiệu video.\n- Nói như kể cho bạn bè, gọi người xem là \"bạn\". Ví von với đồ vật quen thuộc.\n- Mỗi câu thêm một ý mới, không nhắc lại ý cũ, không khen chung chung.\n- Không bịa số liệu. Số viết bằng chữ số, ví dụ 16 tiếng.\n- Câu cuối là một câu hỏi cho người xem.\n- Không đánh số, không gạch đầu dòng, không biểu tượng cảm xúc.\nDòng đầu tiên là tên video, dưới 9 từ. Các dòng sau là lời đọc. Không viết gì khác.",
        de.dai,
        dl::ten_ngu(ngu),
        if de.y.trim().is_empty() { "theo tư liệu bên dưới".into() } else { cat(&de.y, 600) },
        h.ten,
        h.goc,
        dd.map_or("tự do", |d| d.khung),
        (n / 9).max(5),
    )
}
pub fn doc_viet(s: &str) -> Option<KichBan> {
    let mut v = dong(s);
    // câu dẫn kiểu «Dưới đây là lời đọc:» thì bỏ
    if v.len() > 2 && v[0].ends_with(':') {
        v.remove(0);
    }
    if v.len() < 4 {
        return None;
    }
    let ten = v.remove(0);
    let ten = ten.split_once(':').filter(|(a, _)| a.to_lowercase().contains("tên")).map_or(ten.as_str(), |x| x.1);
    let ten = ten.trim().trim_matches(['"', '«', '»', '“', '”']).to_string();
    // dòng nào gộp nhiều câu thì tách ra, mỗi câu một cảnh
    let cau = v
        .iter()
        .flat_map(|l| if l.split_whitespace().count() > 20 { loi_van::tach_cau(l) } else { vec![l.clone()] })
        .collect();
    Some(KichBan { ten, cau })
}

/// Những con số trong câu, trừ số thứ tự và mốc thời gian kiểu «ngày 7», «bước 2»
fn con_so(s: &str) -> Vec<String> {
    let w: Vec<String> = s
        .to_lowercase()
        .split_whitespace()
        .map(|x| x.trim_matches(|c: char| !c.is_alphanumeric()).to_string())
        .collect();
    let moc = [
        "ngày", "tuần", "tháng", "năm", "giờ", "phút", "giây", "bước", "thứ", "lần", "số", "cảnh", "day", "week",
        "month", "year", "hour", "minute", "step", "number",
    ];
    let la = |i: usize| w[i].starts_with(|c: char| c.is_ascii_digit()) && !(i > 0 && moc.contains(&w[i - 1].as_str()));
    (0..w.len()).filter(|i| la(*i)).map(|i| w[i].chars().filter(char::is_ascii_digit).collect()).collect()
}
/// AI nhỏ hay viết dài quá mức và thêm chi tiết không có trong tư liệu. Câu nào đưa ra con số lạ thì bỏ. Còn dài
/// hơn mức đã chọn thì bớt câu ở giữa, câu ít dính tới tư liệu nhất bỏ trước.
pub fn gon(kb: KichBan, dai: usize, dem: impl Fn(&str) -> usize, nguon: &str) -> KichBan {
    const THUONG: &str = " và là có của để cho khi một những các này đó được bạn nó chúng không với như thì mà lại rất nhiều từ đến trong ra vào vậy hay the a an and is are of to in it you that for on with ";
    let chu = |s: &str| -> Vec<String> {
        let l = s.to_lowercase();
        l.split(|c: char| !c.is_alphanumeric())
            .filter(|w| w.chars().count() > 1 && !THUONG.contains(&format!(" {w} ")))
            .map(String::from)
            .collect()
    };
    let (nguon_chu, nguon_so) = (chu(nguon), con_so(nguon));
    let mut cau: Vec<String> = kb.cau.iter().map(|c| cham_cau(c)).collect();
    let la = |c: &String| con_so(c).iter().any(|x| !nguon_so.iter().any(|y| y == x));
    if cau.iter().filter(|c| !la(c)).count() >= 4 {
        cau.retain(|c| !la(c));
    }
    while cau.len() > 5 && cau.iter().map(|c| dem(c)).sum::<usize>() * 5 > dai * 6 {
        let diem = |c: &String| {
            let w = chu(c);
            let trung = w.iter().filter(|x| nguon_chu.contains(x)).count();
            (trung * 100 / w.len().max(1)) as i32 - dem(c) as i32
        };
        let i = (2..cau.len() - 1).min_by_key(|i| diem(&cau[*i])).unwrap_or(2);
        cau.remove(i);
    }
    KichBan { cau, ..kb }
}
/// Sửa dấu cuối câu, để giọng đọc lên xuống cho đúng: quên thì thêm, câu hỏi mà chấm thì đổi thành dấu hỏi
fn cham_cau(c: &str) -> String {
    let c = c.trim();
    let than = c.trim_end_matches('.').trim_end();
    if !than.ends_with(char::is_alphanumeric) {
        return c.into();
    }
    if than.chars().last().is_some_and(|x| ('\u{4e00}'..='\u{9fff}').contains(&x)) {
        return format!("{than}{}", if than.ends_with(['吗', '呢', '么']) { '？' } else { '。' });
    }
    let l = than.to_lowercase();
    let cuoi = l.rsplit(' ').next().unwrap_or("");
    let dau = [
        "bạn có",
        "bạn đã",
        "bạn thấy",
        "bạn nghĩ",
        "có bao giờ",
        "có khi nào",
        "vậy",
        "liệu",
        "tại sao",
        "vì sao",
        "sao",
    ]
    .iter()
    .any(|d| l.starts_with(d));
    let hoi = ["không", "chưa", "nhỉ", "sao", "gì", "à", "hả", "nào", "đâu", "nhiêu", "ai"].contains(&cuoi);
    format!("{than}{}", if hoi && dau && !l.ends_with("hay không") { '?' } else { '.' })
}

// ---------- hình ----------
/// Hình và chữ AI trong máy gợi ý cho một câu
#[derive(Clone, Default, PartialEq, Debug)]
struct GoiY {
    hinh: Vec<String>,
    chu: String,
}
pub fn hinh(ten_video: &str, cau: &[String], ngu: &str) -> String {
    let ds = cau.iter().enumerate().map(|(i, c)| format!("{}. {c}", i + 1)).collect::<Vec<_>>().join("\n");
    let noi = loi::boi_canh::DS.iter().filter(|x| x.0 != "tron").map(|x| x.1).collect::<Vec<_>>().join(", ");
    let ten = dl::ten_ngu(ngu);
    format!(
        "Chọn hình cho từng câu của một video hoạt hình tên là «{ten_video}».\nDòng đầu tiên ghi 2 hoặc 3 nơi câu chuyện diễn ra, chọn trong danh sách: {noi}.\nSau đó mỗi câu một dòng, đúng khuôn: số | 1 tới 3 emoji vẽ đúng thứ câu đó nói | chữ to trên hình, 2 tới 4 từ {ten}, lấy ý chính\nVí dụ:\nNơi: Nhà bếp, Phòng khách\n1 | 🐈🥛 | Mèo gạt ly sữa\n2 | 🌧️🏠 | Mưa dột nhà\nLuật: chỉ chọn emoji của đồ vật, con vật, người, cơ thể, cảnh. Không dùng mũi tên, biển báo, dấu hỏi hay mặt cười. Hai câu liền nhau không dùng cùng một bộ emoji. Không viết gì khác.\nCác câu:\n{ds}"
    )
}
/// Cắt một chuỗi thành từng emoji, giữ nguyên các emoji ghép
fn tach_emoji(s: &str) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    let mut noi = false;
    for c in s.chars() {
        let duoi = matches!(c, '\u{FE0F}' | '\u{200D}' | '\u{20E3}' | '\u{1F3FB}'..='\u{1F3FF}');
        let co = matches!(c, '\u{1F1E6}'..='\u{1F1FF}');
        let nua_co = v
            .last()
            .is_some_and(|x| x.chars().count() == 1 && x.chars().all(|c| matches!(c, '\u{1F1E6}'..='\u{1F1FF}')));
        match v.last_mut() {
            Some(x) if duoi || noi || (co && nua_co) => x.push(c),
            _ if c.is_whitespace() || c.is_ascii() || duoi => {}
            _ => v.push(c.into()),
        }
        noi = c == '\u{200D}';
    }
    v
}
/// Mũi tên, biển báo, dấu hỏi, ô màu: nhìn như nút bấm chứ không phải hình minh hoạ
fn la_dau(e: &str) -> bool {
    let c = e.chars().next().unwrap_or(' ') as u32;
    matches!(c, 0x2190..=0x21FF | 0x25A0..=0x25FF | 0x2600..=0x2604 | 0x2611 | 0x2620..=0x263A | 0x2648..=0x2653 | 0x267B..=0x267F | 0x26A0 | 0x26AA..=0x26AB
        | 0x2705 | 0x2714..=0x2728 | 0x2733..=0x2757 | 0x2795..=0x27BF | 0x2934..=0x2B55 | 0x3030..=0x3299 | 0x1F170..=0x1F251 | 0x1F4A0 | 0x1F4A2 | 0x1F4AE..=0x1F4AF | 0x1F500..=0x1F53D
        | 0x1F6AB | 0x1F6AD..=0x1F6B1 | 0x1F6B3 | 0x1F6B7..=0x1F6BC | 0x1F7E0..=0x1F7EB)
        && !matches!(c, 0x2600..=0x2604 | 0x2744 | 0x1F525 | 0x1F526..=0x1F52E)
}
fn la_mat(e: &str) -> bool {
    matches!(e.chars().next().unwrap_or(' ') as u32, 0x1F600..=0x1F644 | 0x1F910..=0x1F917 | 0x1F920..=0x1F92F | 0x1F970..=0x1F97A | 0x1FAE0..=0x1FAE8)
}
/// Các nơi câu chuyện diễn ra, và gợi ý cho từng câu. Dòng nào không đọc được thì để trống.
fn doc_hinh(s: &str, n: usize) -> (Vec<&'static str>, Vec<GoiY>) {
    let mut v = vec![GoiY::default(); n];
    let mut noi: Vec<&'static str> = vec![];
    for l in s.lines() {
        let p: Vec<&str> = l.split('|').map(str::trim).filter(|x| !x.is_empty()).collect();
        let so = p.first().and_then(|x| x.trim_matches(|c: char| !c.is_ascii_digit()).parse::<usize>().ok());
        if let (Some(so), true) = (so, p.len() >= 2) {
            let Some(o) = so.checked_sub(1).and_then(|i| v.get_mut(i)) else { continue };
            o.hinh = tach_emoji(p[1]).iter().filter(|e| !la_dau(e)).filter_map(|e| loi::hinh::chuan(e)).collect();
            let chu = p.get(2).map_or("", |x| x.trim_matches(['"', '.', '*', ' ']));
            if chu.split_whitespace().count() <= 6 {
                o.chu = chu.into();
            }
        } else if noi.is_empty() && l.contains(':') {
            let ds = l.rsplit(':').next().unwrap_or("").split(',').map(|x| x.trim_matches(['*', '.', ' ']));
            noi = ds.filter_map(|x| mem::khop(x, loi::boi_canh::DS.iter().copied())).take(3).collect();
        }
    }
    (noi, v)
}
/// Chồng gợi ý lên các cảnh app đã tự dựng: lấy hình AI nghĩ ra trước, thiếu thì giữ hình khớp theo từ.
/// Câu nào nói rõ đang ở đâu thì theo câu đó, còn lại đổi nơi sau mỗi bốn cảnh.
pub fn bay(nhap: &[Canh], tra_loi: &str) -> Vec<Value> {
    let (noi, goi_y) = doc_hinh(tra_loi, nhap.len());
    let tra = loi_van::Tra::moi();
    let mut ro: Option<(usize, &'static str)> = None;
    let mot = |(i, (c, g)): (usize, (&Canh, GoiY))| {
        let mut c = c.clone();
        ro = tra.noi(&c.loi).map(|n| (i, n)).or(ro.filter(|r| i - r.0 < 3));
        if let Some(n) = ro.map(|r| r.1).or_else(|| noi.get(i / 4 % noi.len().max(1)).copied()) {
            c.boi_canh = n.into();
        }
        // mặt cười chỉ dùng khi không còn gì khác để vẽ
        let vat: Vec<&String> = g.hinh.iter().filter(|e| !la_mat(e)).collect();
        let chon = if vat.is_empty() && c.hinh.is_empty() { g.hinh.iter().collect() } else { vat };
        let cu = std::mem::take(&mut c.hinh);
        for e in chon {
            if c.hinh.len() < 3 && c.hinh.iter().all(|h| h.e != *e) {
                let co = cu.iter().find(|h| h.e == *e).cloned();
                c.hinh.push(co.unwrap_or_else(|| HinhDat { e: e.clone(), ..Default::default() }));
            }
        }
        for h in cu {
            if c.hinh.len() < 2 && c.hinh.iter().all(|m| m.e != h.e) {
                c.hinh.push(h);
            }
        }
        let dai = c.loi.split_whitespace().count() > 6;
        if !g.chu.is_empty() && c.bo_cuc != "so_lon" && (dai || !c.chu.is_empty()) {
            c.chu = loi_van::hoa_dau(&g.chu);
        }
        if c.bo_cuc == "chu_lon" && !c.hinh.is_empty() {
            c.bo_cuc = if c.hinh.len() > 1 { "nhieu_hinh" } else { "vat_the" }.into();
        }
        serde_json::to_value(c).unwrap_or_default()
    };
    nhap.iter().zip(goi_y).enumerate().map(mot).collect()
}

// ---------- dịch ----------
/// Các mẩu chữ cần dịch, mỗi mẩu một dòng có đánh số
pub fn dich(ds: &[String], tu: &str, sang: &str) -> String {
    let d = ds
        .iter()
        .enumerate()
        .map(|(i, c)| format!("{} | {}", i + 1, c.replace(['\n', '|'], " ")))
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "Dịch từng dòng từ {} sang {}, tự nhiên như người bản xứ nói, dài gần bằng câu gốc. Giữ nguyên số ở đầu dòng, đúng khuôn «số | câu đã dịch», đủ {} dòng, không viết gì khác.\n{d}",
        dl::ten_ngu(tu),
        dl::ten_ngu(sang),
        ds.len()
    )
}
pub fn doc_dich(s: &str, n: usize) -> Option<Vec<String>> {
    let mut v = vec![String::new(); n];
    for l in s.lines() {
        let Some((so, chu)) = l.split_once('|') else { continue };
        if let Some(o) = so.trim().parse::<usize>().ok().and_then(|i| v.get_mut(i.wrapping_sub(1))) {
            *o = chu.trim().to_string();
        }
    }
    v.iter().all(|x| !x.is_empty()).then_some(v)
}

// ---------- trợ lý ----------
/// Người dùng đang nhờ việc gì. App tự đoán theo từ trong câu, vì AI nhỏ hay lẫn giữa hỏi chuyện và nhờ sửa video.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Viec {
    /// Hỏi chuyện, xin ý kiến, dịch
    Noi,
    /// Hỏi về video đang mở mà không nhờ sửa
    Xem,
    Sua,
    NhanVat,
    Ve,
}
pub fn viec_gi(s: &str) -> Viec {
    let l = format!(
        " {} ",
        s.to_lowercase().replace(|c: char| !c.is_alphanumeric(), " ").split_whitespace().collect::<Vec<_>>().join(" ")
    );
    let co = |ds: &str| ds.split(',').any(|k| l.contains(&format!(" {} ", k.trim())));
    let dau = |ds: &str| ds.split(',').any(|k| l.starts_with(&format!(" {} ", k.trim())));
    if co("nhân vật, nhan vat") && co("tạo, vẽ, thêm, làm, thiết kế, nghĩ, tao, them, lam, ve") {
        Viec::NhanVat
    } else if co("vẽ, ảnh bìa, anh bia, thumbnail, ve hinh, ve con, ve cai, ve mot") {
        Viec::Ve
    } else if co("ý tưởng, y tuong") || dau("dịch, dich") {
        Viec::Noi
    } else if co("tiêu đề, mô tả, caption, hashtag, tóm tắt, nhận xét, góp ý, đánh giá, tieu de, mo ta, tom tat")
    {
        Viec::Xem
    } else if co("cảnh, nhạc, kiểu, video, clip, phim, lời, chữ, giọng, phụ đề, kịch bản, canh, nhac, kieu, loi, giong")
        || dau("đổi, sửa, thêm, bỏ, xoá, xóa, thay, tắt, viết lại, làm lại, doi, sua, them, bo, xoa, tat")
    {
        Viec::Sua
    } else {
        Viec::Noi
    }
}
/// Lời dặn cho trợ lý. Nhờ việc về video đang mở thì kèm lời từng cảnh.
pub fn tro_ly(da: &DuAn, xem: usize, nhac: &[(String, String)], viec: Viec) -> String {
    let vai = "Bạn là trợ lý trong một app làm video, chạy ngay trên máy của người dùng. Trả lời bằng tiếng Việt thường ngày, ngắn, vào thẳng việc, không dùng biểu tượng cảm xúc. Không chắc thì nói là không chắc, không bịa số liệu.";
    if viec == Viec::Noi {
        return vai.into();
    }
    let mut canh = String::new();
    for (i, c) in da.canh.iter().enumerate() {
        canh += &format!("{}. {}\n", i + 1, c.loi);
        if canh.chars().count() > 5_000 {
            canh += "…\n";
            break;
        }
    }
    let lenh = if viec == Viec::Sua {
        format!(
            "\nNgười dùng nhờ sửa video thì trả lời bằng dòng lệnh, mỗi lệnh một dòng, đúng khuôn như các ví dụ này:\n#loi | 3 | Câu mới. (thay lời đọc của cảnh 3 bằng câu mới)\n#chu | 3 | Chữ mới (thay chữ to trên hình của cảnh 3)\n#them | 3 | Câu mới. (thêm một cảnh ngay sau cảnh 3)\n#bo | 3 (bỏ cảnh 3)\n#nhac | Vui (đổi nhạc nền; ghi tắt để tắt nhạc)\n#kieu | Bút chì (đổi kiểu hình)\n#video | đề tài (làm một video mới về đề tài đó)\nHỏi chuyện hoặc xin ý kiến thì trả lời bình thường, không ghi lệnh.\nNhạc có: {}.\nKiểu hình có: {}.",
            nhac.iter().map(|n| n.1.as_str()).collect::<Vec<_>>().join(", "),
            kieu::KIEU.iter().map(|k| k.ten).collect::<Vec<_>>().join(", ")
        )
    } else {
        String::new()
    };
    format!(
        "{vai}{lenh}\nVideo đang mở tên là «{}», người dùng đang xem cảnh {}. Lời từng cảnh:\n{canh}",
        da.ten,
        xem + 1
    )
}
/// Dòng này có phải lệnh không; AI đôi khi quên dấu # ở đầu
fn la_lenh(l: &str) -> Option<(&str, Vec<&str>)> {
    let t = l.trim().trim_start_matches(['#', '-', '*', '`']).trim();
    let mut p = t.split('|').map(|x| x.trim().trim_matches('`'));
    let ten = p.next().filter(|x| ["loi", "chu", "them", "bo", "nhac", "kieu", "video"].contains(x))?;
    let p: Vec<&str> = p.filter(|x| !x.is_empty()).collect();
    (!p.is_empty()).then_some((ten, p))
}
/// Phần chữ để người dùng đọc, bỏ các dòng lệnh
pub fn bo_lenh(s: &str) -> String {
    s.lines()
        .filter(|l| la_lenh(l).is_none() && !l.trim().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .into()
}
/// Đổi các dòng lệnh về cùng dạng lệnh của AI trên mạng. `hoi` là câu người dùng vừa nói: họ nêu số cảnh nào
/// thì chỉ được đụng vào cảnh đó, vì AI nhỏ có lúc ghi nhầm số.
pub fn doc_lenh(s: &str, hoi: &str, xem: usize, n: usize) -> Vec<Value> {
    let neu: Vec<usize> = hoi.split(|c: char| !c.is_ascii_digit()).filter_map(|x| x.parse().ok()).collect();
    let canh =
        |x: &str| x.trim_matches(|c: char| !c.is_ascii_digit()).parse::<usize>().ok().filter(|k| (1..=n).contains(k));
    let hop = |k: &usize| neu.is_empty() || neu.contains(k);
    let mot = |(ten, p): (&str, Vec<&str>)| -> Option<Value> {
        let sau = |i: usize| p.get(i).map(|x| x.split(" (").next().unwrap_or(x).trim_matches(['"', '«', '»']).trim());
        Some(match ten {
            "loi" | "chu" => json!({ "viec": "sua_canh", "canh": canh(p[0]).filter(hop)?, "doi": { ten: sau(1)? } }),
            "them" => {
                let mut c = loi_van::dung_cau(&[sau(1)?.to_string()], &loi_van::Tra::moi()).pop()?;
                c.bo_cuc = if c.hinh.len() > 1 { "nhieu_hinh" } else { "nhan_vat" }.into();
                json!({ "viec": "them_canh", "sau": canh(p[0]).unwrap_or(xem + 1), "canh": c })
            }
            // bỏ cảnh thì phải chắc: đúng số người dùng nói, hoặc cảnh đang xem, đầu, cuối
            "bo" => {
                let k = canh(p[0])?;
                (if neu.is_empty() { [1, n, xem + 1].contains(&k) } else { neu.contains(&k) })
                    .then(|| json!({ "viec": "xoa_canh", "canh": k }))?
            }
            "nhac" if loi::chu::bo_dau(p[0]).to_lowercase().starts_with("tat") => {
                json!({ "viec": "doi_video", "nhac": "" })
            }
            "nhac" | "kieu" => json!({ "viec": "doi_video", ten: sau(0)? }),
            // chỉ làm video mới khi người dùng nói rõ là làm video
            _ => {
                let l = loi::chu::bo_dau(hoi).to_lowercase();
                let muon = ["lam", "tao", "dung", "viet"].iter().any(|k| l.contains(k))
                    && ["video", "clip", "phim"].iter().any(|k| l.contains(k));
                muon.then(|| sau(0)).flatten().map(|y| json!({ "viec": "lam_video", "y": y }))?
            }
        })
    };
    s.lines().filter_map(la_lenh).filter_map(mot).take(12).collect()
}

// ---------- nhân vật ----------
pub fn nhan_vat(ta: &str) -> String {
    let ds = |v: &[(&str, &str)]| v.iter().map(|x| x.1).collect::<Vec<_>>().join(", ");
    format!(
        "Thiết kế một nhân vật hoạt hình theo yêu cầu: {}\nChọn trong các danh sách sau rồi trả lời đúng một dòng theo khuôn:\ntên ngắn | tóc | màu tóc | mũ | kính | áo | màu áo | tả một câu\nTóc: {}\nMũ: {}\nKính: {}\nÁo: {}\nMàu ghi dạng #rrggbb, chọn màu hợp với nhân vật.\nVí dụ: Cô Ba | Búi | #2b1d17 | Nón lá | Không kính | Áo yếm | #c0392b | Cô bán phở vui tính, nói to\nKhông viết gì khác.",
        if ta.trim().is_empty() { "tuỳ bạn nghĩ, miễn dễ thương".into() } else { cat(ta, 500) },
        ds(nguoi::TEN_TOC),
        ds(nguoi::TEN_MU),
        ds(nguoi::TEN_KINH),
        ds(nguoi::TEN_AO)
    )
}
pub fn doc_nhan_vat(s: &str) -> Option<NhanVat> {
    let l = s.lines().find(|l| l.matches('|').count() >= 5)?;
    let p: Vec<&str> = l.split('|').map(|x| x.trim().trim_matches(['*', '`', '"'])).collect();
    let o = |i: usize| p.get(i).copied().unwrap_or_default().to_string();
    let mau = |i: usize| Some(o(i)).filter(|m| m.len() == 7 && m.starts_with('#')).unwrap_or_default();
    Some(NhanVat {
        ten: o(0),
        toc: o(1),
        mau_toc: mau(2),
        mu: o(3),
        kinh: o(4),
        kieu_ao: o(5),
        ao: Some(mau(6)).filter(|m| !m.is_empty()).unwrap_or("#3f7fd0".into()),
        ta: o(7),
        ..Default::default()
    })
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn doc_tung_dong() {
        let kb = doc_viet("**Tên video:** Vì sao mèo gạt đồ\n\n1. Mèo nhìn bạn rồi gạt ly.\n2. Nó không ghét bạn.\n- Chân nó rất nhạy.\nBạn thấy sao?").unwrap();
        assert_eq!(
            (kb.ten.as_str(), kb.cau.len(), kb.cau[0].as_str()),
            ("Vì sao mèo gạt đồ", 4, "Mèo nhìn bạn rồi gạt ly.")
        );
        assert!(doc_viet("Xin lỗi, mình không viết được.").is_none());
        let cau = [
            "Bạn có thấy mèo gạt đồ không",
            "Chân mèo rất nhạy.",
            "Mèo có 900 giác quan.",
            "Ngày 7 mèo vẫn gạt.",
            "Giống như ta bấm chuông cho vui thôi mà.",
            "Mèo ngủ 16 tiếng mỗi ngày.",
            "Bạn thấy sao",
        ];
        let kb = KichBan { ten: "a".into(), cau: cau.map(String::from).to_vec() };
        let dem = |c: &str| c.split_whitespace().count();
        let g = gon(kb.clone(), 100, dem, "Chân mèo rất nhạy. Mèo ngủ 12 đến 16 tiếng mỗi ngày.").cau;
        assert_eq!((g.len(), g[0].as_str(), g[5].as_str()), (6, "Bạn có thấy mèo gạt đồ không?", "Bạn thấy sao?"));
        for (c, dung) in [
            ("Bạn có biết không.", "Bạn có biết không?"),
            ("Nó xem đó có phải mồi hay không.", "Nó xem đó có phải mồi hay không."),
            ("Mèo ngủ", "Mèo ngủ."),
            ("Hay quá!", "Hay quá!"),
        ] {
            assert_eq!(cham_cau(c), dung);
        }
        assert!(!g.iter().any(|c| c.contains("900")) && g.iter().any(|c| c.contains("Ngày 7")));
        let g = gon(kb, 20, dem, "Chân mèo rất nhạy. Mèo ngủ 12 đến 16 tiếng mỗi ngày.").cau;
        assert_eq!((g.len(), g[3].as_str()), (5, "Mèo ngủ 16 tiếng mỗi ngày."));
        let ng = [("Mèo".to_string(), "https://vi.wikipedia.org/wiki/Mèo".to_string())];
        let t = doc_tim("Đây là các điều:\n- Mèo nhà ngủ 12 tới 16 tiếng mỗi ngày. [1]\n- Đệm chân mèo có rất nhiều dây thần kinh [7]", &ng).unwrap();
        assert_eq!((t.y.len(), t.y[0].ten_nguon.as_str(), t.y[1].nguon.as_str()), (2, "Mèo", ""));
        for (de, ma) in [
            ("Vì sao mèo hay gạt đồ xuống đất?", Some("giai_thich")),
            ("Nếu bạn chỉ uống cà phê 30 ngày thì sao", Some("gia_dinh")),
            ("iPhone vs Android, cái nào hơn?", Some("so_sanh")),
            ("5 sự thật về bạch tuộc", Some("danh_sach")),
            ("Bánh mì Việt Nam", None),
        ] {
            assert_eq!(doan_cach_ke(de), ma, "{de}");
        }
        let y = doc_y("gia_dinh | «Cà phê 30 ngày» | Theo từng tuần", &De::default()).unwrap();
        assert_eq!(
            (y.dinh_dang.as_str(), y.huong[0].ten.as_str(), y.huong[0].goc.as_str()),
            ("gia_dinh", "Cà phê 30 ngày", "Theo từng tuần")
        );
    }
    #[test]
    fn emoji() {
        assert_eq!(tach_emoji("🐈👁️🥛"), ["🐈", "👁️", "🥛"]);
        assert_eq!(tach_emoji("🏃‍♀️ 💨 🇻🇳👍🏽"), ["🏃‍♀️", "💨", "🇻🇳", "👍🏽"]);
        assert!(tach_emoji("mèo ☕").contains(&"☕".to_string()));
        assert!(doc_dich("1 | Hello\n2 | World", 2).is_some() && doc_dich("1 | Hello", 2).is_none());
        let (noi, g) = doc_hinh(
            "Dưới đây là gợi ý:\n\n**Nơi:** Phòng khách, Nhà bếp, Đâu đó\n1 | 🐈⬇️ | Mèo gạt ly\n3 | | Hết",
            3,
        );
        assert_eq!(
            (noi, g[0].chu.as_str(), g[1] == GoiY::default(), g[2].chu.as_str()),
            (vec!["phong_khach", "bep"], "Mèo gạt ly", true, "")
        );
        for (e, dau) in [
            ("⬇️", true),
            ("⚠️", true),
            ("❓", true),
            ("🔄", true),
            ("💥", false),
            ("☀️", false),
            ("🔥", false),
            ("🐈", false),
            ("❄️", false),
            ("⚡", false),
            ("☕", false),
        ] {
            assert_eq!(la_dau(e), dau, "{e}");
        }
        assert!(la_mat("😨") && !la_mat("🙏") && !la_mat("🐈"));
    }
    #[test]
    fn lenh() {
        let s =
            "Mình đổi rồi nhé.\n#loi | 2 | Nó đang thử xem đồ rơi. (thay lời)\nkieu | Truyện tranh\n#nhac | tắt nhạc";
        assert_eq!(bo_lenh(s), "Mình đổi rồi nhé.");
        let l = doc_lenh(s, "sửa lời cảnh 2, đổi kiểu, tắt nhạc", 0, 4);
        assert_eq!(
            (l.len(), l[0]["doi"]["loi"].as_str(), l[2]["nhac"].as_str()),
            (3, Some("Nó đang thử xem đồ rơi."), Some(""))
        );
        // nói bỏ cảnh 3 mà AI ghi nhầm số thì không làm
        assert!(doc_lenh("#bo | 1 | Mèo nhìn bạn", "bỏ cảnh 3 đi", 1, 4).is_empty());
        assert_eq!(doc_lenh("#bo | 3", "bỏ cảnh 3 đi", 1, 4)[0]["canh"], 3);
        assert_eq!(doc_lenh("#them | 3 | Mèo con nghịch cuộn len.", "thêm cảnh sau cảnh 3", 1, 4)[0]["sau"], 3);
        assert!(doc_lenh("#video | Trời xanh", "Vì sao trời màu xanh?", 0, 4).is_empty());
        assert_eq!(doc_lenh("#video | Trời xanh", "làm video về trời xanh đi", 0, 4).len(), 1);
        for (cau, viec) in [
            ("Vì sao trời màu xanh?", Viec::Noi),
            ("bỏ cảnh 3 đi", Viec::Sua),
            ("đổi nhạc sang buồn đi", Viec::Sua),
            ("Đổi cảnh đang xem cho vui hơn", Viec::Sua),
            ("vẽ con trâu đội nón lá", Viec::Ve),
            ("Làm ảnh bìa cho video này", Viec::Ve),
            ("tạo nhân vật ông Tư bán hủ tiếu", Viec::NhanVat),
            ("dịch câu này sang tiếng Anh: Mèo thích hộp", Viec::Noi),
            ("Viết tiêu đề và mô tả để đăng", Viec::Xem),
            ("Nghĩ 5 ý tưởng video về ẩm thực", Viec::Noi),
            ("làm video về bạch tuộc đi", Viec::Sua),
        ] {
            assert_eq!(viec_gi(cau), viec, "{cau}");
        }
        let n = doc_nhan_vat("Cô Ba | Búi | #2b1d17 | Nón lá | Không kính | Áo yếm | đỏ | Cô bán phở").unwrap();
        assert_eq!((n.ten.as_str(), n.mau_toc.as_str(), n.ao.as_str()), ("Cô Ba", "#2b1d17", "#3f7fd0"));
    }
}
