//! Màn theo dõi tổ AI đang làm: từng bước, kết quả từng bước, làm lại từ giữa chừng.
use super::chung::*;
use crate::{
    ai, du_lieu as dl,
    may::{m, Hop},
    to_ai::{Tt, DOC, DUYET, HINH, TIM, VIET, Y_},
};
use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

fn lam_lai(tu: usize) {
    let _ = m().ctx();
    spawn_local(m().lam_video(tu))
}

#[component]
pub fn DangLam() -> impl IntoView {
    let s = m().s;
    let chay = Memo::new(move |_| s.lam.with(|l| l.as_ref().is_some_and(|l| l.chay)));
    let loi = Memo::new(move |_| s.lam.with(|l| l.as_ref().and_then(|l| l.loi.clone())));
    let hong = move || s.lam.with(|l| l.as_ref().map_or(0, |l| l.hong_o));
    let n = s.lam.with_untracked(|l| l.as_ref().map_or(0, |l| l.buoc.len()));
    let tt = move |i: usize| s.lam.with(|l| l.as_ref().and_then(|l| l.buoc.get(i).map(|b| b.tt)).unwrap_or(Tt::Cho));
    view! {
        <h2 class="tua">{move || if chay.get() { "Đang làm video của bạn" } else if loi.get().is_some() { "Chưa xong" } else if tt(DUYET) == Tt::Cho { "Đã dừng" } else { "Xong rồi" }}</h2>
        <p class="phu tua_duoi">{move || s.lam.with(|l| l.as_ref().map(|l| if l.kb.ten.is_empty() { s.de.with(|d| if d.y.trim().is_empty() { "Từ tư liệu của bạn".to_string() } else { d.y.clone() }) } else { l.kb.ten.clone() }))}</p>
        {move || loi.get().map(|e| view! { <div class="bao_loi" role="alert"><p>{e}</p><button class="nut chinh" on:click=move |_| lam_lai(hong())>"Làm tiếp từ bước này"</button></div> })}
        {move || (!chay.get() && loi.get().is_none() && tt(DUYET) == Tt::Cho && tt(TIM) != Tt::Cho).then(|| view! { <button class="nut" on:click=move |_| { let i = (0..n).find(|i| tt(*i) == Tt::Cho).unwrap_or(0); lam_lai(i) }>"Làm tiếp"</button> })}
        <ol class="buoc">
            {(0..n).map(|i| {
                let b = Memo::new(move |_| s.lam.with(|l| l.as_ref().and_then(|l| l.buoc.get(i).cloned())));
                view! {
                    <li class=move || b.get().map_or("", |b| match b.tt { Tt::Cho => "cho", Tt::Dang => "lam", Tt::Xong => "xong", Tt::Hong => "hong", Tt::Bo => "bo" })>
                        <i class="dau_" aria-hidden="true"></i>
                        <b>{move || b.get().map(|b| b.ten)}</b>
                        <div class="kq">
                            {move || b.get().filter(|b| !b.ghi.is_empty()).map(|b| view! { <p>{b.ghi}</p> })}
                            {move || matches!(b.get().map(|b| b.tt), Some(Tt::Xong)).then(|| chi_tiet(i))}
                        </div>
                    </li>
                }
            }).collect_view()}
        </ol>
        {move || (chay.get() && ai::dang_cho()).then(|| view! { <p class="phu dang_nghi" role="status"><i class="quay"></i>{ai::ten()}" đang bận. App chờ một lát rồi tự hỏi lại."</p> })}
    }
}

/// Phần xem kỹ của từng bước đã xong
fn chi_tiet(i: usize) -> AnyView {
    let s = m().s;
    let chay = move || s.lam.with(|l| l.as_ref().is_some_and(|l| l.chay));
    match i {
        TIM => view! {
            <details><summary>"Xem tư liệu"</summary>
                <ul class="ds_y">{move || s.lam.with(|l| l.as_ref().map(|l| l.tu_lieu.y.clone()).unwrap_or_default()).into_iter().map(|y| { let co = y.nguon.starts_with("https://"); view! { <li>{y.noi}{co.then(|| view! { " " <a href=y.nguon.clone() target="_blank" rel="noopener noreferrer">{if y.ten_nguon.is_empty() { "nguồn".to_string() } else { y.ten_nguon.clone() }}</a> })}</li> } }).collect_view()}</ul>
                <button class="nut nho_" on:click=move |_| s.hop.set(Hop::Nguon)>"Tất cả nguồn"</button>
            </details>
        }.into_any(),
        Y_ => view! {
            <details open><summary>"Đổi định dạng hoặc hướng kể"</summary>
                <Chon nhan="Định dạng" ds=dl::DINH_DANG.iter().chain(dl::DINH_DANG_THEM).map(|d| (d.ma.to_string(), d.ten.to_string())).collect() gt=Signal::derive(move || s.lam.with(|l| l.as_ref().map(|l| l.y.dinh_dang.clone()).unwrap_or_default()))
                    doi=Callback::new(move |v: String| if !chay() { m().sua_de(|d| d.dinh_dang = v); lam_lai(Y_) })/>
                <div class="huong" role="group" aria-label="Hướng kể">
                    {move || { let y = s.lam.with(|l| l.as_ref().map(|l| l.y.clone()).unwrap_or_default()); y.huong.into_iter().enumerate().map(|(k, h)| view! {
                        <button type="button" disabled=chay() aria-pressed=(k == y.chon).to_string() on:click=move |_| { if k == y.chon { return; } s.lam.update(|l| if let Some(l) = l { l.y.chon = k }); lam_lai(VIET) }><b>{h.ten}</b><span>{h.goc}</span></button>
                    }).collect_view() }}
                </div>
                <p class="phu">"Chọn hướng khác thì app viết lại từ kịch bản."</p>
            </details>
        }.into_any(),
        VIET => view! {
            <details><summary>"Xem kịch bản"</summary>
                <ol class="ds_y">{move || s.lam.with(|l| l.as_ref().map(|l| l.kb.cau.clone()).unwrap_or_default()).into_iter().map(|c| view! { <li>{c}</li> }).collect_view()}</ol>
                <button class="nut nho_" disabled=chay on:click=move |_| lam_lai(VIET)>"Viết lại"</button>
            </details>
        }.into_any(),
        HINH => view! { <button class="nut nho_ tren" disabled=chay on:click=move |_| lam_lai(HINH)>"Chọn hình lại"</button> }.into_any(),
        DOC => ().into_any(),
        _ => ().into_any(),
    }
}
