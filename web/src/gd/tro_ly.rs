//! Ngăn "Trợ lý": hỏi đáp, nhờ sửa video, vẽ hình, làm ảnh, tạo nhân vật.
use super::{chung::*, nhan_vat::HinhNguoi, noi_ai::NhacAi};
use crate::{
    ai::{self, CoAi},
    du_an::tai_ve,
    js::*,
    may::{dan, m},
    nhap,
    tro_ly::Tin,
    xuat::ten_tep,
};
use leptos::{html, prelude::*};
use loi::canh::*;
use std::cell::RefCell;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

thread_local! { static ANH: RefCell<Vec<web_sys::Blob>> = const { RefCell::new(vec![]) }; }
const GOI_Y: &[&str] = &[
    "Vẽ con trâu đội nón lá",
    "Làm ảnh bìa cho video này",
    "Đổi cảnh đang xem cho vui hơn",
    "Viết tiêu đề và mô tả để đăng",
    "Nghĩ 5 ý tưởng video về ẩm thực",
    "Vì sao trời có màu xanh?",
];

fn gui(chu: String) {
    let s = m().s;
    if chu.trim().is_empty() || s.tro.with_untracked(|v| v.last().is_some_and(|t| t.dang)) {
        return;
    }
    let anh = ANH.with(|a| std::mem::take(&mut *a.borrow_mut()));
    let url = s.anh_gui.get_untracked();
    s.anh_gui.set(vec![]);
    s.go.set(String::new());
    let tim = s.tim_tl.get_untracked();
    spawn_local(m().hoi_tro_ly(chu.trim().to_string(), anh, url, tim));
}

#[component]
pub fn TroLy() -> impl IntoView {
    let s = m().s;
    let so = Memo::new(move |_| s.tro.with(|v| v.iter().map(|t| (t.so, t.toi)).collect::<Vec<_>>()));
    // có tin mới thì cuộn xuống cuối
    Effect::new(move |_| {
        if s.tro.with(|v| v.is_empty()) {
            return;
        }
        spawn_local(async {
            nhuong().await;
            if let Ok(Some(c)) = giay().query_selector(".cuon.tro") {
                let c: web_sys::HtmlElement = c.unchecked_into();
                if c.scroll_height() - c.scroll_top() - c.client_height() < 400 {
                    c.set_scroll_top(c.scroll_height());
                }
            }
        });
    });
    view! {
        {move || so.with(|v| v.is_empty()).then(|| view! {
            <div class="chao"><p>"Hỏi gì cũng được, hoặc nhờ làm việc trong app: sửa cảnh, đổi giọng, vẽ hình, làm ảnh bìa, tạo nhân vật."</p>
                <div class="chon_nho">{crate::ai::ban_tai_ve().then_some(&"Tìm AI mạnh mà miễn phí").into_iter().chain(GOI_Y).map(|g| view! { <button type="button" on:click=move |_| gui(g.to_string())>{*g}</button> }).collect_view()}</div>
            </div>
        })}
        <div class="tin_nhan">
            <For each=move || so.get() key=|k| k.0 children=move |(k, toi)| {
                let t = Memo::new(move |_| s.tro.with(|v| v.iter().find(|t| t.so == k).cloned().unwrap_or_default()));
                view! { <MotTin t toi/> }
            }/>
        </div>
    }
}

