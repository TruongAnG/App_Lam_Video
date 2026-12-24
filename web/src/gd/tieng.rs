//! Ngăn "Tiếng": thứ tiếng, giọng đọc, giọng của bạn, nhạc nền, tiếng động.
use super::{chung::*, noi_dung::ChonNgu};
use crate::{
    du_lieu as dl,
    js::nho,
    may::{m, Hop},
    nhap,
};
use leptos::{html, prelude::*};
use wasm_bindgen_futures::spawn_local;

/// Đổi giọng, tốc độ, cao độ: lời thu sẵn của video mẫu không còn hợp nên bỏ đi
fn doi_giong(f: impl FnOnce(&mut loi::canh::DuAn)) {
    m().sua_vo(|d| {
        f(d);
        for c in &mut d.canh {
            if c.am.starts_with("mau/") {
                c.am.clear();
            }
        }
    })
}

#[component]
pub fn Tieng() -> impl IntoView {
    let s = m().s;
    let ngu = Memo::new(move |_| s.da.with(|d| d.ngu.clone()));
    let nhac = m().ten_nhac();
    let cua_ban = Memo::new(move |_| s.da.with(|d| d.canh.iter().any(|c| c.am.starts_with("kho/"))));
    view! {
        <div class="o"><div class="ten">"Video này nói tiếng gì?"</div>
            <ChonNgu chon=Signal::derive(move || ngu.get()) doi=Callback::new(move |v: String| spawn_local(m().doi_ngu(v)))/>
            <p class="phu duoi">"Đổi ở đây thì lời đọc và mọi chữ trên hình đều được dịch theo."</p>
        </div>
        {move || if cua_ban.get() { view! { <div class="lam_do"><p>"Video đang dùng giọng của bạn."</p><button class="nut nho_" on:click=move |_| m().bo_giong_rieng()>"Dùng giọng của app"</button></div> }.into_any() } else { ().into_any() }}
        <div class="o"><div class="ten">"Giọng đọc"</div>
            <div class="ds_giong">{move || { let n = ngu.get(); dl::ds_giong(&n).iter().map(|g| view! { <MotGiong g ngu=n.clone()/> }).collect_view() }}</div>
        </div>
        <div class="o">
            <Truot nhan="Tốc độ đọc" tu=0.8 den=1.4 buoc=0.05 gt=Signal::derive(move || s.da.with(|d| d.toc_do as f64)) hien=|v| format!("{} lần", so_viet(v, 2)) doi=Callback::new(move |v: f64| doi_giong(|d| d.toc_do = v as f32))/>
            <Truot nhan="Cao thấp" tu=-4.0 den=4.0 buoc=0.5 gt=Signal::derive(move || s.da.with(|d| d.cao_do as f64)) hien=|v| if v == 0.0 { "gốc".into() } else { format!("{}{}", if v > 0.0 { "+" } else { "−" }, so_viet(v.abs(), 1)) } doi=Callback::new(move |v: f64| doi_giong(|d| d.cao_do = v as f32))/>
        </div>
        <GiongCuaBan/>
        <div class="o"><div class="ten">"Nhạc nền"</div>
            <div class="ds_giong">
                <div class="mot_giong"><button class="chon_g" aria-pressed=move || s.da.with(|d| d.nhac.is_empty()).to_string() on:click=move |_| { m().nho(); m().sua_vo(|d| d.nhac.clear()) }><b>"Không nhạc"</b></button></div>
                {nhac.into_iter().map(|(k, ten)| view! { <MotNhac k ten/> }).collect_view()}
            </div>
            <Truot nhan="Nhạc to nhỏ" tu=0.0 den=1.0 buoc=0.05 gt=Signal::derive(move || s.da.with(|d| d.nhac_to as f64)) hien=|v| format!("{:.0}%", v * 100.0) doi=Callback::new(move |v: f64| m().sua_vo(|d| d.nhac_to = v as f32))/>
            <Truot nhan="Tiếng động" tu=0.0 den=1.0 buoc=0.05 gt=Signal::derive(move || s.da.with(|d| d.tieng_to as f64)) hien=|v| format!("{:.0}%", v * 100.0) doi=Callback::new(move |v: f64| m().sua_vo(|d| d.tieng_to = v as f32))/>
        </div>
        <Tick nhan="Hiện chữ chạy theo lời đọc" gt=Signal::derive(move || s.da.with(|d| d.phu_de)) doi=Callback::new(move |v| { m().nho(); m().sua_vo(|d| d.phu_de = v) })/>
        <p class="phu duoi">"Nhạc và tiếng động trong app dùng thoải mái, kể cả video kiếm tiền: nhạc do app tự soạn, tiếng động thuộc loại CC0."</p>
    }
}

