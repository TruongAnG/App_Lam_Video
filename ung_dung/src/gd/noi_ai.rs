//! Cửa sổ "AI của app": con miễn phí app tự tìm được, AI chạy trong máy, khoá riêng của người dùng.
use super::{chung::*, kho};
use crate::{
    ai::{self, Noi, ViecMay},
    may::m,
    nen::spawn_local,
    viet::diem_viet,
};
use eframe::egui::{accesskit::Role, text::LayoutJob, vec2, Id, Label, Pos2, Sense, Stroke, Ui, WidgetInfo};
use std::collections::HashMap;

struct Hang {
    ma: &'static str,
    ten: &'static str,
    tua: &'static str,
    link: &'static str,
    trang: &'static str,
    buoc: &'static str,
}
const HANG: [Hang; 5] = [
    Hang {
        ma: "fpt",
        ten: "FPT",
        tua: "FPT: GLM-5.4 và Qwen4",
        link: "https://neo.fpt.ai",
        trang: "trang AI Factory của FPT",
        buoc: "Đăng nhập, bấm API Keys, tạo khoá rồi chép. Có hai khoá thì dán lần lượt từng khoá.",
    },
    Hang {
        ma: "gemini",
        ten: "Gemini",
        tua: "Gemini của Google",
        link: "https://aistudio.google.com/apikey",
        trang: "trang lấy khoá của Google",
        buoc: "Đăng nhập bằng tài khoản Google, bấm Create API key (Tạo khoá API), rồi chép khoá.",
    },
    Hang {
        ma: "openrouter",
        ten: "OpenRouter",
        tua: "OpenRouter",
        link: "https://openrouter.ai/settings/keys",
        trang: "trang lấy khoá của OpenRouter",
        buoc: "Đăng nhập, bấm Create API Key, đặt tên gì cũng được, rồi chép khoá. Không cần nạp tiền.",
    },
    Hang {
        ma: "zai",
        ten: "Z.ai",
        tua: "Z.ai: GLM bản nhỏ",
        link: "https://z.ai/manage-apikey/apikey-list",
        trang: "trang lấy khoá của Z.ai",
        buoc: "Đăng nhập, tạo khoá mới rồi chép. Không cần nạp tiền.",
    },
    Hang {
        ma: "groq",
        ten: "Groq",
        tua: "Groq",
        link: "https://console.groq.com/keys",
        trang: "trang lấy khoá của Groq",
        buoc: "Đăng nhập, bấm Create API Key, đặt tên gì cũng được, rồi chép khoá.",
    },
];
fn ten_hang(ma: &str) -> &'static str {
    HANG.iter().find(|h| h.ma == ma).map_or("AI", |h| h.ten)
}
/// Khoá đang gõ dở của từng nơi; mất đi khi đóng cửa sổ
#[derive(Default)]
pub struct NhoAi {
    khoa: HashMap<&'static str, String>,
    doi: Option<&'static str>,
}
thread_local! {
    /// nơi đang thử khoá, và lời báo hỏng của từng nơi
    static THU: std::cell::RefCell<(Option<&'static str>, HashMap<&'static str, String>)> = Default::default();
}

fn viec(f: impl std::future::Future<Output = Result<(), String>> + 'static) {
    spawn_local(async move {
        if let Err(e) = f.await {
            m().loi(e);
        }
    });
}
/// Số GB kiểu Việt: 2,6
fn gb(v: f64) -> String {
    so_viet(v / 1e9, 1)
}

