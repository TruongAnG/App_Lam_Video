//! Ngăn "Từng cảnh": sửa lời, hình, nhân vật, bối cảnh của từng cảnh.
use super::chung::*;
use crate::{
    doc_giong::Tt,
    js::*,
    may::{m, Hop},
    nhap,
};
use leptos::{html, prelude::*};
use loi::{boi_canh, canh::*, nguoi};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

/// Sửa một cảnh
fn sua(i: usize, f: impl FnOnce(&mut Canh)) {
    m().sua(|d| {
        if let Some(c) = d.canh.get_mut(i) {
            f(c)
        }
    })
}
fn sua_nho(i: usize, f: impl FnOnce(&mut Canh)) {
    m().nho();
    sua(i, f)
}

#[component]
pub fn TungCanh() -> impl IntoView {
    let s = m().s;
    let so = Memo::new(move |_| s.da.with(|d| d.canh.len()));
    // chọn cảnh ở dải phim thì cuộn tới thẻ của cảnh đó
    Effect::new(move |cu: Option<usize>| {
        let i = s.chon.get();
        if cu.is_some_and(|c| c != i) {
            cuon_toi(i);
        }
        i
    });
    view! {
        <p class="phu tua_duoi">{move || match so.get() { 0 => "Chưa có cảnh nào. Sang ngăn Nội dung để làm video, hoặc tự thêm cảnh ở đây.".to_string(), n => format!("{n} cảnh, dài {}. Sửa lời xong app tự đọc lại câu đó.", { s.moc.track(); phut(s.dai()) }) }}</p>
        <For each=move || 0..so.get() key=|i| *i children=move |i| view! { <TheCanh i/> }/>
        <button class="nut co_net rong" on:click=move |_| them(so.get_untracked())><Net ten="them"/><span>"Thêm cảnh"</span></button>
    }
}
fn cuon_toi(i: usize) {
    spawn_local(async move {
        nhuong().await;
        let Ok(Some(e)) = giay().query_selector(&format!("#canh_{i}")) else { return };
        let Ok(Some(k)) = e.closest(".cuon") else { return };
        let (e, k): (web_sys::HtmlElement, web_sys::HtmlElement) = (e.unchecked_into(), k.unchecked_into());
        if k.scroll_height() > k.client_height() + 4 {
            let y = e.offset_top() - k.offset_top();
            if y < k.scroll_top() || y + e.offset_height() > k.scroll_top() + k.client_height() {
                k.set_scroll_top((y - 12).max(0));
            }
        }
    });
}
fn them(sau: usize) {
    m().nho();
    m().sua(|d| {
        let nen = d.canh.get(sau.saturating_sub(1)).map(|c| c.boi_canh.clone()).unwrap_or_else(|| "phong_khach".into());
        d.canh.insert(
            sau.min(d.canh.len()),
            Canh {
                bo_cuc: "nhan_vat".into(),
                boi_canh: nen,
                may_quay: "vao".into(),
                nghi: 2.5,
                nguoi: vec![NguoiDat { dang: "dung".into(), mat: "vui".into(), noi: "1".into(), ..Default::default() }],
                ..Default::default()
            },
        );
    });
    m().s.chon.set(sau);
    spawn_local(async move {
        cho(500).await;
        m().toi_canh(sau)
    });
}

