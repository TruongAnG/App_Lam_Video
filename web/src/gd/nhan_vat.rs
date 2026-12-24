//! Ngăn "Nhân vật": nhờ AI tạo mới, vẽ lại từ ảnh, chỉnh tay, cất để dùng lại.
use super::{canh::ODong, chung::*};
use crate::{
    ai, du_lieu as dl,
    js::*,
    may::{dan, m},
    nhap,
    tro_ly::{bo_nhan_vat, cat_nhan_vat},
};
use leptos::{html, prelude::*};
use loi::{
    canh::*,
    nguoi::{NhanVat, TEN_AO, TEN_KINH, TEN_MU, TEN_TOC},
};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen_futures::spawn_local;

/// Việc tạo nhân vật đang dở; giữ ngoài ngăn để chuyển ngăn không mất
#[derive(Clone, Default, PartialEq)]
pub struct NvMoi {
    pub ta: String,
    pub anh: String,
    pub dang: bool,
    pub kq: Option<NhanVat>,
    pub loi: String,
}
thread_local! { static ANH: RefCell<Option<web_sys::Blob>> = const { RefCell::new(None) }; }

/// Hình xem trước một nhân vật, vẽ bằng đúng kiểu hình đang chọn
#[component]
pub fn HinhNguoi(#[prop(into)] nv: Signal<NhanVat>) -> impl IntoView {
    let s = m().s;
    let r = NodeRef::<html::Canvas>::new();
    let k = Memo::new(move |_| s.da.with(|d| d.kieu.clone()));
    let lan = Rc::new(std::cell::Cell::new(0u32));
    Effect::new(move |_| {
        let (nv, kieu) = (nv.get(), k.get());
        if !s.san.get() {
            return;
        }
        let Some(c) = r.get() else { return };
        lan.set(lan.get() + 1);
        let (l, lan) = (lan.get(), lan.clone());
        spawn_local(async move {
            cho(90).await;
            if lan.get() != l {
                return;
            }
            let da = DuAn {
                kieu,
                khung: "1:1".into(),
                phu_de: false,
                canh: vec![Canh {
                    bo_cuc: "nhan_vat".into(),
                    boi_canh: "tron".into(),
                    may_quay: "dung".into(),
                    nghi: 6.0,
                    nguoi: vec![NguoiDat {
                        ai: nv.ma.clone(),
                        dang: "vay".into(),
                        mat: "vui".into(),
                        ..Default::default()
                    }],
                    ..Default::default()
                }],
                nhan_vat: vec![nv],
                ..Default::default()
            };
            if let Some(a) = m().anh_mot(&da, 320, 320, 2.4).await {
                if lan.get() == l {
                    dan(&c, &a);
                }
            }
        });
    });
    view! { <canvas class="hinh_nguoi" node_ref=r width="320" height="320" aria-hidden="true"></canvas> }
}

