//! Giao diện: khung trang, thanh đầu, màn xem, dải phim. Mỗi ngăn bên trái là một tệp riêng.
mod canh;
mod chung;
mod hop;
mod lam;
mod nhan_vat;
mod noi_ai;
mod noi_dung;
mod tieng;
mod tro_ly;
use crate::{
    doc_giong::Tt,
    js::*,
    may::{dan, m, Hop, The},
};
pub use chung::diem_viet;
use chung::*;
use leptos::{html, prelude::*};
pub use nhan_vat::NvMoi;
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::spawn_local;

#[component]
pub fn App() -> impl IntoView {
    let s = m().s;
    phim_tat();
    noi_ai::link_ngoai();
    view! {
        <div class="app" data-the=move || match s.the.get() { The::NoiDung => "nd", The::Canh => "canh", The::NhanVat => "nv", The::Tieng => "tieng", The::TroLy => "tro" }>
            <Dau/>
            <main class="than">
                <section class="cot" aria-label="Soạn video">
                    <ThanhThe/>
                    <div class="cuon" class:tro=move || s.the.get() == The::TroLy>
                        {move || match s.the.get() {
                            The::NoiDung => view! { <noi_dung::NoiDung/> }.into_any(),
                            The::Canh => view! { <canh::TungCanh/> }.into_any(),
                            The::NhanVat => view! { <nhan_vat::NganNhanVat/> }.into_any(),
                            The::Tieng => view! { <tieng::Tieng/> }.into_any(),
                            The::TroLy => view! { <tro_ly::TroLy/> }.into_any(),
                        }}
                    </div>
                    {move || match s.the.get() {
                        The::NoiDung => view! { <noi_dung::Chan/> }.into_any(),
                        The::TroLy => view! { <tro_ly::OGui/> }.into_any(),
                        _ => ().into_any(),
                    }}
                </section>
                <Man/>
            </main>
            {move || match s.hop.get() {
                Hop::Khong => ().into_any(),
                Hop::KieuHinh => view! { <hop::KieuHinh/> }.into_any(),
                Hop::Video => view! { <hop::VideoCuaToi/> }.into_any(),
                Hop::Xuat => view! { <hop::LuuVideo/> }.into_any(),
                Hop::ChonHinh(i, k) => view! { <hop::ChonHinh canh=i vi_tri=k/> }.into_any(),
                Hop::Nguon => view! { <hop::Nguon/> }.into_any(),
                Hop::ThuAm => view! { <hop::ThuAm/> }.into_any(),
                Hop::GiayPhep => view! { <hop::GiayPhep/> }.into_any(),
                Hop::NoiAi => view! { <noi_ai::NoiAi/> }.into_any(),
            }}
            // đang mở cửa sổ thì lời báo hiện trong chính cửa sổ đó
            {move || (s.hop.get() == Hop::Khong).then(|| view! { <BaoTin/> })}
        </div>
    }
}

/// Phím cách: phát, dừng. Ctrl+Z: hoàn tác. Bỏ qua khi đang gõ chữ.
fn phim_tat() {
    let f = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(move |e: web_sys::KeyboardEvent| {
        let go = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).is_some_and(|t| {
            matches!(t.tag_name().as_str(), "INPUT" | "TEXTAREA" | "SELECT" | "BUTTON" | "SUMMARY" | "VIDEO")
                || t.closest("dialog").ok().flatten().is_some()
        });
        if go {
            return;
        }
        let ctrl = e.ctrl_key() || e.meta_key();
        match e.key().as_str() {
            " " => {
                e.prevent_default();
                m().phat_dung();
            }
            "z" | "Z" if ctrl => {
                e.prevent_default();
                if e.shift_key() {
                    m().lam_lai()
                } else {
                    m().hoan_tac()
                }
            }
            "y" | "Y" if ctrl => {
                e.prevent_default();
                m().lam_lai();
            }
            "ArrowLeft" => m().toi(m().s.t.get_untracked() - 1.0),
            "ArrowRight" => m().toi(m().s.t.get_untracked() + 1.0),
            _ => {}
        }
    });
    let _ = cua_so().add_event_listener_with_callback("keydown", f.as_ref().unchecked_ref());
    f.forget();
}