#[component]
fn TheCanh(i: usize) -> impl IntoView {
    let s = m().s;
    let c = Memo::new(move |_| s.da.with(|d| d.canh.get(i).cloned().unwrap_or_default()));
    let mo = Memo::new(move |_| s.chon.get() == i);
    let giay_ = move || s.moc.with(|m| m.get(i).map(|m| so_viet(m.dai as f64, 1)).unwrap_or_default());
    let tt = Memo::new(move |_| {
        s.giong_ban.track();
        s.da.with(|d| if i < d.canh.len() { m().tt_giong(d, i) } else { Tt::KhongLoi })
    });
    let hop = move |a: &'static str| {
        view! { <button class="nut tron vuong" aria-label=match a { "len" => "Đưa cảnh lên trước", "xuong" => "Đưa cảnh xuống sau", "chep" => "Nhân đôi cảnh", _ => "Xoá cảnh" } title=match a { "len" => "Lên trước", "xuong" => "Xuống sau", "chep" => "Nhân đôi", _ => "Xoá" }
        disabled=move || s.da.with(|d| match a { "len" => i == 0, "xuong" => i + 1 >= d.canh.len(), _ => false }) on:click=move |_| viec(i, a)><Net ten=a/></button> }
    };
    view! {
        <article class="canh" id=format!("canh_{i}") class:dang=move || mo.get()>
            {move || if mo.get() { view! {
                <header><h3>{format!("Cảnh {}", i + 1)} <span class="phu">{move || format!("{} giây", giay_())}</span></h3><div class="cac_nut">{hop("len")}{hop("xuong")}{hop("chep")}{hop("xoa")}</div></header>
                <label class="an" for=format!("loi_{i}")>"Lời đọc"</label>
                <textarea id=format!("loi_{i}") rows="3" placeholder="Lời đọc của cảnh này. Để trống nếu cảnh không có lời." prop:value=move || c.with(|c| c.loi.clone())
                    on:focus=move |_| m().nho() on:input=move |e| { let v = event_target_value(&e); sua(i, |c| { c.loi = v; if c.am.starts_with("mau/") { c.am.clear(); } }) }></textarea>
                <DongGiong i tt/>
                <HangHinh i c/>
                <div class="doi_o">
                    <Chon nhan="Cách bày" ds=BO_CUC.iter().map(|b| (b.0.to_string(), b.1.to_string())).collect() gt=Signal::derive(move || c.with(|c| c.bo_cuc.clone())) doi=Callback::new(move |v: String| sua_nho(i, |c| { if matches!(v.as_str(), "nhan_vat" | "doi_thoai" | "dam_dong") && c.nguoi.is_empty() { c.nguoi.push(NguoiDat { dang: "dung".into(), mat: "vui".into(), noi: "1".into(), ..Default::default() }); } c.bo_cuc = v }))/>
                    <Chon nhan="Bối cảnh" ds=ds(boi_canh::DS) gt=Signal::derive(move || c.with(|c| c.boi_canh.clone())) doi=Callback::new(move |v: String| sua_nho(i, |c| c.boi_canh = v))/>
                </div>
                <div class="doi_o">
                    <ODong nhan="Chữ trên hình" gt=Signal::derive(move || c.with(|c| c.chu.clone())) doi=Callback::new(move |v: String| sua(i, |c| c.chu = v))/>
                    <ODong nhan="Từ tô nổi" gt=Signal::derive(move || c.with(|c| c.nhan.clone())) doi=Callback::new(move |v: String| sua(i, |c| c.nhan = v))/>
                </div>
                {move || (c.with(|c| c.bo_cuc == "so_lon" || !c.so.gt.is_empty())).then(|| view! { <div class="doi_o">
                    <ODong nhan="Con số" gt=Signal::derive(move || c.with(|c| c.so.gt.clone())) doi=Callback::new(move |v: String| sua(i, |c| c.so.gt = v))/>
                    <ODong nhan="Đơn vị" gt=Signal::derive(move || c.with(|c| c.so.dv.clone())) doi=Callback::new(move |v: String| sua(i, |c| c.so.dv = v))/>
                </div> })}
                <CacNguoi i c/>
                <details class="them_dd"><summary>"Máy quay, tiếng động, giọng riêng"</summary><Them i c/></details>
            }.into_any() } else { view! {
                <button class="gon" on:click=move |_| { s.chon.set(i); m().toi_canh(i) }>
                    <b>{i + 1}</b><span>{move || c.with(|c| if c.loi.trim().is_empty() { if c.chu.is_empty() { "(không lời)".to_string() } else { format!("(không lời) {}", c.chu) } } else { c.loi.clone() })}</span>
                    <i class=move || match tt.get() { Tt::Chua => "cham chua", Tt::Dang => "cham dang", _ => "cham" } title=move || if tt.get() == Tt::Chua { "Chưa có giọng" } else { "" }></i>
                </button>
            }.into_any() }}
        </article>
    }
}
fn viec(i: usize, a: &str) {
    let k = m();
    k.nho();
    let n = k.s.da.with_untracked(|d| d.canh.len());
    match a {
        "len" if i > 0 => {
            k.sua(|d| d.canh.swap(i, i - 1));
            k.s.chon.set(i - 1);
        }
        "xuong" if i + 1 < n => {
            k.sua(|d| d.canh.swap(i, i + 1));
            k.s.chon.set(i + 1);
        }
        "chep" => {
            k.sua(|d| {
                let c = d.canh[i].clone();
                d.canh.insert(i + 1, c);
            });
            k.s.chon.set(i + 1);
        }
        "xoa" => {
            k.sua(|d| {
                d.canh.remove(i);
            });
            k.s.chon.set(i.min(n.saturating_sub(2)));
            k.bao("Đã xoá cảnh. Bấm hoàn tác nếu lỡ tay");
        }
        _ => {}
    }
    let i = k.s.chon.get_untracked();
    spawn_local(async move {
        cho(450).await;
        if m().s.chon.get_untracked() == i {
            m().toi_canh(i)
        }
    });
}