#[component]
pub fn NganNhanVat() -> impl IntoView {
    let s = m().s;
    let ma = Memo::new(move |_| s.da.with(|d| d.nhan_vat.iter().map(|n| n.ma.clone()).collect::<Vec<_>>()));
    let chon = RwSignal::new(None::<String>);
    let bo = RwSignal::new(Vec::<NhanVat>::new());
    spawn_local(async move { bo.set(bo_nhan_vat().await) });
    view! {
        <TaoMoi bo/>
        <h2 class="tua nho_h">"Trong video này"</h2>
        {move || if ma.with(|v| v.is_empty()) { view! { <p class="phu">"Video đang dùng nhân vật mặc định của kiểu hình. Tạo nhân vật ở trên, hoặc "<button class="chu_bam" on:click=move |_| { let n = tu_tay(); let k = n.ma.clone(); m().dung_nhan_vat(n, true); chon.set(Some(k)) }>"tự chọn tóc, áo, mũ"</button>"."</p> }.into_any() } else { ().into_any() }}
        <div class="ds_nv">
            <For each=move || ma.get() key=|k| k.clone() children=move |k| {
                let (k1, k2, k3) = (k.clone(), k.clone(), k.clone());
                let nv = Memo::new(move |_| s.da.with(|d| d.nhan_vat.iter().find(|n| n.ma == k1).cloned().unwrap_or_default()));
                view! { <button class="mot_nv" aria-pressed=move || (chon.get().as_ref() == Some(&k2)).to_string() on:click=move |_| { let k = Some(k3.clone()); chon.set(if chon.get_untracked() == k { None } else { k }) }><HinhNguoi nv/><b>{move || nv.get().ten}</b></button> }
            }/>
        </div>
        {move || chon.get().filter(|k| ma.with(|v| v.contains(k))).map(|k| view! { <Sua ma=k chon bo/> })}
        {move || (!bo.with(|b| b.is_empty())).then(|| view! {
            <h2 class="tua nho_h">"Bộ nhân vật của bạn"</h2>
            <div class="ds_nv">{bo.get().into_iter().map(|n| { let (a, b, c) = (n.clone(), n.clone(), n.ma.clone()); view! {
                <div class="mot_nv"><HinhNguoi nv=Signal::derive(move || a.clone())/><b>{n.ten.clone()}</b>
                    <div class="hang"><button class="nut nho_" on:click=move |_| { m().dung_nhan_vat(b.clone(), false); m().bao(format!("Đã đưa {} vào video", b.ten)) }>"Đưa vào video"</button><button class="nut nho_ vuong" aria-label="Xoá khỏi bộ" on:click=move |_| { let c = c.clone(); bo.update(|b| b.retain(|x| x.ma != c)); m().sua_de(|d| d.nv.retain(|x| x.ma != c)); luu_bo(bo) }><Net ten="xoa"/></button></div>
                </div>
            } }).collect_view()}</div>
        })}
    }
}
fn luu_bo(bo: RwSignal<Vec<NhanVat>>) {
    let v = bo.get_untracked();
    spawn_local(async move { cat_nhan_vat(&v).await })
}
fn cat(bo: RwSignal<Vec<NhanVat>>, n: NhanVat) {
    bo.update(|b| {
        b.retain(|x| x.ma != n.ma);
        b.insert(0, n);
        b.truncate(40);
    });
    luu_bo(bo)
}
/// Nhân vật trống để tự chọn
fn tu_tay() -> NhanVat {
    let mut n = loi::san::do_san(loi::kieu::lay(&m().s.da.with_untracked(|d| d.kieu.clone())), 0);
    n.ma = format!("nv{}", js_sys::Date::now() as u64 % 1_000_000);
    n.ten = "Nhân vật của tôi".into();
    n
}