#[component]
fn MotTin(t: Memo<Tin>, toi: bool) -> impl IntoView {
    let s = m().s;
    view! {
        <article class="mot_tin" class:toi=toi class:loi=move || t.with(|t| t.loi)>
            {move || t.with(|t| t.anh_vao.clone()).into_iter().map(|u| view! { <img class="anh_gui" src=u alt="Ảnh bạn gửi"/> }).collect_view()}
            <div class="chu_tin">{move || t.with(|t| chu_dep(&t.chu))}</div>
            {move || t.with(|t| t.dang).then(|| view! { <p class="phu dang_nghi"><i class="quay"></i>{move || if ai::dang_cho() { format!("{} đang bận, app sắp tự hỏi lại…", ai::ten()) } else if t.with(|t| t.chu.is_empty()) { "Đang nghĩ…".into() } else { "Đang làm…".into() }}</p> })}
            {move || t.with(|t| t.hinh.clone()).into_iter().map(|h| view! { <TheHinh h/> }).collect_view()}
            {move || t.with(|t| t.anh.clone()).into_iter().map(|d| view! { <TheAnh d/> }).collect_view()}
            {move || t.with(|t| t.nv.clone()).into_iter().map(|n| { let (a, b) = (n.clone(), n.clone()); view! {
                <div class="nv_moi"><HinhNguoi nv=Signal::derive(move || a.clone())/><div><b>{n.ten}</b><p class="phu">{n.ta}</p><button class="nut nho_" on:click=move |_| { let n = b.clone(); m().dung_nhan_vat(n.clone(), true); m().sua_de(|d| { d.nv.retain(|x| x.ma != n.ma); d.nv.push(n.clone()) }); spawn_local(async move { let mut v = crate::tro_ly::bo_nhan_vat().await; v.retain(|x| x.ma != n.ma); v.insert(0, n); crate::tro_ly::cat_nhan_vat(&v).await }); m().bao("Đã đưa vào video, và cất vào bộ nhân vật của bạn") }>"Dùng trong video"</button></div></div>
            } }).collect_view()}
            {move || { let v = t.with(|t| t.lam.clone()); (!v.is_empty()).then(|| view! { <div class="da_lam">{v.into_iter().map(|x| view! { <p><Net ten="xong"/><span>{x}</span></p> }).collect_view()}<button class="nut nho_" disabled=move || s.lui.get().0 == 0 on:click=move |_| m().hoan_tac()>"Hoàn tác"</button></div> }) }}
            {move || { let v = t.with(|t| t.nguon.clone()); (!v.is_empty()).then(|| view! { <details class="nguon"><summary>{format!("{} nguồn đã xem", v.len())}</summary><ul>{v.into_iter().filter(|x| x.1.starts_with("https://")).map(|(a, u)| view! { <li><a href=u.clone() target="_blank" rel="noopener noreferrer">{if a.is_empty() { u.clone() } else { a }}</a></li> }).collect_view()}</ul></details> }) }}
        </article>
    }
}

/// Hình trợ lý vừa vẽ
#[component]
fn TheHinh(h: HinhRieng) -> impl IntoView {
    let (a, b) = (h.clone(), h.clone());
    let ma = h.ma.clone();
    if loi::hinh::chuan(&ma).is_none() {
        if let Some(x) = loi::hinh::doc_svg(&h.ma, &h.ten, &h.svg) {
            loi::hinh::dat(x);
        }
    }
    view! {
        <figure class="the_hinh"><HinhNho ma co=560/><figcaption><b>{h.ten.clone()}</b>
            <div class="hang gon_">
                <button class="nut nho_" on:click=move |_| { let h = a.clone(); let i = m().s.chon.get_untracked(); m().nho(); m().sua(|d| { if !d.rieng.iter().any(|r| r.ma == h.ma) { d.rieng.push(h.clone()); } if let Some(c) = d.canh.get_mut(i) { if c.hinh.len() >= 6 { c.hinh.pop(); } c.hinh.push(HinhDat { e: h.ma.clone(), ..Default::default() }); if matches!(c.bo_cuc.as_str(), "chu_lon" | "ket" | "anh") { c.bo_cuc = "vat_the".into(); } } }); m().bao(format!("Đã đặt vào cảnh {}", i + 1)) }>"Đặt vào cảnh đang xem"</button>
                <button class="nut nho_ co_net" on:click=move |_| { let h = b.clone(); spawn_local(async move { luu_hinh(&h).await }) }><Net ten="tai_ve"/><span>"Lưu ảnh"</span></button>
            </div>
        </figcaption></figure>
    }
}
/// Lưu hình thành PNG nền trong
async fn luu_hinh(h: &HinhRieng) {
    let Ok(c) = giay().create_element("canvas") else { return };
    let c: web_sys::HtmlCanvasElement = c.unchecked_into();
    ve_hinh(&c, &h.ma, 1024);
    luu_canvas(&c, &h.ten).await;
}
async fn luu_canvas(c: &web_sys::HtmlCanvasElement, ten: &str) {
    let (gui, nhan) = futures_channel::oneshot::channel();
    let mut gui = Some(gui);
    let f = wasm_bindgen::closure::Closure::<dyn FnMut(wasm_bindgen::JsValue)>::new(move |b: wasm_bindgen::JsValue| {
        if let Some(g) = gui.take() {
            let _ = g.send(b);
        }
    });
    if c.to_blob(f.as_ref().unchecked_ref()).is_err() {
        return;
    }
    if let Ok(Ok(b)) = nhan.await.map(|b| b.dyn_into::<web_sys::Blob>()) {
        if let Err(e) = tai_ve(&format!("{}.png", ten_tep(ten)), &b).await {
            m().loi(e)
        }
    }
}