/// Ô chữ một dòng có nhãn
#[component]
pub fn ODong(#[prop(into)] nhan: String, #[prop(into)] gt: Signal<String>, doi: Callback<String>) -> impl IntoView {
    view! { <label class="chon_o"><span>{nhan}</span><input type="text" autocomplete="off" prop:value=move || gt.get() on:focus=move |_| m().nho() on:input=move |e| doi.run(event_target_value(&e))/></label> }
}

/// Tình trạng giọng đọc của cảnh và nút nghe
#[component]
fn DongGiong(i: usize, tt: Memo<Tt>) -> impl IntoView {
    let s = m().s;
    let ma = format!("canh{i}");
    let k = ma.clone();
    view! {
        <div class="dong_giong">
            {move || match tt.get() {
                Tt::Co => { let (a, b) = (ma.clone(), ma.clone()); view! { <button class="nut nho_ co_net" on:click=move |_| { let da = s.da.get_untracked(); if s.nghe.with_untracked(|n| *n == a) { m().tat_nghe() } else if let Some(c) = m().clip_canh(&da, i) { let _ = m().nghe_song(&a, &c.du); } }>{move || if s.nghe.get() == b { view! { <Net ten="vuong"/><span>"Dừng"</span> }.into_any() } else { view! { <Net ten="loa"/><span>"Nghe câu này"</span> }.into_any() }}</button> }.into_any() }
                Tt::Dang => view! { <span class="phu">"Đang đọc câu này…"</span> }.into_any(),
                Tt::Chua => view! { <button class="nut nho_ co_net" on:click=move |_| { let k = m(); let _ = k.ctx(); spawn_local(async move { if let Err(e) = k.doc_canh(vec![i]).await { k.loi(e) } }) }><Net ten="loa"/><span>"Đọc câu này"</span></button> }.into_any(),
                Tt::KhongLoi => view! { <ThanhNghi i/> }.into_any(),
            }}
            {move || { let _ = &k; s.da.with(|d| d.canh.get(i).is_some_and(|c| c.am.starts_with("kho/"))).then(|| view! { <span class="phu">"giọng của bạn"</span> }) }}
        </div>
    }
}
/// Cảnh không lời thì chọn dài bao lâu
#[component]
fn ThanhNghi(i: usize) -> impl IntoView {
    let s = m().s;
    view! { <Truot nhan="Cảnh dài" tu=1.0 den=8.0 buoc=0.5 gt=Signal::derive(move || s.da.with(|d| d.canh.get(i).map_or(2.0, |c| c.nghi.max(1.0) as f64))) hien=|v| format!("{} giây", so_viet(v, 1)) doi=Callback::new(move |v: f64| sua(i, |c| c.nghi = v as f32))/> }
}