pub fn ve(ui: &mut Ui, c: &mut NhoAi) {
    let n = kho().noi.xem();
    lam_gi(ui, &n);
    if let Some(h) = &n.khoa_hong {
        let ten = ten_hang(h);
        chu_loi(ui, format!("Khoá {ten} của bạn không còn dùng được. Dán khoá mới ở dưới, hoặc bỏ nối."));
    }
    dung_truoc(ui, &n);
    cach(ui, 26.0);
    mien_phi(ui, &n);
    cach(ui, 26.0);
    trong_may(ui, &n);
    cach(ui, 26.0);
    let mo = n.gemini || n.groq || n.openrouter || n.zai || n.fpt > 0;
    gap(ui, "khoa", "Dùng khoá của riêng bạn", "không bắt buộc", mo, |ui| {
        phu(
            ui,
            "Có khoá riêng thì có thêm AI mạnh và nhiều lượt hơn mỗi ngày. Các nơi dưới đây đều có AI dùng miễn phí. Khoá chỉ nằm trên máy này.",
        );
        for h in &HANG {
            cach(ui, 20.0);
            ui.push_id(h.ma, |ui| mot_hang(ui, h, &n, c));
        }
    });
    cach(ui, 18.0);
    phu(
        ui,
        "AI miễn phí trên mạng có nơi lưu lại nội dung bạn gửi để cải thiện sản phẩm của họ, nên đừng đưa chuyện riêng tư vào. Cần kín thì chọn chỉ dùng AI trong máy.",
    );
}
/// Con nào đang làm việc gì
fn lam_gi(ui: &mut Ui, n: &Noi) {
    let k = mau(ui).muc;
    let mut j = LayoutJob::default();
    let mut v = |t: &str, d: Dam| j.append(t, 0.0, dang_chu(16.0, d, k));
    let phu_ = n.mien_phi.ds.iter().find(|c| c.dat && !c.nghi).map(|c| c.ten.as_str());
    match phu_ {
        _ if n.dang.is_empty() => v(
            "AI lo phần tìm tư liệu, viết kịch bản, chọn hình và trả lời câu hỏi. Lúc này app chưa có con nào để dùng.",
            Dam::Thuong,
        ),
        // Gemini miễn phí ít lượt mỗi ngày, nên app để dành nó cho việc khó
        Some(p) if n.dang == "Gemini" && n.dung_truoc.is_empty() => {
            v("Gemini", Dam::Vua);
            v(" viết kịch bản và xem lại bản cuối, ", Dam::Thuong);
            v(p, Dam::Vua);
            v(" làm phần còn lại.", Dam::Thuong);
        }
        _ => {
            v("Đang dùng ", Dam::Thuong);
            v(&n.dang, Dam::Vua);
            v(".", Dam::Thuong);
        }
    }
    ui.add(Label::new(j).wrap());
}
/// Chọn con được gọi trước. Bình thường cứ để app tự chọn.
fn dung_truoc(ui: &mut Ui, n: &Noi) {
    let mut v: Vec<(String, String)> = vec![(String::new(), "App tự chọn".into())];
    if n.gemini {
        v.push(("gemini".into(), "Gemini (khoá của bạn)".into()));
    }
    v.extend(n.mien_phi.ds.iter().filter(|c| c.dat).map(|c| (c.ma.clone(), format!("{} ({})", c.ten, c.noi))));
    if n.groq {
        v.push(("groq".into(), "Groq (khoá của bạn)".into()));
    }
    // con đã chọn mà lần tìm này không thấy thì vẫn để đó cho người dùng biết
    if !v.iter().any(|x| x.0 == n.dung_truoc) {
        let ten = n.dung_truoc.rsplit('/').next().unwrap_or("");
        v.push((n.dung_truoc.clone(), format!("{ten} (đang không gọi được)")));
    }
    if v.len() < 3 {
        return;
    }
    cach(ui, 16.0);
    if let Some(c) = chon(ui, "Ưu tiên dùng", &v, &n.dung_truoc) {
        viec(ai::dung_truoc(c));
    }
}

