//! Bản tải về: cửa sổ chọn AI (tự tìm con miễn phí, AI trong máy, khoá riêng), và lời nhắc ở những chỗ cần AI.
use super::chung::*;
use crate::{
    ai::{self, CoAi, Noi},
    js::*,
    may::{m, Hop},
};
use leptos::prelude::*;
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::spawn_local;

/// Link ra ngoài mở bằng trình duyệt quen dùng, vì cửa sổ app chưa đăng nhập ở đâu cả
pub fn link_ngoai() {
    let f = Closure::<dyn FnMut(web_sys::Event)>::new(move |e: web_sys::Event| {
        if !ai::ban_tai_ve() {
            return;
        }
        let o = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok());
        let Some(a) = o.and_then(|t| t.closest("a[target=_blank]").ok().flatten()) else { return };
        if let Some(l) = a.get_attribute("href").filter(|l| l.starts_with("https://")) {
            e.prevent_default();
            spawn_local(async move { ai::mo_link(&l).await });
        }
    });
    let _ = giay().add_event_listener_with_callback("click", f.as_ref().unchecked_ref());
    f.forget();
}

/// Nút ở thanh đầu: ghi tên AI sẽ làm việc tiếp theo
#[component]
pub fn NutAi() -> impl IntoView {
    let s = m().s;
    let ten = |n: &Noi| match n.dang.as_str() {
        "" if n.mien_phi.dang => "Đang tìm AI…".to_string(),
        "" => "Chưa có AI".into(),
        t => t.into(),
    };
    view! { {move || ai::noi().map(|n| view! { <button class="nut tron co_net nut_ai" class:chu_y=n.dang.is_empty() title="AI đang dùng. Bấm để xem hoặc đổi" on:click=move |_| s.hop.set(Hop::NoiAi)><Net ten="nguon"/><span>{ten(&n)}</span></button> })} }
}

/// Nhắc ở những chỗ cần AI mà chưa có. `them` là câu nói thêm sau đó.
#[component]
pub fn NhacAi(#[prop(into)] viec: String, #[prop(default = "")] them: &'static str) -> impl IntoView {
    let s = m().s;
    view! {
        {move || (ai::co_ai() == CoAi::Khong).then(|| { let v = viec.clone(); view! {
            <p class="phu duoi">{v}" "{ai::can_gi()}". "{ai::noi().map(|_| view! { <button class="chu_bam" on:click=move |_| s.hop.set(Hop::NoiAi)>"Tìm AI"</button> " " })}{them}</p>
        } })}
    }
}

struct Hang {
    ma: &'static str,
    ten: &'static str,
    link: &'static str,
    buoc1: &'static str,
    buoc2: &'static str,
}
const GEMINI: Hang = Hang {
    ma: "gemini",
    ten: "Gemini",
    link: "https://aistudio.google.com/apikey",
    buoc1: "trang lấy khoá của Google",
    buoc2: "Đăng nhập bằng tài khoản Google, bấm Create API key (Tạo khoá API), rồi chép khoá.",
};
const OPENROUTER: Hang = Hang {
    ma: "openrouter",
    ten: "OpenRouter",
    link: "https://openrouter.ai/settings/keys",
    buoc1: "trang lấy khoá của OpenRouter",
    buoc2: "Đăng nhập, bấm Create API Key, đặt tên gì cũng được, rồi chép khoá. Không cần nạp tiền.",
};
const GROQ: Hang = Hang {
    ma: "groq",
    ten: "Groq",
    link: "https://console.groq.com/keys",
    buoc1: "trang lấy khoá của Groq",
    buoc2: "Đăng nhập, bấm Create API Key, đặt tên gì cũng được, rồi chép khoá.",
};