/// Các hình trong cảnh: bấm để đổi, có ô ghi nhãn và số
#[component]
fn HangHinh(i: usize, c: Memo<Canh>) -> impl IntoView {
    let s = m().s;
    let n = Memo::new(move |_| c.with(|c| c.hinh.len()));
    let co_so = Memo::new(move |_| c.with(|c| matches!(c.bo_cuc.as_str(), "bieu_do" | "duong_di" | "so_sanh")));
    view! {
        <div class="hinh">
            <For each=move || 0..n.get() key=|k| *k children=move |k| {
                let h = Memo::new(move |_| c.with(|c| c.hinh.get(k).cloned().unwrap_or_default()));
                view! {
                    <div class="mot_hinh">
                        <button class="nut_hinh" aria-label=move || format!("Đổi hình {}", loi::hinh::ten(&h.get().e)) on:click=move |_| s.hop.set(Hop::ChonHinh(i, Some(k)))><HinhNho ma=Signal::derive(move || h.get().e)/></button>
                        <input type="text" aria-label="Nhãn dưới hình" placeholder="nhãn" autocomplete="off" prop:value=move || h.get().chu on:focus=move |_| m().nho() on:input=move |e| { let v = event_target_value(&e); sua(i, |c| if let Some(h) = c.hinh.get_mut(k) { h.chu = v }) }/>
                        {move || co_so.get().then(|| view! { <input class="o_so" type="text" inputmode="decimal" aria-label="Số" placeholder="số" prop:value=move || { let g = h.get().gt; if g == 0.0 { String::new() } else { so_gon(g) } } on:change=move |e| { let v = loi::loi_van::doc_so(&event_target_value(&e)).unwrap_or(0.0); sua(i, |c| if let Some(h) = c.hinh.get_mut(k) { h.gt = v }) }/> })}
                        <button class="nut tron vuong" aria-label="Bỏ hình này" on:click=move |_| sua_nho(i, |c| { if k < c.hinh.len() { c.hinh.remove(k); } })><Net ten="dong"/></button>
                    </div>
                }
            }/>
            {move || (n.get() < 6).then(|| view! { <button class="nut nho_ co_net" on:click=move |_| s.hop.set(Hop::ChonHinh(i, None))><Net ten="them"/><span>"Thêm hình"</span></button> })}
        </div>
    }
}
fn so_gon(v: f32) -> String {
    if v.fract() == 0.0 {
        format!("{v:.0}")
    } else {
        format!("{v}").replace('.', ",")
    }
}

/// Nhân vật có mặt trong cảnh
#[component]
fn CacNguoi(i: usize, c: Memo<Canh>) -> impl IntoView {
    let s = m().s;
    let n = Memo::new(move |_| c.with(|c| c.nguoi.len()));
    let dv =
        Memo::new(move |_| s.da.with(|d| d.nhan_vat.iter().map(|n| (n.ma.clone(), n.ten.clone())).collect::<Vec<_>>()));
    view! {
        <div class="nguoi">
            <For each=move || 0..n.get() key=|k| *k children=move |k| {
                let p = Memo::new(move |_| c.with(|c| c.nguoi.get(k).cloned().unwrap_or_default()));
                let sua_p = move |f: fn(&mut NguoiDat, String), v: String| sua_nho(i, |c| if let Some(p) = c.nguoi.get_mut(k) { f(p, v) });
                view! {
                    <div class="mot_nguoi">
                        {move || (dv.with(|v| v.len()) > 0).then(|| view! { <Chon nhan="Ai" ds=ds_rong("Nhân vật chính", dv.get()) gt=Signal::derive(move || p.get().ai) doi=Callback::new(move |v| sua_p(|p, v| p.ai = v, v))/> })}
                        <Chon nhan="Đang làm gì" ds=ds(nguoi::TEN_DANG) gt=Signal::derive(move || p.get().dang) doi=Callback::new(move |v| sua_p(|p, v| p.dang = v, v))/>
                        <Chon nhan="Nét mặt" ds=ds(nguoi::TEN_MAT) gt=Signal::derive(move || p.get().mat) doi=Callback::new(move |v| sua_p(|p, v| p.mat = v, v))/>
                        <button class="nut tron vuong" aria-label="Bỏ người này" on:click=move |_| sua_nho(i, |c| { if k < c.nguoi.len() { c.nguoi.remove(k); } })><Net ten="dong"/></button>
                    </div>
                }
            }/>
            {move || (n.get() < 3).then(|| view! { <button class="nut nho_ co_net" on:click=move |_| sua_nho(i, |c| c.nguoi.push(NguoiDat { dang: "dung".into(), mat: "vui".into(), noi: if c.nguoi.is_empty() { "1".into() } else { String::new() }, ..Default::default() }))><Net ten="nguoi"/><span>"Thêm người"</span></button> })}
        </div>
    }
}

