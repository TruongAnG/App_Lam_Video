//! Ngăn "Nội dung": gõ đề tài, đưa tư liệu, chọn định dạng rồi bấm làm.
use super::{chung::*, lam::DangLam};
use crate::{
    ai::CoAi,
    du_lieu as dl,
    may::{m, Hop},
    nhap,
};
use leptos::{html, prelude::*};
use loi::{canh::HinhRieng, kieu, loi_van};
use std::collections::HashMap;
use wasm_bindgen_futures::spawn_local;

#[component]
pub fn NoiDung() -> impl IntoView {
    let s = m().s;
    let dang = Memo::new(move |_| s.lam.with(|l| l.is_some()));
    view! { {move || if dang.get() { view! { <DangLam/> }.into_any() } else { view! { <DeBai/> }.into_any() }} }
}

#[component]
fn DeBai() -> impl IntoView {
    let s = m().s;
    let de = s.de;
    let co_tl = de.with_untracked(|d| !d.tu_lieu.trim().is_empty() || !d.anh.is_empty());
    view! {
        {move || s.do_dang.get().filter(|x| s.da.with(|d| d.ma != x.ma)).map(|x| { let ma = x.ma.clone(); view! {
            <div class="lam_do"><p><b>"Đang làm dở: "</b>{x.ten.clone()}</p><button class="nut nho_" on:click=move |_| { let ma = ma.clone(); s.do_dang.set(None); spawn_local(async move { match crate::du_an::doc(&ma).await { Ok(d) => m().mo_du_an(d), Err(e) => m().loi(e) } }) }>"Mở lại"</button></div>
        } })}
        <div class="o">
            <label for="de">"Video nói về gì?"</label>
            <textarea id="de" rows="3" placeholder="Gõ một câu là đủ. Ví dụ: vì sao mèo hay gạt đồ xuống đất?" prop:value=move || de.with(|d| d.y.clone()) on:input=move |e| { let v = event_target_value(&e); m().sua_de(|d| d.y = v) }></textarea>
        </div>
        <TuLieu mo=co_tl/>
        <div class="nhom_tick">
            <Tick nhan="Tìm thêm thông tin trên mạng" gt=Signal::derive(move || de.with(|d| d.tim)) doi=Callback::new(move |v| m().sua_de(|d| { d.tim = v; if !v { d.moi = false } }))/>
            {move || de.with(|d| d.tim).then(|| view! { <Tick nhan="Chỉ lấy chuyện trong 30 ngày qua" gt=Signal::derive(move || de.with(|d| d.moi)) doi=Callback::new(move |v| m().sua_de(|d| d.moi = v))/> })}
        </div>
        <ChonDinhDang/>
        <KieuDangDung/>
        <div class="o"><div class="ten">"Thứ tiếng"</div><ChonNgu chon=Signal::derive(move || de.with(|d| d.ngu.clone())) doi=Callback::new(move |v: String| m().sua_de(|d| d.ngu = v))/></div>
        <div class="o"><div class="ten">"Khung hình"</div>
            <Chia nhan="Khung hình" ds=dl::KHUNG.iter().map(|k| (k.0.to_string(), k.1.to_string())).collect() chon=Signal::derive(move || s.da.with(|d| d.khung.clone())) doi=Callback::new(move |v: String| { m().nho(); m().sua_vo(|d| d.khung = v) })/>
            <p class="phu duoi">{move || dl::KHUNG.iter().find(|k| s.da.with(|d| d.khung == k.0)).map(|k| format!("Hợp với {}", k.2))}</p>
        </div>
        <div class="o"><Chon nhan="Độ dài" ds=dl::DAI.iter().map(|d| (d.0.to_string(), d.1.to_string())).collect() gt=Signal::derive(move || de.with(|d| d.dai.to_string())) doi=Callback::new(move |v: String| if let Ok(n) = v.parse() { m().sua_de(|d| d.dai = n) })/></div>
        <NhanVatChinh/>
        <ChuyenMuc/>
        <HoiAiKhac/>
    }
}