#[component]
fn Dau() -> impl IntoView {
    let s = m().s;
    let co = move || s.da.with(|d| !d.canh.is_empty());
    view! {
        <header class="dau">
            <h1>"Xưởng video"</h1>
            <input type="text" class="ten_video" aria-label="Tên video" placeholder="Tên video" autocomplete="off"
                prop:value=move || s.da.with(|d| d.ten.clone())
                on:focus=move |_| m().nho()
                on:input=move |e| { let v = event_target_value(&e); m().sua(|d| d.ten = v) }/>
            <span class="tt_luu phu" aria-live="polite">{move || if !s.da.with(|d| crate::du_an::cua_toi(&d.ma)) { "Video mẫu" } else if s.luu.get() { "Đã lưu" } else { "Đang lưu…" }}</span>
            <noi_ai::NutAi/>
            <button class="nut tron co_net" on:click=move |_| s.hop.set(Hop::KieuHinh)><Net ten="luoi"/><span>"Kiểu hình"</span></button>
            <button class="nut tron co_net" on:click=move |_| s.hop.set(Hop::Video)><Net ten="thu_muc"/><span>"Video của tôi"</span></button>
            <button class="nut tron vuong" aria-label="Hoàn tác" title="Hoàn tác" disabled=move || s.lui.get().0 == 0 on:click=move |_| m().hoan_tac()><Net ten="lui"/></button>
            <button class="nut tron vuong an_nho" aria-label="Làm lại" title="Làm lại" disabled=move || s.lui.get().1 == 0 on:click=move |_| m().lam_lai()><Net ten="toi"/></button>
            <button class="nut chinh" disabled=move || !co() on:click=move |_| { m().dung(); s.hop.set(Hop::Xuat) }>"Lưu"<span class="an_nho">" video"</span></button>
            // nút chia sẻ của claude.ai, tự ẩn khi mở ở chỗ khác
            <claude-share></claude-share>
        </header>
    }
}

const THE: [(The, &str); 5] = [
    (The::NoiDung, "Nội dung"),
    (The::Canh, "Từng cảnh"),
    (The::NhanVat, "Nhân vật"),
    (The::Tieng, "Tiếng"),
    (The::TroLy, "Trợ lý"),
];
#[component]
fn ThanhThe() -> impl IntoView {
    let s = m().s;
    let phim = move |e: web_sys::KeyboardEvent| {
        let d: i32 = match e.key().as_str() {
            "ArrowRight" => 1,
            "ArrowLeft" => -1,
            _ => return,
        };
        e.prevent_default();
        let i = THE.iter().position(|t| t.0 == s.the.get_untracked()).unwrap_or(0) as i32;
        let k = (i + d).rem_euclid(THE.len() as i32) as usize;
        s.the.set(THE[k].0);
        if let Ok(Some(b)) = giay().query_selector(&format!("#the_{k}")) {
            let _ = b.unchecked_into::<web_sys::HtmlElement>().focus();
        }
    };
    view! {
        <div class="the" role="tablist" on:keydown=phim>
            {THE.iter().enumerate().map(|(i, (t, ten))| { let t = *t; view! {
                <button role="tab" id=format!("the_{i}") aria-selected=move || (s.the.get() == t).to_string() tabindex=move || if s.the.get() == t { "0" } else { "-1" } on:click=move |_| s.the.set(t)>{*ten}</button>
            } }).collect_view()}
        </div>
    }
}