/// Các AI miễn phí app tự tìm được
fn mien_phi(ui: &mut Ui, n: &Noi) {
    let (k, f) = (mau(ui), &n.mien_phi);
    tua(ui, "AI miễn phí tìm được", 17.0);
    phu(
        ui,
        "Lúc mở lên, app tự đi tìm các AI đang cho dùng miễn phí. Mỗi con viết thử một kịch bản rồi chấm chéo cho nhau. Con điểm cao được dùng trước, hết lượt thì app tự đổi sang con kế.",
    );
    if f.dang {
        let t = match () {
            _ if f.tong == 0 => "Đang xem ai cho dùng miễn phí…".to_string(),
            _ if f.cham => "Các AI đang chấm bài cho nhau…".into(),
            _ => format!("Đang cho viết thử, xong {} trên {}", f.da, f.tong),
        };
        dang_lam(ui, t);
    }
    let ds: Vec<_> = f.ds.iter().filter(|c| c.dat).collect();
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (i, c) in ds.iter().enumerate() {
            let mau_ = if c.nghi { k.mo } else { k.muc };
            let phai = match () {
                _ if c.nghi => "đang hết lượt".to_string(),
                _ if c.chua_thu => "đang đông khách".into(),
                _ if c.diem > 0.0 => format!("{}, {} giây", diem_viet(c.diem), so_viet(c.giay.max(1.0), 0)),
                _ => "chưa chấm điểm".into(),
            };
            let (r, re) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
            re.widget_info(|| WidgetInfo::labeled(Role::ListItem, true, format!("{}, {}, {phai}", c.ten, c.noi)));
            if i > 0 {
                ui.painter().hline(r.x_range(), r.top(), Stroke::new(1.0, k.ke2));
            }
            let g = be_chu(ui, &phai, 15.0, Dam::Thuong, k.mo, 200.0, 1);
            let x = r.right() - g.size().x;
            ui.painter().galley(Pos2::new(x, r.center().y - g.size().y / 2.0), g, k.mo);
            let mut j = job(c.ten.as_str(), 16.0, Dam::Vua, mau_);
            j.append(&c.noi, 10.0, dang_chu(15.0, Dam::Thuong, k.mo));
            j.wrap.max_width = x - r.left() - 12.0;
            j.wrap.max_rows = 1;
            j.wrap.break_anywhere = true;
            let g = ui.painter().layout_job(j);
            ui.painter().galley(Pos2::new(r.left(), r.center().y - g.size().y / 2.0), g, mau_);
        }
    });
    if !f.dang && ds.is_empty() {
        phu(ui, "Chưa tìm được con nào. Xem lại mạng rồi bấm tìm lại.");
    }
    cach(ui, 12.0);
    if nut(ui, !f.dang, Nut::moi("Tìm lại").voi("xoay").nho()) {
        viec(ai::tim_ai());
    }
}

/// AI chạy trong máy: tải về, dùng riêng, xoá đi
fn trong_may(ui: &mut Ui, n: &Noi) {
    let k = &n.trong_may;
    tua(ui, "AI trong máy", 17.0);
    phu(
        ui,
        "Chạy ngay trên máy bạn: hỏi bao nhiêu cũng được, không cần mạng, không gửi gì đi đâu. Nó viết chậm và đơn giản hơn AI trên mạng, nên app chỉ gọi khi AI trên mạng hết lượt.",
    );
    match k.tt.as_str() {
        "tai" => {
            tien(ui, k.da / k.tong.max(1.0));
            let con = (k.tong - k.da) / k.toc.max(1.0);
            let het = match () {
                _ if k.toc < 1e4 => String::new(),
                _ if con < 90.0 => ", còn chừng một phút".into(),
                _ => format!(", còn chừng {:.0} phút", con / 60.0),
            };
            chu(ui, format!("Đã tải {} trên {} GB{het}", gb(k.da), gb(k.tong)));
            phu(ui, "Cứ làm việc khác trong app. Tải xong là dùng được ngay.");
            if ui.add(Nut::moi("Dừng tải").nho()).clicked() {
                viec(ai::ai_trong_may(ViecMay::Dung));
            }
        }
        "kiem" => dang_lam(ui, "Đang kiểm tra tệp vừa tải…"),
        "co" => {
            da_xong(ui, "Đã có trong máy", 16.0);
            if let Some(v) = tick(ui, "Chỉ dùng AI trong máy, không gửi gì ra ngoài", n.chi_may) {
                viec(ai::chi_may(v));
            }
            if ui.add(Nut::moi("Xoá khỏi máy").nho()).clicked() {
                viec(ai::ai_trong_may(ViecMay::Xoa));
            }
        }
        _ => {
            // máy này chạy nổi không
            if k.duoc {
                let ram = k.ram.round();
                let y = match () {
                    _ if ram < 6.0 => "RAM hơi ít, lúc AI viết máy sẽ ì",
                    _ if k.nhan < 4 => "chạy được, viết hơi chậm",
                    _ => "chạy tốt",
                };
                phu(ui, format!("Máy này có {ram:.0} GB RAM, {} nhân: {y}.", k.nhan));
            } else {
                phu(ui, "Bộ xử lý của máy này đời cũ quá nên AI trong máy không chạy được.");
            }
            if !k.loi.is_empty() {
                chu_loi(ui, k.loi.as_str());
            }
            cach(ui, 12.0);
            let ten = if k.da > 0.0 {
                format!("Tải tiếp, đã có {} trên {} GB", gb(k.da), gb(k.tong))
            } else {
                format!("Tải về máy, {} GB", gb(k.tong))
            };
            if nut(ui, k.duoc, Nut::moi(ten).voi("tai_ve")) {
                viec(ai::ai_trong_may(ViecMay::Tai));
            }
        }
    }
}