/// Tư liệu người dùng đưa: chữ, tệp, ảnh
#[component]
fn TuLieu(mo: bool) -> impl IntoView {
    let s = m().s;
    let de = s.de;
    let tep = NodeRef::<html::Input>::new();
    let keo = RwSignal::new(false);
    let nhan = move |ds: Vec<web_sys::File>| {
        spawn_local(async move {
            for f in ds {
                let anh = f.type_().starts_with("image/");
                let r = if anh {
                    m().them_anh(&f).await.map(|h| m().sua_de(|d| d.anh.push(h)))
                } else {
                    nhap::doc_chu(&f).await.map(|t| {
                        m().sua_de(|d| {
                            if !d.tu_lieu.trim().is_empty() {
                                d.tu_lieu.push_str("\n\n");
                            }
                            d.tu_lieu.push_str(t.trim());
                        })
                    })
                };
                if let Err(e) = r {
                    m().loi(e);
                }
            }
            // ảnh vừa cất cần nạp để hiện hình nhỏ
            let mut d = m().s.da.get_untracked();
            d.rieng = de.with_untracked(|d| d.anh.clone());
            m().nap_rieng(&d).await;
        })
    };
    Effect::new(move |_| {
        let v = de.with_untracked(|d| d.anh.clone());
        if !v.is_empty() {
            spawn_local(async move {
                let d = loi::canh::DuAn { rieng: v, ..Default::default() };
                m().nap_rieng(&d).await;
            });
        }
    });
    view! {
        <details class="gap" open=mo>
            <summary>"Tư liệu của bạn"<span>{move || de.with(|d| { let n = d.tu_lieu.split_whitespace().count(); match (n, d.anh.len()) { (0, 0) => "không bắt buộc".to_string(), (n, 0) => format!("{n} chữ"), (0, a) => format!("{a} ảnh"), (n, a) => format!("{n} chữ, {a} ảnh") } })}</span></summary>
            <div class="trong">
                <textarea rows="6" aria-label="Tư liệu của bạn" placeholder=move || if s.noi.with(|n| n.is_some()) { "Dán bài viết, ghi chú, kịch bản có sẵn, hoặc link để AI tự mở đọc…" } else { "Dán bài viết, ghi chú, kịch bản có sẵn, kết quả tìm được ở nơi khác…" } prop:value=move || de.with(|d| d.tu_lieu.clone()) on:input=move |e| { let v = event_target_value(&e); m().sua_de(|d| d.tu_lieu = v) }></textarea>
                <div class="tha" class:keo=move || keo.get() on:dragover=move |e| { e.prevent_default(); keo.set(true) } on:dragleave=move |_| keo.set(false)
                    on:drop=move |e| { e.prevent_default(); keo.set(false); if let Some(f) = e.data_transfer().and_then(|d| d.files()) { nhan(nhap::ds_tep(&f)) } }>
                    <button class="nut nho_ co_net" on:click=move |_| if let Some(t) = tep.get_untracked() { t.click() }><Net ten="tai_len"/><span>"Chọn tệp chữ hoặc ảnh"</span></button>
                    <p class="phu">"hoặc thả vào đây. Nhận txt, md, srt, png, jpg, webp"</p>
                    <input node_ref=tep type="file" multiple accept=".txt,.md,.srt,.vtt,image/png,image/jpeg,image/webp" hidden on:change=move |_| if let Some(t) = tep.get_untracked() { if let Some(f) = t.files() { nhan(nhap::ds_tep(&f)) } t.set_value(""); }/>
                </div>
                {move || { let v = de.with(|d| d.anh.clone()); (!v.is_empty()).then(|| view! { <div class="hang_anh">{v.into_iter().map(|a: HinhRieng| { let ma = a.ma.clone(); view! { <figure><HinhNho ma=a.ma.clone() co=120/><button class="nut vuong nho_" aria-label=format!("Bỏ ảnh {}", a.ten) on:click=move |_| { let ma = ma.clone(); m().sua_de(|d| d.anh.retain(|x| x.ma != ma)) }><Net ten="dong"/></button></figure> } }).collect_view()}</div> }) }}
                {move || de.with(|d| !d.tu_lieu.trim().is_empty()).then(|| view! {
                    <div class="ten tren">"Dùng tư liệu này thế nào?"</div>
                    <Chia nhan="Cách dùng tư liệu" ds=ds(&[("viet_lai", "Viết lại cho hay"), ("giu", "Giữ nguyên lời"), ("y", "Chỉ lấy ý")]) chon=Signal::derive(move || de.with(|d| d.cach.clone())) doi=Callback::new(move |v: String| m().sua_de(|d| d.cach = v))/>
                })}
            </div>
        </details>
    }
}