/// Ảnh hoàn chỉnh dựng bằng kho hình của app
#[component]
fn TheAnh(d: DuAn) -> impl IntoView {
    let r = NodeRef::<html::Canvas>::new();
    let ten = if d.ten.is_empty() { "anh".to_string() } else { d.ten.clone() };
    let d2 = d.clone();
    Effect::new(move |_| {
        let Some(c) = r.get() else { return };
        if !m().s.san.get() {
            return;
        }
        let d = d2.clone();
        spawn_local(async move {
            m().nap_rieng(&d).await;
            let (w, h) = d.co(1080);
            if let Some(a) = m().anh_mot(&d, w, h, 4.6).await {
                dan(&c, &a);
            }
        });
    });
    view! {
        <figure class="the_hinh"><canvas node_ref=r class="anh_to" width="480" height="270"></canvas><figcaption><b>{ten.clone()}</b>
            <button class="nut nho_ co_net" on:click=move |_| if let Some(c) = r.get_untracked() { let t = ten.clone(); spawn_local(async move { luu_canvas(&c, &t).await }) }><Net ten="tai_ve"/><span>"Lưu ảnh"</span></button>
        </figcaption></figure>
    }
}

/// Chữ trả lời: hiểu đoạn, gạch đầu dòng, chữ đậm và đường dẫn. Mọi thứ đều đặt bằng chữ thường, không chèn HTML.
fn chu_dep(s: &str) -> AnyView {
    let mut khoi: Vec<AnyView> = vec![];
    let mut ds: Vec<String> = vec![];
    let xa = |ds: &mut Vec<String>, khoi: &mut Vec<AnyView>| {
        if !ds.is_empty() {
            khoi.push(view! { <ul>{std::mem::take(ds).into_iter().map(|x| view! { <li>{trong_dong(&x)}</li> }).collect_view()}</ul> }.into_any())
        }
    };
    for l in s.lines() {
        let t = l.trim();
        if t.is_empty() {
            xa(&mut ds, &mut khoi);
            continue;
        }
        if let Some(x) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")).or_else(|| t.strip_prefix("• ")) {
            ds.push(x.to_string());
            continue;
        }
        xa(&mut ds, &mut khoi);
        let h = t.trim_start_matches('#').trim();
        khoi.push(if h.len() < t.len() {
            view! { <p><b>{trong_dong(h)}</b></p> }.into_any()
        } else {
            view! { <p>{trong_dong(t)}</p> }.into_any()
        });
    }
    xa(&mut ds, &mut khoi);
    khoi.collect_view().into_any()
}
fn trong_dong(s: &str) -> Vec<AnyView> {
    let mut o = vec![];
    for (i, p) in s.split("**").enumerate() {
        if p.is_empty() {
            continue;
        }
        let mut con = p;
        let mut v: Vec<AnyView> = vec![];
        while let Some(a) = con.find("](https://") {
            let (Some(m), Some(het)) = (con[..a].rfind('['), con[a..].find(')')) else { break };
            v.push(con[..m].to_string().into_any());
            let (ten, u) = (con[m + 1..a].to_string(), con[a + 2..a + het].to_string());
            v.push(view! { <a href=u target="_blank" rel="noopener noreferrer">{ten}</a> }.into_any());
            con = &con[a + het + 1..];
        }
        v.push(con.to_string().into_any());
        o.push(if i % 2 == 1 { view! { <b>{v}</b> }.into_any() } else { v.collect_view().into_any() });
    }
    o
}