/// Nhờ AI tạo nhân vật từ lời tả hoặc từ ảnh
#[component]
fn TaoMoi(bo: RwSignal<Vec<NhanVat>>) -> impl IntoView {
    let s = m().s;
    let mo = s.nv_moi;
    let tep = NodeRef::<html::Input>::new();
    let nhan = move |f: web_sys::File| {
        spawn_local(async move {
            match nhap::anh_cho_ai(&f).await {
                Ok((b, u)) => {
                    ANH.with(|a| *a.borrow_mut() = Some(b));
                    mo.update(|x| x.anh = u)
                }
                Err(e) => m().loi(e),
            }
        })
    };
    let ve = move || {
        if mo.with_untracked(|x| x.dang) {
            return;
        }
        mo.update(|x| {
            x.dang = true;
            x.loi.clear()
        });
        let ta = mo.with_untracked(|x| x.ta.clone());
        let anh = ANH.with(|a| a.borrow().clone());
        spawn_local(async move {
            let r = m().tao_nhan_vat(&ta, anh).await;
            mo.update(|x| {
                x.dang = false;
                match r {
                    Ok(n) => x.kq = Some(n),
                    Err(e) => x.loi = e.chu,
                }
            })
        });
    };
    let trong = move || mo.with(|x| x.ta.trim().is_empty() && x.anh.is_empty());
    view! {
        <div class="o">
            <label for="ta_nv">"Tạo nhân vật mới"</label>
            <textarea id="ta_nv" rows="2" placeholder="Tả nhân vật bạn muốn. Ví dụ: chú trâu đeo kính, mặc áo dài, hay cười" prop:value=move || mo.with(|x| x.ta.clone()) on:input=move |e| { let v = event_target_value(&e); mo.update(|x| x.ta = v) }></textarea>
            <div class="hang_anh">
                {move || { let u = mo.with(|x| x.anh.clone()); (!u.is_empty()).then(|| view! { <figure><img src=u alt="Ảnh bạn đưa"/><button class="nut vuong nho_" aria-label="Bỏ ảnh" on:click=move |_| { ANH.with(|a| *a.borrow_mut() = None); mo.update(|x| x.anh.clear()) }><Net ten="dong"/></button></figure> }) }}
                <button class="nut nho_ co_net" on:click=move |_| if let Some(t) = tep.get_untracked() { t.click() }><Net ten="anh"/><span>"Đưa ảnh vào, AI vẽ lại theo kiểu hình"</span></button>
                <input node_ref=tep type="file" accept="image/png,image/jpeg,image/webp" hidden on:change=move |_| if let Some(t) = tep.get_untracked() { if let Some(f) = t.files().and_then(|f| f.get(0)) { nhan(f) } t.set_value(""); }/>
            </div>
            <button class="nut chinh tren" disabled=move || trong() || mo.with(|x| x.dang) || !matches!(ai::co_ai(), ai::CoAi::Co { .. }) on:click=move |_| ve()>{move || if mo.with(|x| x.dang) { "Đang vẽ, chừng nửa phút…" } else { "Vẽ nhân vật" }}</button>
            {move || (ai::co_ai() == ai::CoAi::Khong).then(|| view! { <p class="phu duoi">"Phần này cần mở app trong claude.ai. Bạn vẫn tự chọn tóc, áo, mũ được ở dưới."</p> })}
            {move || { let l = mo.with(|x| x.loi.clone()); (!l.is_empty()).then(|| view! { <p class="chu_loi" role="alert">{l}</p> }) }}
        </div>
        {move || mo.with(|x| x.kq.clone()).map(|n| { let (a, b, c) = (n.clone(), n.clone(), n.clone()); view! {
            <div class="nv_moi">
                <HinhNguoi nv=Signal::derive(move || a.clone())/>
                <div><b>{n.ten.clone()}</b><p class="phu">{n.ta.clone()}</p>
                    <div class="hang gon_">
                        <button class="nut chinh nho_" on:click=move |_| { m().dung_nhan_vat(b.clone(), true); cat(bo, b.clone()); let n = b.clone(); m().sua_de(|d| { d.nv.retain(|x| x.ma != n.ma); d.nv.push(n) }); mo.update(|x| { x.kq = None; x.ta.clear(); x.anh.clear() }); ANH.with(|a| *a.borrow_mut() = None); m().bao("Đã đưa vào video này, và dùng luôn cho video sau") }>"Dùng nhân vật này"</button>
                        <button class="nut nho_" on:click=move |_| { cat(bo, c.clone()); mo.update(|x| x.kq = None); m().bao("Đã cất vào bộ nhân vật của bạn") }>"Cất để dành"</button>
                        <button class="nut nho_" disabled=move || mo.with(|x| x.dang) on:click=move |_| ve()>"Vẽ lại"</button>
                    </div>
                </div>
            </div>
        } })}
    }
}