/// Bảy định dạng dùng chung, vài công thức lấy từ các repo, và lựa chọn để AI tự chọn
#[component]
fn ChonDinhDang() -> impl IntoView {
    let de = m().s.de;
    let nut = move |ma: &'static str, ten: &'static str| view! { <button type="button" aria-pressed=move || de.with(|d| d.dinh_dang == ma).to_string() on:click=move |_| m().sua_de(|d| d.dinh_dang = ma.into())>{ten}</button> };
    view! {
        <div class="o">
            <div class="ten">"Định dạng"</div>
            <div class="chon_nho" role="group" aria-label="Định dạng nội dung">
                {nut("", "Để AI chọn")}
                {dl::DINH_DANG.iter().map(|d| nut(d.ma, d.ten)).collect_view()}
            </div>
            <details class="them_dd" open=move || de.with(|d| dl::DINH_DANG_THEM.iter().any(|x| x.ma == d.dinh_dang))><summary>"Công thức khác"</summary>
                <div class="chon_nho" role="group" aria-label="Công thức khác">{dl::DINH_DANG_THEM.iter().map(|d| nut(d.ma, d.ten)).collect_view()}</div>
            </details>
            <p class="phu duoi">{move || de.with(|d| match dl::dinh_dang(&d.dinh_dang) { None => "AI đọc đề tài, chọn định dạng hợp nhất và nói rõ vì sao. Bạn đổi lại lúc nào cũng được.".to_string(), Some(x) => format!("{}. Ví dụ: {}", x.muc_tieu, x.vi_du) })}</p>
        </div>
    }
}

#[component]
fn KieuDangDung() -> impl IntoView {
    let s = m().s;
    let k = Memo::new(move |_| s.da.with(|d| d.kieu.clone()));
    view! {
        <div class="o">
            <div class="ten">"Kiểu hình"</div>
            <button class="the_kieu" on:click=move |_| s.hop.set(Hop::KieuHinh)>
                {move || { let k = kieu::lay(&k.get()); view! { <img src=format!("mau/{}.jpg", k.ma) alt="" loading="lazy" decoding="async"/><span><b>{k.ten}</b><small>{k.ta}</small></span> } }}
                <em>"Đổi"</em>
            </button>
            <Tick nhan="Để AI chọn kiểu hình hợp với đề tài" gt=Signal::derive(move || s.de.with(|d| d.tu_chon_kieu)) doi=Callback::new(move |v| m().sua_de(|d| d.tu_chon_kieu = v))/>
        </div>
    }
}

/// Ba thứ tiếng chính thành nút, các thứ tiếng khác nằm trong ô chọn
#[component]
pub fn ChonNgu(#[prop(into)] chon: Signal<String>, doi: Callback<String>) -> impl IntoView {
    let khac = move || chon.with(|c| dl::NGU[3..].iter().any(|n| n.0 == c));
    view! {
        <Chia nhan="Thứ tiếng" ds=dl::NGU[..3].iter().map(|n| (n.0.to_string(), n.1.to_string())).collect() chon doi/>
        <div class="duoi"><Chon nhan="Tiếng khác" ds=ds_rong("Không", dl::NGU[3..].iter().map(|n| (n.0.to_string(), n.1.to_string())).collect()) gt=Signal::derive(move || if khac() { chon.get() } else { String::new() }) doi=Callback::new(move |v: String| doi.run(if v.is_empty() { "vi".into() } else { v }))/></div>
    }
}