/// Những lựa chọn ít dùng
#[component]
fn Them(i: usize, c: Memo<Canh>) -> impl IntoView {
    let s = m().s;
    let tep = NodeRef::<html::Input>::new();
    let tieng: Vec<(String, String)> = m().tieng_ten.borrow().clone();
    let dau =
        move || c.with(|c| c.tieng.split(',').next().unwrap_or("").split('@').next().unwrap_or("").trim().to_string());
    let k = format!("tieng{i}");
    let k2 = k.clone();
    view! {
        <div class="doi_o">
            <Chon nhan="Máy quay" ds=ds(MAY_QUAY) gt=Signal::derive(move || c.with(|c| c.may_quay.clone())) doi=Callback::new(move |v: String| sua_nho(i, |c| c.may_quay = v))/>
            <Chon nhan="Tiếng động" ds=ds_rong("Tự chọn theo cảnh", tieng) gt=Signal::derive(dau) doi=Callback::new(move |v: String| sua_nho(i, |c| c.tieng = v))/>
        </div>
        {move || { let d = dau(); let (k, k2) = (k.clone(), k2.clone()); (!d.is_empty()).then(|| view! { <button class="nut nho_ co_net" on:click=move |_| m().nghe_tep(k.clone(), format!("tieng/{d}.mp3"))><Net ten="loa"/><span>{move || if s.nghe.get() == k2 { "Dừng" } else { "Nghe tiếng này" }}</span></button> }) }}
        <Chon nhan="Ai đọc câu này" ds=ds_rong("Giọng chung của video", s.da.with_untracked(|d| d.nhan_vat.iter().map(|n| (n.ma.clone(), n.ten.clone())).collect())) gt=Signal::derive(move || c.with(|c| c.vai.clone())) doi=Callback::new(move |v: String| sua_nho(i, |c| c.vai = v))/>
        <button class="nut nho_ co_net tren" on:click=move |_| if let Some(t) = tep.get_untracked() { t.click() }><Net ten="tai_len"/><span>"Dùng tệp giọng riêng cho cảnh này"</span></button>
        <input node_ref=tep type="file" accept="audio/*,.mp3,.wav,.m4a,.ogg,.flac" hidden on:change=move |_| if let Some(t) = tep.get_untracked() { if let Some(f) = t.files().and_then(|f| f.get(0)) { spawn_local(async move { let r = async { let (ten, b) = nhap::doc_tep(&f).await?; m().giong_mot_canh(i, &ten, &b).await }.await; if let Err(e) = r { m().loi(e) } }) } t.set_value(""); }/>
        {move || c.with(|c| c.am.starts_with("kho/")).then(|| view! { <CatGiong i c/> })}
    }
}
/// Kéo lại chỗ cắt của tệp giọng khi app chia lệch
#[component]
fn CatGiong(i: usize, c: Memo<Canh>) -> impl IntoView {
    let doan = move || c.with(|c| c.tep_am().map(|(_, a, b)| (a as f64, b as f64)).unwrap_or((0.0, 1.0)));
    let dat = move |a: f64, b: f64| {
        sua(i, |c| {
            if let Some((t, _, _)) = c.tep_am() {
                c.am = format!("{t}@{:.2}-{:.2}", a.max(0.0), b.max(a + 0.3));
            }
        })
    };
    view! {
        <div class="cat_giong"><p class="phu">"Đoạn giọng của cảnh này trong tệp. Nghe bị cụt hoặc lẫn câu khác thì chỉnh:"</p>
            <div class="hang"><span>"Bắt đầu"</span><button class="nut nho_" on:click=move |_| { let (a, b) = doan(); dat(a - 0.2, b) }>"Sớm hơn"</button><button class="nut nho_" on:click=move |_| { let (a, b) = doan(); dat(a + 0.2, b) }>"Muộn hơn"</button></div>
            <div class="hang"><span>"Kết thúc"</span><button class="nut nho_" on:click=move |_| { let (a, b) = doan(); dat(a, b - 0.2) }>"Sớm hơn"</button><button class="nut nho_" on:click=move |_| { let (a, b) = doan(); dat(a, b + 0.2) }>"Muộn hơn"</button></div>
            <button class="nut nho_" on:click=move |_| sua_nho(i, |c| c.am.clear())>"Bỏ, dùng giọng của app"</button>
        </div>
    }
}