#[component]
fn MotGiong(g: &'static dl::GiongDoc, ngu: String) -> impl IntoView {
    let s = m().s;
    let ma = format!("giong:{ngu}:{}", g.ma);
    let (k, n) = (ma.clone(), ngu.clone());
    let nghe = move |_| {
        let (ma, ngu) = (k.clone(), n.clone());
        // ba thứ tiếng chính có câu mẫu thu sẵn, tiếng khác thì đọc thử bằng bộ giọng
        if matches!(ngu.as_str(), "vi" | "en" | "zh") {
            m().nghe_tep(ma, format!("giong/thu/{ngu}_{}.mp3", g.ma));
            return;
        }
        if s.nghe.with_untracked(|x| *x == ma) {
            m().tat_nghe();
            return;
        }
        let _ = m().ctx();
        s.nghe.set(ma.clone());
        spawn_local(async move {
            match m().thu_giong(g, ngu.clone(), dl::cau_thu(&ngu).into()).await {
                Ok(x) => {
                    let _ = m().nghe_song(&ma, &x);
                }
                Err(e) => {
                    s.nghe.set(String::new());
                    m().loi(e)
                }
            }
        });
    };
    let dang = Memo::new(move |_| s.nghe.with(|x| *x == ma));
    let chon = Memo::new(move |_| {
        s.da.with(|d| {
            let c = if d.giong.is_empty() { dl::giong_cua_kieu(&d.kieu, &d.ngu) } else { &d.giong };
            dl::giong(c, &d.ngu).ma == g.ma
        })
    });
    view! {
        <div class="mot_giong">
            <button class="nut tron vuong" aria-label=move || if dang.get() { "Dừng nghe".to_string() } else { format!("Nghe thử giọng {}", g.ten) } on:click=nghe>{move || if dang.get() { view! { <Net ten="vuong"/> }.into_any() } else { view! { <Net ten="phat"/> }.into_any() }}</button>
            <button class="chon_g" aria-pressed=move || chon.get().to_string() on:click=move |_| { m().nho(); doi_giong(|d| d.giong = g.ma.into()) }><b>{g.ten}</b><small>{g.ta}</small></button>
        </div>
    }
}
#[component]
fn MotNhac(k: String, ten: String) -> impl IntoView {
    let s = m().s;
    let ma = format!("nhac:{k}");
    let (a, b, c, d, nhan) = (ma.clone(), k.clone(), k.clone(), k.clone(), ten.clone());
    let dang = Memo::new(move |_| s.nghe.with(|x| *x == ma));
    view! {
        <div class="mot_giong">
            <button class="nut tron vuong" aria-label=move || if dang.get() { "Dừng nghe".to_string() } else { format!("Nghe thử nhạc {nhan}") } on:click=move |_| m().nghe_tep(a.clone(), format!("nhac/{b}.mp3"))>{move || if dang.get() { view! { <Net ten="vuong"/> }.into_any() } else { view! { <Net ten="phat"/> }.into_any() }}</button>
            <button class="chon_g" aria-pressed=move || s.da.with(|x| x.nhac == c).to_string() on:click=move |_| { let k = d.clone(); m().nho(); m().sua_vo(|x| x.nhac = k) }><b>{ten}</b></button>
        </div>
    }
}

/// Giọng thu ở nơi khác hoặc tự thu
#[component]
fn GiongCuaBan() -> impl IntoView {
    let s = m().s;
    let tep = NodeRef::<html::Input>::new();
    let ban = RwSignal::new(false);
    let nhan = move |ds: Vec<web_sys::File>| {
        if ds.is_empty() || ban.get_untracked() {
            return;
        }
        ban.set(true);
        let _ = m().ctx();
        spawn_local(async move {
            let r = async {
                let mut v = vec![];
                let mut ds = ds;
                ds.sort_by_key(|f| f.name());
                for f in &ds {
                    v.push(nhap::doc_tep(f).await?);
                }
                m().nhap_giong(v).await
            }
            .await;
            ban.try_set(false);
            match r {
                Ok(t) => m().bao(t),
                Err(e) => m().loi(e),
            }
        })
    };
    let quen = nho("quen_giong_ngoai").is_some();
    view! {
        <details class="gap" open=!quen>
            <summary>"Giọng của bạn"<span>"tệp có sẵn hoặc tự thu"</span></summary>
            <div class="trong">
                <p class="phu">"Có giọng làm ở ElevenLabs, CapCut, Vbee, FPT.AI hay giọng tự thu? Đưa tệp vào, app tự chia cho từng cảnh và khớp miệng nhân vật. Chỉ dùng giọng bạn có quyền dùng."</p>
                <div class="hang gon_ tren">
                    <button class="nut nho_ co_net" disabled=move || ban.get() on:click=move |_| if let Some(t) = tep.get_untracked() { t.click() }><Net ten="tai_len"/><span>{move || if ban.get() { "Đang chia giọng…" } else { "Đưa tệp giọng vào" }}</span></button>
                    <button class="nut nho_ co_net" on:click=move |_| s.hop.set(Hop::ThuAm)><Net ten="mic"/><span>"Tự thu"</span></button>
                </div>
                <input node_ref=tep type="file" multiple accept="audio/*,.mp3,.wav,.m4a,.ogg,.flac" hidden on:change=move |_| if let Some(t) = tep.get_untracked() { if let Some(f) = t.files() { nhan(nhap::ds_tep(&f)) } t.set_value(""); }/>
            </div>
        </details>
    }
}