/// Chỉnh tay một nhân vật trong video
#[component]
fn Sua(ma: String, chon: RwSignal<Option<String>>, bo: RwSignal<Vec<NhanVat>>) -> impl IntoView {
    let s = m().s;
    let ma = StoredValue::new(ma);
    let nv = Memo::new(move |_| {
        s.da.with(|d| ma.with_value(|k| d.nhan_vat.iter().find(|n| n.ma == *k).cloned()).unwrap_or_default())
    });
    let dat = move |f: fn(&mut NhanVat, String), v: String| {
        m().sua(|d| {
            if let Some(n) = ma.with_value(|k| d.nhan_vat.iter_mut().find(|n| n.ma == *k)) {
                f(n, v)
            }
        })
    };
    let chon_ = move |nhan: &'static str,
                      v: &'static [(&'static str, &'static str)],
                      lay: fn(&NhanVat) -> String,
                      f: fn(&mut NhanVat, String)| view! { <Chon nhan ds=ds(v) gt=Signal::derive(move || nv.with(lay)) doi=Callback::new(move |v| { m().nho(); dat(f, v) })/> };
    let mau = move |nhan: &'static str, san: &'static str, lay: fn(&NhanVat) -> String, f: fn(&mut NhanVat, String)| view! { <label class="o_mau"><input type="color" prop:value=move || { let v = nv.with(lay); if v.len() == 7 { v } else { san.to_string() } } on:pointerdown=move |_| m().nho() on:input=move |e| dat(f, event_target_value(&e))/><span>{nhan}</span></label> };
    let ngu = s.da.with_untracked(|d| d.ngu.clone());
    view! {
        <div class="sua_nv">
            <ODong nhan="Tên" gt=Signal::derive(move || nv.with(|n| n.ten.clone())) doi=Callback::new(move |v| dat(|n, v| n.ten = v, v))/>
            <div class="doi_o">{chon_("Tóc", TEN_TOC, |n| n.toc.clone(), |n, v| n.toc = v)}{chon_("Mũ", TEN_MU, |n| n.mu.clone(), |n, v| n.mu = v)}</div>
            <div class="doi_o">{chon_("Áo", TEN_AO, |n| n.kieu_ao.clone(), |n, v| n.kieu_ao = v)}{chon_("Kính", TEN_KINH, |n| n.kinh.clone(), |n, v| n.kinh = v)}</div>
            <div class="hang_mau">{mau("Áo", "#3f7fd0", |n| n.ao.clone(), |n, v| n.ao = v)}{mau("Tóc", "#3a2a26", |n| n.mau_toc.clone(), |n, v| n.mau_toc = v)}{mau("Mũ", "#d84a3a", |n| n.mau_mu.clone(), |n, v| n.mau_mu = v)}{mau("Mặt", "#ffe2c9", |n| n.da.clone(), |n, v| n.da = v)}</div>
            <Tick nhan="Có râu" gt=Signal::derive(move || nv.with(|n| n.rau)) doi=Callback::new(move |v: bool| dat(|n, v| n.rau = v == "1", if v { "1".into() } else { String::new() }))/>
            <Truot nhan="Cỡ người" tu=0.6 den=1.4 buoc=0.05 gt=Signal::derive(move || nv.with(|n| if n.co <= 0.0 { 1.0 } else { n.co as f64 })) hien=|v| format!("{:.0}%", v * 100.0) doi=Callback::new(move |v: f64| dat(|n, v| n.co = v.parse().unwrap_or(1.0), v.to_string()))/>
            <Chon nhan="Giọng riêng khi nói" ds=ds_rong("Giọng chung của video", dl::ds_giong(&ngu).iter().map(|g| (g.ma.to_string(), format!("{}, {}", g.ten, g.ta))).collect()) gt=Signal::derive(move || nv.with(|n| n.giong.clone())) doi=Callback::new(move |v| { m().nho(); dat(|n, v| n.giong = v, v) })/>
            <div class="hang gon_">
                <button class="nut nho_" on:click=move |_| m().dung_nhan_vat(nv.get_untracked(), true)>"Đặt làm nhân vật chính"</button>
                <button class="nut nho_" on:click=move |_| { cat(bo, nv.get_untracked()); m().bao("Đã cất vào bộ nhân vật của bạn") }>"Cất để dành"</button>
                <button class="nut nho_" on:click=move |_| { m().nho(); chon.set(None); m().sua(|d| ma.with_value(|k| d.nhan_vat.retain(|n| n.ma != *k))) }>"Bỏ khỏi video"</button>
            </div>
        </div>
    }
}