fn mot_hang(ui: &mut Ui, h: &'static Hang, n: &Noi, c: &mut NhoAi) {
    let dang_dung = |m: &str| if m.is_empty() { String::new() } else { format!("đang dùng {m}") };
    let (co, ghi) = match h.ma {
        "fpt" => (n.fpt > 0, if n.fpt > 1 { format!("{} khoá", n.fpt) } else { String::new() }),
        "gemini" => (n.gemini, dang_dung(&n.mau_gemini)),
        "openrouter" => (n.openrouter, String::new()),
        "zai" => (n.zai, String::new()),
        _ => (n.groq, dang_dung(&n.mau_groq)),
    };
    dam(ui, h.tua);
    if h.ma == "fpt" {
        phu(
            ui,
            "FPT đang cho dùng miễn phí hai con này theo đợt. App chỉ gọi đúng hai con đó. Hết đợt thì bấm bỏ nối, vì lúc đó FPT sẽ trừ vào số dư của bạn.",
        );
    }
    let (thu, loi) = THU.with(|t| {
        let t = t.borrow();
        (t.0 == Some(h.ma), t.1.get(h.ma).cloned())
    });
    if co {
        da_xong(ui, &if ghi.is_empty() { "Đã nối".to_string() } else { format!("Đã nối, {ghi}") }, 16.0);
        hang(ui, |ui| {
            let ten = if h.ma == "fpt" { "Thêm khoá nữa" } else { "Đổi khoá khác" };
            if ui.add(Nut::moi(ten).nho()).clicked() {
                c.doi = if c.doi == Some(h.ma) { None } else { Some(h.ma) };
            }
            if nut(ui, !thu, Nut::moi("Bỏ nối").nho()) {
                noi(h, String::new());
            }
        });
    }
    if !co || c.doi == Some(h.ma) {
        let t = c.khoa.entry(h.ma).or_default();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let k = mau(ui).muc;
            ui.label(job("1. Mở ", 16.0, Dam::Thuong, k));
            lien_ket(ui, h.trang, h.link);
            ui.label(job(".", 16.0, Dam::Thuong, k));
        });
        chu(ui, format!("2. {}", h.buoc));
        chu(ui, "3. Dán khoá vào đây:");
        let mut gui = false;
        ui.horizontal(|ui| {
            let w = ui.available_width() - 118.0;
            let nhan = format!("Khoá {}", h.ten);
            let o = OChu::moi(&nhan).goi_y(&nhan).kin().rong(w).ve(ui, Id::unique(("khoa", h.ma)), t);
            gui |= o.enter;
            let co = !thu && !t.trim().is_empty();
            gui |= nut(ui, co, Nut::moi(if thu { "Đang thử…" } else { "Nối" }).chinh().rong(110.0));
            gui &= co;
        });
        if gui {
            noi(h, t.trim().to_string());
        }
    }
    if let Some(e) = loi {
        chu_loi(ui, e);
    }
    // nối xong thì dọn khoá vừa gõ khỏi màn hình
    if co && c.khoa.get(h.ma).is_some_and(|t| !t.is_empty()) && XONG.with(|x| x.take() == Some(h.ma)) {
        c.khoa.remove(h.ma);
        c.doi = None;
    }
}
thread_local! { static XONG: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) }; }
/// Thử khoá rồi cất; khoá rỗng là bỏ nối
fn noi(h: &'static Hang, khoa: String) {
    if THU.with(|t| t.borrow().0.is_some()) {
        return;
    }
    THU.with(|t| {
        let mut t = t.borrow_mut();
        t.0 = Some(h.ma);
        t.1.remove(h.ma);
    });
    spawn_local(async move {
        let bo = khoa.is_empty();
        let r = ai::noi_khoa(h.ma, khoa).await;
        THU.with(|t| t.borrow_mut().0 = None);
        match r {
            Ok(()) => {
                XONG.set(Some(h.ma));
                m().bao(format!("{} {}", if bo { "Đã bỏ nối" } else { "Đã nối" }, h.ten))
            }
            Err(e) => {
                THU.with(|t| t.borrow_mut().1.insert(h.ma, e));
                crate::nen::ve_lai();
            }
        }
    })
}
