//! Bản tải về: cửa sổ nối AI bằng khoá của người dùng, và lời nhắc nối ở những chỗ cần AI.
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

/// Nút ở thanh đầu: chưa nối thì mời nối, nối rồi thì ghi tên hãng
#[component]
pub fn NutAi() -> impl IntoView {
    let s = m().s;
    view! { {move || ai::noi().map(|n| view! { <button class="nut tron co_net" class:chu_y=!n.gemini && !n.groq on:click=move |_| s.hop.set(Hop::NoiAi)><Net ten="nguon"/><span>{match (n.gemini, n.groq) { (true, true) => "Gemini, Groq", (true, false) => "Gemini", (false, true) => "Groq", _ => "Nối AI" }}</span></button> })} }
}

/// Nhắc ở những chỗ cần AI mà chưa có. `them` là câu nói thêm sau đó.
#[component]
pub fn NhacAi(#[prop(into)] viec: String, #[prop(default = "")] them: &'static str) -> impl IntoView {
    let s = m().s;
    view! {
        {move || (ai::co_ai() == CoAi::Khong).then(|| { let v = viec.clone(); view! {
            <p class="phu duoi">{v}" "{ai::can_gi()}". "{ai::noi().map(|_| view! { <button class="chu_bam" on:click=move |_| s.hop.set(Hop::NoiAi)>"Nối AI"</button> " " })}{them}</p>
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
                        m().s.hop.set(Hop::Khong);
                        m().bao(format!("Đã nối {}. Giờ gõ đề tài rồi bấm Làm video", h.ten));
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

#[component]
pub fn NoiAi() -> impl IntoView {
    let groq = ai::noi().is_some_and(|n| n.groq);
    view! {
        <CuaSo ten="Nối AI" lop="vua">
            <p>"AI lo phần tìm tư liệu, viết kịch bản, chọn hình, vẽ nhân vật và trả lời câu hỏi. Bạn lấy một khoá miễn phí, dán vào đây một lần là xong."</p>
            <h3 class="tren">"Gemini của Google"</h3>
            <MotHang h=&GEMINI da=|n| n.gemini mau=|n| n.mau_gemini.clone()/>
            <details class="gap tren" open=groq>
                <summary>"Thêm Groq làm AI thứ hai"<span>"không bắt buộc"</span></summary>
                <div class="trong"><p class="phu">"Groq soát lại kịch bản do Gemini viết, và làm thay khi Gemini hết lượt trong ngày."</p><MotHang h=&GROQ da=|n| n.groq mau=|n| n.mau_groq.clone()/></div>
            </details>
            <p class="phu tren">"Khoá chỉ nằm trên máy này. Với gói miễn phí, Google có thể dùng nội dung bạn gửi để cải thiện sản phẩm của họ, nên đừng đưa chuyện riêng tư vào."</p>
        </CuaSo>
    }
}