/// Nhân vật người dùng muốn dùng cho video sắp làm
#[component]
fn NhanVatChinh() -> impl IntoView {
    let s = m().s;
    let bo = RwSignal::new(Vec::new());
    spawn_local(async move { bo.set(crate::tro_ly::bo_nhan_vat().await) });
    view! {
        {move || (!bo.with(|b: &Vec<loi::nguoi::NhanVat>| b.is_empty()) || s.de.with(|d| !d.nv.is_empty())).then(|| view! {
            <div class="o"><div class="ten">"Nhân vật"</div>
                <div class="chon_nho" role="group" aria-label="Nhân vật trong video">
                    <button type="button" aria-pressed=move || s.de.with(|d| d.nv.is_empty()).to_string() on:click=move |_| m().sua_de(|d| d.nv.clear())>"Để AI chọn"</button>
                    {bo.get().into_iter().map(|n| { let (a, b) = (n.ma.clone(), n.clone()); view! { <button type="button" aria-pressed=move || s.de.with(|d| d.nv.iter().any(|x| x.ma == a)).to_string() on:click=move |_| { let n = b.clone(); m().sua_de(|d| if d.nv.iter().any(|x| x.ma == n.ma) { d.nv.retain(|x| x.ma != n.ma) } else { d.nv.push(n) }) }>{n.ten}</button> } }).collect_view()}
                </div>
            </div>
        })}
    }
}

/// Chuyên mục: app nhớ định dạng của các video trước để không lặp lại
#[component]
fn ChuyenMuc() -> impl IntoView {
    let de = m().s.de;
    let cu = RwSignal::new(HashMap::<String, Vec<(String, String)>>::new());
    spawn_local(async move {
        if let Ok(v) = crate::du_an::ds().await {
            let mut h: HashMap<String, Vec<(String, String)>> = HashMap::new();
            for x in v {
                let c = x.chuyen_muc.trim().to_string();
                if !c.is_empty() {
                    h.entry(c)
                        .or_default()
                        .push((x.ten, dl::dinh_dang(&x.dinh_dang).map_or("tự do", |d| d.ten).to_string()));
                }
            }
            cu.set(h);
        }
    });
    view! {
        <div class="o">
            <label for="cm">"Chuyên mục " <span class="phu">"(không bắt buộc)"</span></label>
            <input id="cm" type="text" list="ds_cm" autocomplete="off" placeholder="Ví dụ: Chuyện tiền bạc" prop:value=move || de.with(|d| d.chuyen_muc.clone()) on:input=move |e| { let v = event_target_value(&e); m().sua_de(|d| d.chuyen_muc = v) }/>
            <datalist id="ds_cm">{move || { let mut v: Vec<String> = cu.with(|c| c.keys().cloned().collect()); v.sort(); v.into_iter().map(|k| view! { <option value=k></option> }).collect_view() }}</datalist>
            <p class="phu duoi">{move || { let c = de.with(|d| d.chuyen_muc.trim().to_lowercase()); let v = cu.with(|h| h.iter().find(|(k, _)| k.to_lowercase() == c).map(|(_, v)| v.clone())); match v { Some(v) if !c.is_empty() => format!("Gần đây: {}. AI sẽ tránh lặp lại định dạng.", v.iter().take(3).map(|(t, d)| format!("«{t}» ({d})")).collect::<Vec<_>>().join(", ")), _ => "Ghi cùng một tên cho các video cùng loại, AI sẽ đổi cách kể để không lặp lại.".into() } }}</p>
        </div>
    }
}

/// Mang câu hỏi sang AI khác, dán câu trả lời về
#[component]
fn HoiAiKhac() -> impl IntoView {
    let de = m().s.de;
    view! {
        <details class="gap" open=de.with_untracked(|d| !d.y_khac.trim().is_empty())>
            <summary>"Hỏi thêm AI khác"<span>{move || if de.with(|d| d.y_khac.trim().is_empty()) { "ChatGPT, Gemini, Grok…" } else { "đã có ý kiến" }}</span></summary>
            <div class="trong">
                <p class="phu">"Chép lời nhờ này, dán sang AI bạn hay dùng, rồi dán câu trả lời vào ô dưới. Tổ AI trong app sẽ đọc và chọn ý hay."</p>
                <button class="nut nho_ co_net tren" on:click=move |_| { let t = de.with_untracked(|d| crate::to_ai::loi_nho(d, &d.ngu)); spawn_local(async move { if chep(&t).await { m().bao("Đã chép. Dán sang AI khác là được") } else { m().loi("Trình duyệt không cho chép tự động") } }) }><Net ten="chep"/><span>"Chép lời nhờ"</span></button>
                <textarea class="tren" rows="4" aria-label="Câu trả lời của AI khác" placeholder="Dán câu trả lời vào đây" prop:value=move || de.with(|d| d.y_khac.clone()) on:input=move |e| { let v = event_target_value(&e); m().sua_de(|d| d.y_khac = v) }></textarea>
            </div>
        </details>
    }
}