/// Màn xem: hình to, thanh phát, dải các cảnh
#[component]
fn Man() -> impl IntoView {
    let s = m().s;
    let to = NodeRef::<html::Canvas>::new();
    Effect::new(move |_| {
        if let Some(c) = to.get() {
            m().dat_man(c)
        }
    });
    let nay = Memo::new(move |_| {
        s.moc.track();
        s.canh_luc(s.t.get())
    });
    // đứng yên thì cảnh đang xem cũng là cảnh đang sửa
    Effect::new(move |_| {
        let i = nay.get();
        if !s.chay.get() && s.chon.get_untracked() != i {
            s.chon.set(i);
        }
    });
    let khung = move || {
        s.da.with(|d| match d.khung.as_str() {
            "16:9" => "ngang",
            "1:1" => "vuong_",
            _ => "doc",
        })
    };
    let so = Memo::new(move |_| s.da.with(|d| d.canh.len()));
    let chua = Memo::new(move |_| {
        s.giong_ban.track();
        s.moc.track();
        s.da.with(|d| m().chua_doc(d).len())
    });
    let dang_doc = Memo::new(move |_| {
        s.giong_ban.track();
        s.da.with(|d| (0..d.canh.len()).filter(|i| d.canh[*i].am.is_empty() && m().tt_giong(d, *i) == Tt::Dang).count())
    });
    // lời thu sẵn đang mở chỉ mất một thoáng, không cần báo
    let dang_mo = Memo::new(move |_| {
        s.giong_ban.track();
        s.da.with(|d| (0..d.canh.len()).any(|i| !d.canh[i].am.is_empty() && m().tt_giong(d, i) == Tt::Dang))
    });
    view! {
        <section class="man" aria-label="Xem video">
            <div class=move || format!("mat {}", khung())>
                <canvas node_ref=to width="540" height="960" on:click=move |_| m().phat_dung() aria-label="Hình của video"></canvas>
                {move || (!s.san.get()).then(|| view! { <p class="cho_mo">"Đang mở kho hình…"</p> })}
            </div>
            <div class="nhac_nho" aria-live="polite">
                {move || if let Some((ten, p)) = s.tai.get() {
                    view! { <div class="dong_tai"><span>{ten}</span><progress max="1" value=p></progress><span class="gio">{format!("{:.0}%", p * 100.0)}</span></div> }.into_any()
                } else if dang_doc.get() > 0 {
                    view! { <div class="dong_tai"><span>{move || format!("Đang đọc giọng, còn {} câu", chua.get())}</span><progress></progress><button class="nut nho_" on:click=move |_| m().dung_doc()>"Dừng"</button></div> }.into_any()
                } else if chua.get() > 0 && so.get() > 0 && !dang_mo.get() {
                    view! { <div class="dong_tai"><span>{move || if chua.get() == so.get() { "Video này chưa có giọng đọc".to_string() } else { format!("{} câu chưa có giọng đọc", chua.get()) }}</span><button class="nut nho_" on:click=move |_| doc_het()>"Đọc giọng"</button></div> }.into_any()
                } else { ().into_any() }}
            </div>
            <div class="dieu">
                <button class="phat" disabled=move || so.get() == 0 aria-label=move || if s.chay.get() { "Dừng" } else { "Phát" } on:click=move |_| m().phat_dung()>
                    {move || if s.doi_phat.get() { view! { <i class="quay"></i> }.into_any() } else if s.chay.get() { view! { <Net ten="tam_dung"/> }.into_any() } else { view! { <Net ten="phat"/> }.into_any() }}
                </button>
                <ThanhGio/>
                <span class="gio">{move || { let d = { s.moc.track(); s.dai() }; format!("{} / {}", phut(s.t.get().min(d)), phut(d)) }}</span>
            </div>
            <DaiPhim nay so/>
        </section>
    }
}
/// Đọc giọng cho mọi câu chưa có
pub fn doc_het() {
    let k = m();
    let _ = k.ctx();
    spawn_local(async move {
        let n = k.s.da.with_untracked(|d| d.canh.len());
        if let Err(e) = k.doc_canh((0..n).collect()).await {
            k.loi(e);
        }
    });
}

/// Thanh thời gian chia theo cảnh; bấm hoặc kéo để nhảy
#[component]
fn ThanhGio() -> impl IntoView {
    let s = m().s;
    let r = NodeRef::<html::Div>::new();
    let nhay = move |x: i32| {
        if let Some(d) = r.get_untracked() {
            let b = d.get_bounding_client_rect();
            m().toi(((x as f64 - b.left()) / b.width().max(1.0)).clamp(0.0, 1.0) * s.dai());
        }
    };
    let so = Memo::new(move |_| s.moc.with(|m| m.len()));
    view! {
        <div class="thanh" node_ref=r role="slider" tabindex="0" aria-label="Vị trí đang xem" aria-valuemin="0"
            aria-valuemax=move || { s.moc.track(); format!("{:.0}", s.dai()) } aria-valuenow=move || format!("{:.0}", s.t.get()) aria-valuetext=move || phut(s.t.get())
            on:pointerdown=move |e| { if let Some(d) = r.get_untracked() { let _ = d.set_pointer_capture(e.pointer_id()); } nhay(e.client_x()) }
            on:pointermove=move |e| if e.buttons() & 1 == 1 { nhay(e.client_x()) }
            on:keydown=move |e| { let d = match e.key().as_str() { "ArrowLeft" => -1.0, "ArrowRight" => 1.0, _ => return }; e.prevent_default(); m().toi(s.t.get_untracked() + d) }>
            <For each=move || 0..so.get() key=|i| *i children=move |i| {
                let moc = Memo::new(move |_| s.moc.with(|m| m.get(i).map(|m| (m.dau as f64, m.dai as f64)).unwrap_or((0.0, 0.0))));
                let day = Memo::new(move |_| { let (a, d) = moc.get(); (((s.t.get() - a) / d.max(0.01)).clamp(0.0, 1.0) * 100.0).round() });
                view! { <i style:flex-grow=move || format!("{:.2}", moc.get().1)><b style:width=move || format!("{}%", day.get())></b></i> }
            }/>
        </div>
    }
}