#[component]
fn MotHang(h: &'static Hang, da: fn(&Noi) -> bool, mau: fn(&Noi) -> String) -> impl IntoView {
    let khoa = RwSignal::new(String::new());
    let ban = RwSignal::new(false);
    let loi = RwSignal::new(String::new());
    let doi_ = RwSignal::new(false);
    let co = Memo::new(move |_| ai::noi().is_some_and(|n| da(&n)));
    let gui = move |k: String| {
        if ban.get_untracked() {
            return;
        }
        ban.set(true);
        loi.set(String::new());
        spawn_local(async move {
            let bo = k.is_empty();
            let r = ai::noi_khoa(h.ma, &k).await;
            ban.try_set(false);
            match r {
                Ok(()) => {
                    khoa.try_set(String::new());
                    doi_.try_set(false);
                    if bo {
                        m().bao(format!("Đã bỏ nối {}", h.ten));
                    } else {
                        m().bao(format!("Đã nối {}", h.ten));
                    }
                }
                Err(e) => {
                    loi.try_set(e);
                }
            }
        })
    };
    let o = format!("khoa_{}", h.ma);
    let o2 = o.clone();
    view! {
        {move || co.get().then(|| view! {
            <p class="da_noi"><Net ten="xong"/><span>{move || { let t = ai::noi().map(|n| mau(&n)).unwrap_or_default(); if t.is_empty() { "Đã nối".to_string() } else { format!("Đã nối, đang dùng {t}") } }}</span></p>
            <div class="hang gon_"><button class="nut nho_" on:click=move |_| doi_.update(|d| *d = !*d)>"Đổi khoá khác"</button><button class="nut nho_" disabled=move || ban.get() on:click=move |_| gui(String::new())>"Bỏ nối"</button></div>
        })}
        <div hidden=move || co.get() && !doi_.get()>
            <ol class="cach_noi">
                <li>"Mở "<a href=h.link target="_blank" rel="noopener noreferrer">{h.buoc1}</a>"."</li>
                <li>{h.buoc2}</li>
                <li><label for=o>"Dán khoá vào đây:"</label>
                    <div class="o_khoa">
                        <input id=o2 type="password" autocomplete="off" spellcheck="false" placeholder=format!("Khoá {}", h.ten) prop:value=move || khoa.get() on:input=move |e| khoa.set(event_target_value(&e))
                            on:keydown=move |e| if e.key() == "Enter" && !khoa.with_untracked(|k| k.trim().is_empty()) { gui(khoa.get_untracked().trim().into()) }/>
                        <button class="nut chinh" disabled=move || ban.get() || khoa.with(|k| k.trim().is_empty()) on:click=move |_| gui(khoa.get_untracked().trim().into())>{move || if ban.get() { "Đang thử…" } else { "Nối" }}</button>
                    </div>
                </li>
            </ol>
        </div>
        {move || { let l = loi.get(); (!l.is_empty()).then(|| view! { <p class="chu_loi" role="alert">{l}</p> }) }}
    }
}

/// Số GB kiểu Việt: 2,6
fn gb(v: f64) -> String {
    so_viet(v / 1e9, 1)
}
/// Gọi một việc rồi báo lỗi nếu hỏng
fn viec(f: impl std::future::Future<Output = Result<(), String>> + 'static) {
    spawn_local(async move {
        if let Err(e) = f.await {
            m().loi(e);
        }
    });
}

/// Các AI miễn phí app tự tìm được
#[component]
fn MienPhi() -> impl IntoView {
    let k = Memo::new(move |_| ai::noi().map(|n| n.mien_phi).unwrap_or_default());
    let dang = Memo::new(move |_| k.with(|k| k.dang));
    let so = move || k.with(|k| k.ds.iter().filter(|c| c.dat).count());
    view! {
        <h3 class="tren2">"AI miễn phí tìm được"</h3>
        <p class="phu">"Lúc mở lên, app tự đi tìm các AI đang cho dùng miễn phí. Mỗi con viết thử một kịch bản rồi chấm chéo cho nhau. Con điểm cao được dùng trước, hết lượt thì app tự đổi sang con kế."</p>
        {move || dang.get().then(|| { let (da, tong, cham) = k.with(|k| (k.da, k.tong, k.cham)); view! { <div class="dang_tim" role="status"><i class="quay"></i><span>{if tong == 0 { "Đang xem ai cho dùng miễn phí…".to_string() } else if cham { "Các AI đang chấm bài cho nhau…".into() } else { format!("Đang cho viết thử, xong {da} trên {tong}") }}</span></div> } })}
        <ol class="ds_ai">{move || k.with(|k| k.ds.clone()).into_iter().filter(|c| c.dat).map(|c| view! {
            <li class:nghi=c.nghi><b>{c.ten}</b><span>{c.noi}</span><span class="gio">{if c.nghi { "đang hết lượt".to_string() } else if c.diem > 0.0 { format!("{}, {} giây", diem_viet(c.diem), so_viet(c.giay.max(1.0), 0)) } else { format!("{} giây", so_viet(c.giay.max(1.0), 0)) }}</span></li>
        }).collect_view()}</ol>
        {move || (!dang.get() && so() == 0).then(|| view! { <p class="phu">"Chưa tìm được con nào. Xem lại mạng rồi bấm tìm lại."</p> })}
        <button class="nut nho_ co_net tren" disabled=move || dang.get() on:click=move |_| viec(ai::tim_ai())><Net ten="xoay"/><span>"Tìm lại"</span></button>
    }
}