/// Nút làm việc chính, luôn nằm dưới cùng
#[component]
pub fn Chan() -> impl IntoView {
    let s = m().s;
    let co = move || s.de.with(|d| !d.y.trim().is_empty() || !d.tu_lieu.trim().is_empty());
    let chay = Memo::new(move |_| s.lam.with(|l| l.as_ref().is_some_and(|l| l.chay)));
    let dang = Memo::new(move |_| s.lam.with(|l| l.is_some()));
    view! {
        <div class="chan">
            {move || if chay.get() { view! { <button class="nut" on:click=move |_| m().dung_lam()>"Dừng lại"</button> }.into_any() }
            else if dang.get() { view! { <button class="nut" on:click=move |_| s.lam.set(None)>"Sửa đề bài, làm video khác"</button> }.into_any() }
            else { view! {
                {move || match s.co_ai.get() {
                    CoAi::Khong if s.noi.with(|n| n.is_some()) => view! {
                        <button class="nut chinh" on:click=move |_| s.hop.set(Hop::NoiAi)>"Tìm AI để làm video"</button>
                        <p class="phu giua">"Chưa có AI nào trả lời. Xem lại mạng, hoặc tải AI về chạy trong máy."</p>
                        <button class="nut lien_ket" disabled=move || !co() on:click=move |_| dung_nhanh()>"Dựng nhanh, không dùng AI"</button>
                    }.into_any(),
                    CoAi::Khong => view! { <button class="nut chinh" disabled=move || !co() on:click=move |_| dung_nhanh()>"Dựng video từ lời trên"</button><p class="phu giua">"Phần AI chỉ chạy khi mở app trong claude.ai. Ở đây app tự chia cảnh và chọn hình theo lời bạn gõ."</p> }.into_any(),
                    c => view! {
                        <button class="nut chinh" disabled=move || !co() || c == CoAi::ChuaRo on:click=move |_| { let _ = m().ctx(); spawn_local(m().lam_video(0)) }>{if c != CoAi::ChuaRo { "Làm video" } else if s.noi.with(|n| n.is_some()) { "Đang tìm AI miễn phí…" } else { "Đang kết nối AI…" }}</button>
                        <button class="nut lien_ket" disabled=move || !co() on:click=move |_| dung_nhanh()>"Dựng nhanh, không dùng AI"</button>
                    }.into_any(),
                }}
            }.into_any() }}
        </div>
    }
}

/// Dựng ngay từ lời có sẵn: tách câu, tự khớp hình theo từ, không cần AI
fn dung_nhanh() {
    let k = m();
    let de = k.s.de.get_untracked();
    let bai = if de.tu_lieu.trim().is_empty() { de.y.clone() } else { de.tu_lieu.clone() };
    let mut canh = loi_van::dung_san(&bai, &loi_van::Tra::moi());
    if canh.is_empty() {
        return;
    }
    canh.truncate(120);
    let goc = k.s.da.get_untracked();
    let mut d = crate::du_an::moi_tu(&goc, &de, true);
    d.ten = if de.y.trim().is_empty() { loi_van::ten_video(&bai) } else { de.y.trim().chars().take(60).collect() };
    d.canh = canh;
    d.nhac = kieu::lay(&d.kieu).nhac.into();
    d.dinh_dang = de.dinh_dang.clone();
    crate::js::ghi_nho("mo_cuoi", &d.ma);
    k.nho();
    k.dat(d);
    k.sua(|_| {});
    k.s.the.set(crate::may::The::Canh);
    k.bao("Đã dựng xong bản đầu. Xem từng cảnh, đổi hình hoặc lời nếu chưa ưng");
    super::doc_het();
}