/// Dải hình nhỏ của các cảnh
#[component]
fn DaiPhim(nay: Memo<usize>, so: Memo<usize>) -> impl IntoView {
    let s = m().s;
    let r = NodeRef::<html::Div>::new();
    // cuộn cho cảnh đang xem luôn nằm trong tầm mắt (chỉ cuộn dải phim, không cuộn trang)
    Effect::new(move |_| {
        let i = nay.get();
        if let Some(d) = r.get() {
            if let Ok(Some(b)) = d.query_selector(&format!("[data-i='{i}']")) {
                let b: web_sys::HtmlElement = b.unchecked_into();
                let (x, w, v) = (b.offset_left() - d.offset_left(), b.offset_width(), d.client_width());
                let c = d.scroll_left();
                if x < c + 8 || x + w > c + v - 8 {
                    d.set_scroll_left((x - (v - w) / 2).max(0));
                }
            }
        }
    });
    view! {
        <div class="phim" class:ngang=move || s.da.with(|d| d.khung == "16:9") node_ref=r>
            <For each=move || 0..so.get() key=|i| *i children=move |i| {
                let c = NodeRef::<html::Canvas>::new();
                Effect::new(move |_| { s.thu_ban.track(); if let Some(c) = c.get() { match m().thu.borrow().get(&i) { Some((_, a)) => dan(&c, a), None => c.set_width(c.width()) } } });
                view! {
                    <button data-i=i.to_string() aria-current=move || (nay.get() == i).to_string() on:click=move |_| { s.chon.set(i); m().toi_canh(i) }>
                        <span class="anh"><canvas node_ref=c></canvas></span>
                        <span class="chu">{move || s.da.with(|d| d.canh.get(i).map(|c| if c.loi.is_empty() { "(không lời)".to_string() } else { c.loi.clone() }).unwrap_or_default())}</span>
                    </button>
                }
            }/>
        </div>
    }
}

/// Trang vừa tải lại vì người dùng cho phép micro: mã video đang mở lúc đó
fn vua_xin_mic() -> Option<String> {
    let v = nho("xin_mic")?;
    ghi_nho("xin_mic", "");
    let (luc, ma) = v.split_once('|')?;
    (js_sys::Date::now() - luc.parse::<f64>().ok()? < 90_000.0 && !ma.is_empty()).then(|| ma.to_string())
}

/// Mở app: gọi từ trang sau khi lõi Rust đã sẵn sàng
#[wasm_bindgen]
pub fn chay() {
    crate::bao_loi();
    let Some(goc) = giay().get_element_by_id("app") else { return };
    goc.set_inner_html("");
    leptos::mount::mount_to(goc.unchecked_into(), || {
        let s = crate::may::S::moi();
        crate::ai::dat_tin(s.co_ai, s.noi);
        let may = crate::may::May::mo(s);
        spawn_local(async move {
            may.nap_mau().await;
            if let Err(e) = may.khoi_dong().await {
                may.loi(format!("Chưa mở được kho hình: {e}. Tải lại trang giúp mình"));
                return;
            }
            let dau = may.s.mau.with_untracked(|v| v.first().map(|m| m.ma.clone()));
            if let Some(k) = dau {
                if may.s.da.with_untracked(|d| d.canh.is_empty()) {
                    if let Err(e) = may.mo_mau(&k, "vi", false).await {
                        may.loi(e);
                    }
                }
            }
        });
        let may = m();
        spawn_local(async move { crate::ai::mo().await });
        spawn_local(async move {
            crate::du_an::mo_kho().await;
            if let Some(ma) = vua_xin_mic() {
                let r = if crate::du_an::cua_toi(&ma) {
                    crate::du_an::doc(&ma).await.map(|d| may.mo_du_an(d))
                } else {
                    may.mo_mau(&ma, "vi", false).await
                };
                if r.is_ok() {
                    may.s.hop.set(Hop::ThuAm);
                    may.bao("Đã có micro. Bấm Bắt đầu thu để ghi giọng");
                    return;
                }
            }
            if let Some(k) = nho("mo_cuoi") {
                if let Ok(v) = crate::du_an::ds().await {
                    may.s.do_dang.set(v.into_iter().find(|x| x.ma == k));
                }
            }
        });
        view! { <App/> }
    })
    .forget();
}