/// Ô gõ câu hỏi ở dưới cùng
#[component]
pub fn OGui() -> impl IntoView {
    let s = m().s;
    let tep = NodeRef::<html::Input>::new();
    let dang = Memo::new(move |_| s.tro.with(|v| v.last().is_some_and(|t| t.dang)));
    let them = move |ds: Vec<web_sys::File>| {
        spawn_local(async move {
            for f in ds.into_iter().take(4) {
                match nhap::anh_cho_ai(&f).await {
                    Ok((b, u)) => {
                        ANH.with(|a| a.borrow_mut().push(b));
                        s.anh_gui.update(|v| v.push(u))
                    }
                    Err(e) => m().loi(e),
                }
            }
        })
    };
    view! {
        <div class="chan gui_">
            <NhacAi viec="Trợ lý"/>
            {move || { let v = s.anh_gui.get(); (!v.is_empty()).then(|| view! { <div class="hang_anh">{v.into_iter().enumerate().map(|(i, u)| view! { <figure><img src=u alt="Ảnh sắp gửi"/><button class="nut vuong nho_" aria-label="Bỏ ảnh này" on:click=move |_| { ANH.with(|a| { if i < a.borrow().len() { a.borrow_mut().remove(i); } }); s.anh_gui.update(|v| { if i < v.len() { v.remove(i); } }) }><Net ten="dong"/></button></figure> }).collect_view()}</div> }) }}
            <div class="o_gui">
                <button class="nut tron vuong" aria-label="Gửi kèm ảnh" title="Gửi kèm ảnh" on:click=move |_| if let Some(t) = tep.get_untracked() { t.click() }><Net ten="anh"/></button>
                <input node_ref=tep type="file" multiple accept="image/png,image/jpeg,image/webp" hidden on:change=move |_| if let Some(t) = tep.get_untracked() { if let Some(f) = t.files() { them(nhap::ds_tep(&f)) } t.set_value(""); }/>
                <textarea rows="2" aria-label="Nói với trợ lý" placeholder="Hỏi hoặc nhờ làm gì đó…" prop:value=move || s.go.get() on:input=move |e| s.go.set(event_target_value(&e))
                    on:keydown=move |e| if e.key() == "Enter" && !e.shift_key() && !e.is_composing() { e.prevent_default(); gui(s.go.get_untracked()) }></textarea>
                {move || if dang.get() { view! { <button class="nut vuong" aria-label="Dừng trả lời" on:click=move |_| m().dung_tro_ly()><Net ten="vuong"/></button> }.into_any() } else { view! { <button class="nut chinh vuong" aria-label="Gửi" disabled=move || s.go.with(|g| g.trim().is_empty()) || !matches!(ai::co_ai(), CoAi::Co { .. }) on:click=move |_| gui(s.go.get_untracked())><Net ten="gui"/></button> }.into_any() }}
            </div>
            <Tick nhan="Tìm trên mạng trước khi trả lời" gt=Signal::derive(move || s.tim_tl.get()) doi=Callback::new(move |v| s.tim_tl.set(v))/>
        </div>
    }
}