/// AI chạy trong máy: tải về, dùng riêng, xoá đi
#[component]
fn TrongMay() -> impl IntoView {
    let k = Memo::new(move |_| ai::noi().map(|n| n.trong_may).unwrap_or_default());
    let tt = Memo::new(move |_| k.with(|k| k.tt.clone()));
    // máy này chạy nổi không
    let may = move || {
        k.with(|k| {
            if !k.duoc {
                return "Bộ xử lý của máy này đời cũ quá nên AI trong máy không chạy được.".to_string();
            }
            let ram = k.ram.round();
            let y = if ram < 6.0 {
                "RAM hơi ít, lúc AI viết máy sẽ ì"
            } else if k.nhan < 4 {
                "chạy được, viết hơi chậm"
            } else {
                "chạy tốt"
            };
            format!("Máy này có {ram:.0} GB RAM, {} nhân: {y}.", k.nhan)
        })
    };
    view! {
        <h3 class="tren2">"AI trong máy"</h3>
        <p class="phu">"Chạy ngay trên máy bạn: hỏi bao nhiêu cũng được, không cần mạng, không gửi gì đi đâu. Nó viết chậm và đơn giản hơn AI trên mạng, nên app chỉ gọi khi AI trên mạng hết lượt."</p>
        {move || match tt.get().as_str() {
            "tai" => view! {
                <div class="tai_ai" role="status">
                    <progress max="1" value=move || k.with(|k| k.da / k.tong.max(1.0))></progress>
                    <p>{move || k.with(|k| {
                        let con = (k.tong - k.da) / k.toc.max(1.0);
                        let het = if k.toc < 1e4 { String::new() } else if con < 90.0 { ", còn chừng một phút".into() } else { format!(", còn chừng {:.0} phút", con / 60.0) };
                        format!("Đã tải {} trên {} GB{het}", gb(k.da), gb(k.tong))
                    })}</p>
                    <p class="phu">"Cứ làm việc khác trong app. Tải xong là dùng được ngay."</p>
                    <button class="nut nho_ duoi" on:click=move |_| viec(ai::ai_trong_may("dung"))>"Dừng tải"</button>
                </div>
            }.into_any(),
            "kiem" => view! { <div class="dang_tim" role="status"><i class="quay"></i><span>"Đang kiểm tra tệp vừa tải…"</span></div> }.into_any(),
            "co" => view! {
                <p class="da_noi"><Net ten="xong"/><span>"Đã có trong máy"</span></p>
                <Tick nhan="Chỉ dùng AI trong máy, không gửi gì ra ngoài" gt=Signal::derive(move || ai::noi().is_some_and(|n| n.chi_may)) doi=Callback::new(move |c| viec(ai::chi_may(c)))/>
                <button class="nut nho_ duoi" on:click=move |_| viec(ai::ai_trong_may("xoa"))>"Xoá khỏi máy"</button>
            }.into_any(),
            _ => view! {
                <p class="phu duoi">{may}</p>
                {move || k.with(|k| (!k.loi.is_empty()).then(|| k.loi.clone())).map(|e| view! { <p class="chu_loi" role="alert">{e}</p> })}
                <button class="nut co_net tren" disabled=move || k.with(|k| !k.duoc) on:click=move |_| viec(ai::ai_trong_may("tai"))><Net ten="tai_ve"/><span>{move || k.with(|k| if k.da > 0.0 { format!("Tải tiếp, đã có {} trên {} GB", gb(k.da), gb(k.tong)) } else { format!("Tải về máy, {} GB", gb(k.tong)) })}</span></button>
            }.into_any(),
        }}
    }
}

#[component]
pub fn NoiAi() -> impl IntoView {
    let dang = move || ai::noi().map(|n| n.dang).unwrap_or_default();
    let khoa = ai::noi().is_some_and(|n| n.gemini || n.groq || n.openrouter);
    view! {
        <CuaSo ten="AI của app" lop="vua">
            <p>{move || { let t = dang(); if t.is_empty() { "AI lo phần tìm tư liệu, viết kịch bản, chọn hình và trả lời câu hỏi. Lúc này app chưa có con nào để dùng.".into_any() } else { view! { "Đang dùng "<b>{t}</b>"." }.into_any() } }}</p>
            {move || ai::noi().and_then(|n| n.khoa_hong).map(|h| view! { <p class="chu_loi" role="alert">{format!("Khoá {} của bạn không còn dùng được. Dán khoá mới ở dưới, hoặc bỏ nối.", if h == "groq" { "Groq" } else { "Gemini" })}</p> })}
            <MienPhi/>
            <TrongMay/>
            <details class="gap tren2" open=khoa>
                <summary>"Dùng khoá của riêng bạn"<span>"không bắt buộc"</span></summary>
                <div class="trong">
                    <p class="phu">"Có khoá riêng thì được nhiều lượt hơn mỗi ngày. Cả ba nơi này đều cho lấy khoá miễn phí. Khoá chỉ nằm trên máy này."</p>
                    <h4>"Gemini của Google"</h4>
                    <MotHang h=&GEMINI da=|n| n.gemini mau=|n| n.mau_gemini.clone()/>
                    <h4>"OpenRouter"</h4>
                    <MotHang h=&OPENROUTER da=|n| n.openrouter mau=|_| String::new()/>
                    <h4>"Groq"</h4>
                    <MotHang h=&GROQ da=|n| n.groq mau=|n| n.mau_groq.clone()/>
                </div>
            </details>
            <p class="phu">"AI miễn phí trên mạng có nơi lưu lại nội dung bạn gửi để cải thiện sản phẩm của họ, nên đừng đưa chuyện riêng tư vào. Cần kín thì chọn chỉ dùng AI trong máy."</p>
        </CuaSo>
    }
}
