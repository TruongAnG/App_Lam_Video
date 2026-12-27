//! Các cửa sổ mở đè: kho kiểu hình theo từng repo, video đã lưu, lưu video, chọn hình, nguồn, thu âm.
use super::chung::*;
use crate::{
    ai,
    du_an::{self, tai_ve},
    du_lieu as dl,
    js::*,
    mau::Mau,
    may::{m, Hop, The},
    nhap,
    xuat::{self, Buoc, TienDo},
};
use leptos::{html, prelude::*};
use loi::{canh::*, kieu, loi_van};
use wasm_bindgen_futures::spawn_local;

fn dong() {
    m().s.hop.set(Hop::Khong)
}

// ---------- kiểu hình ----------
#[component]
pub fn KieuHinh() -> impl IntoView {
    let s = m().s;
    let ngu = RwSignal::new("vi".to_string());
    let loc = RwSignal::new(0u8);
    let nay = Memo::new(move |_| s.da.with(|d| d.kieu.clone()));
    let mo = move |ma: String| {
        let _ = m().ctx();
        dong();
        let n = ngu.get_untracked();
        spawn_local(async move {
            if let Err(e) = m().mo_mau(&ma, &n, true).await {
                m().loi(e)
            }
        })
    };
    let nhan = move |r: u8, ten: String| view! { <button type="button" aria-pressed=move || (loc.get() == r).to_string() on:click=move |_| loc.set(r)>{ten}</button> };
    view! {
        <CuaSo ten="Kiểu hình" lop="to">
            <div class="thanh_loc">
                <div class="chon_nho" role="group" aria-label="Lọc theo repo">{nhan(0, format!("Tất cả ({})", kieu::KIEU.len()))}{kieu::REPO.iter().map(|r| nhan(r.0, r.1.replace("-skills", "").replace("-skill", ""))).collect_view()}</div>
                <div class="xem_bang"><span>"Xem mẫu bằng"</span><Chia nhan="Thứ tiếng của video mẫu" ds=dl::NGU[..3].iter().map(|n| (n.0.to_string(), n.1.replace("Tiếng ", ""))).collect() chon=Signal::derive(move || ngu.get()) doi=Callback::new(move |v| ngu.set(v))/></div>
            </div>
            {kieu::REPO.iter().map(|r| { let (so, ten, tg, gp, ta) = *r; view! {
                <section class="nhom" class:an=move || loc.get() != 0 && loc.get() != so>
                    <h3>{format!("{so}. {ten}")}<small>{format!("{tg}, giấy phép {gp}")}</small></h3>
                    <p class="phu">{if so == 8 { "Repo này là danh sách link tới hơn 700 skill khác, không có hình để vẽ. App lấy các thể loại trong danh sách làm khung nội dung sẵn." } else { ta }}</p>
                    <div class="luoi_mau">
                        {if so == 8 { view! { {move || s.mau.get().into_iter().filter(|x| x.repo == 8).map(|x| view! { <TheLoai x mo=Callback::new(mo)/> }).collect_view()} }.into_any() }
                        else { kieu::KIEU.iter().filter(|k| k.repo == so).map(|k| view! {
                            <div class="the_mau" class:dang=move || nay.with(|n| n == k.ma)>
                                <img src=format!("mau/{}.jpg", k.ma) alt=format!("Mẫu kiểu {}", k.ten) loading="lazy" decoding="async" width="270" height="360"/>
                                <b>{k.ten}</b><small>{k.ta}</small>
                                {move || { let v = s.mau.with(|v| v.iter().find(|x| x.kieu == k.ma && x.repo != 8).cloned()); v.map(|x| { let khac = ngu.with(|n| !x.ngu.iter().any(|a| a == n)); let ma = x.ma.clone(); view! { <button class="nut nho_" on:click=move |_| mo(ma.clone())>{if khac { "Xem mẫu (tiếng Việt)" } else { "Xem mẫu" }}</button> } }) }}
                                <button class="nut nho_" on:click=move |_| { m().nho(); m().sua_vo(|d| d.kieu = k.ma.into()); if k.ma == "tin_30" { m().sua_de(|d| { d.tim = true; d.moi = true }); } dong(); m().bao(if k.ma == "tin_30" { "Đã chọn. AI sẽ chỉ tìm chuyện trong 30 ngày qua" } else { "Đã đổi kiểu hình" }) }>{move || if nay.with(|n| n == k.ma) { "Đang dùng" } else { "Dùng kiểu này" }}</button>
                            </div>
                        }).collect_view().into_any() }}
                    </div>
                </section>
            } }).collect_view()}
            <p class="tren"><button class="nut nho_" on:click=move |_| m().s.hop.set(Hop::GiayPhep)>"Nguồn và giấy phép"</button></p>
        </CuaSo>
    }
}
/// Hình, phông chữ, giọng, tiếng động lấy từ đâu và theo giấy phép nào
#[component]
pub fn GiayPhep() -> impl IntoView {
    let t = RwSignal::new("Đang mở…".to_string());
    spawn_local(async move {
        let c = tai_chu("giay_phep.txt").await.unwrap_or_else(|e| e);
        t.try_set(c);
    });
    view! { <CuaSo ten="Nguồn và giấy phép" lop="vua"><pre class="giay_phep" tabindex="0">{move || t.get()}</pre></CuaSo> }
}
/// Khung nội dung sẵn, lấy theo thể loại trong danh sách của repo số 8
#[component]
fn TheLoai(x: Mau, mo: Callback<String>) -> impl IntoView {
    let (ma, k, dd) = (x.ma.clone(), x.kieu.clone(), x.dinh_dang.clone());
    view! {
        <div class="the_mau"><img src=format!("mau/{}.jpg", x.ma) alt=format!("Mẫu {}", x.ten) loading="lazy" decoding="async" width="270" height="360"/><b>{x.ten.clone()}</b><small>{x.ta.clone()}</small>
            <button class="nut nho_" on:click=move |_| mo.run(ma.clone())>"Xem mẫu"</button>
            <button class="nut nho_" on:click=move |_| { let (k, dd) = (k.clone(), dd.clone()); m().sua_de(|d| d.dinh_dang = dd); m().sua_vo(|d| d.kieu = k); m().s.lam.set(None); m().s.the.set(The::NoiDung); dong(); m().bao("Đã chọn khung này. Giờ gõ đề tài rồi bấm Làm video") }>"Dùng khung này"</button>
        </div>
    }
}

// ---------- video của tôi ----------
#[component]
pub fn VideoCuaToi() -> impl IntoView {
    let s = m().s;
    let ds = RwSignal::new(None::<Result<Vec<du_an::Muc>, String>>);
    let nap = move || {
        spawn_local(async move {
            let r = du_an::ds().await;
            ds.try_set(Some(r));
        })
    };
    nap();
    let xoa = RwSignal::new(String::new());
    view! {
        <CuaSo ten="Video của tôi" lop="to">
            <button class="nut chinh co_net" on:click=move |_| { m().sua_de(|d| *d = De { ngu: d.ngu.clone(), dai: d.dai, chuyen_muc: d.chuyen_muc.clone(), tu_chon_kieu: d.tu_chon_kieu, ..Default::default() }); s.lam.set(None); s.the.set(The::NoiDung); dong() }><Net ten="them"/><span>"Làm video mới"</span></button>
            {move || match ds.get() {
                None => view! { <p class="phu tren">"Đang mở…"</p> }.into_any(),
                Some(Err(e)) => view! { <div class="bao_loi tren"><p>{format!("Chưa mở được danh sách: {e}")}</p><button class="nut" on:click=move |_| nap()>"Thử lại"</button></div> }.into_any(),
                Some(Ok(v)) if v.is_empty() => view! { <p class="phu tren">"Chưa có video nào. Video bạn làm hoặc sửa sẽ tự lưu ở đây."</p> }.into_any(),
                Some(Ok(v)) => view! { <div class="luoi_mau tren">{v.into_iter().map(|x| { let (a, b, c) = (x.ma.clone(), x.ma.clone(), x.ma.clone()); let dang = s.da.with_untracked(|d| d.ma == x.ma); view! {
                    <div class="the_mau" class:dang=dang>
                        {if x.hinh.starts_with("data:image/") { view! { <img src=x.hinh.clone() alt=""/> }.into_any() } else { view! { <img src=format!("mau/{}.jpg", x.kieu) alt=""/> }.into_any() }}
                        <b>{x.ten.clone()}</b><small>{format!("{}, dài {}{}", ngay(x.luc), phut(x.giay), if x.chuyen_muc.is_empty() { String::new() } else { format!(", {}", x.chuyen_muc) })}</small>
                        <button class="nut nho_" on:click=move |_| { let a = a.clone(); spawn_local(async move { match du_an::doc(&a).await { Ok(d) => { m().mo_du_an(d); dong() } Err(e) => m().loi(e) } }) }>"Mở"</button>
                        <button class="nut nho_" on:click=move |_| { if xoa.with_untracked(|x| *x == b) { let b = b.clone(); xoa.set(String::new()); spawn_local(async move { match du_an::xoa(&b).await { Ok(()) => { let r = du_an::ds().await; ds.try_set(Some(r)); } Err(e) => m().loi(e) } }) } else { xoa.set(b.clone()) } }>{move || if xoa.with(|x| *x == c) { "Bấm lần nữa để xoá hẳn" } else { "Xoá" }}</button>
                    </div>
                } }).collect_view()}</div> }.into_any(),
            }}
        </CuaSo>
    }
}
fn ngay(t: f64) -> String {
    let d = js_sys::Date::new(&t.into());
    format!("{}/{}/{}", d.get_date(), d.get_month() + 1, d.get_full_year())
}

// ---------- lưu video ----------
#[component]
pub fn LuuVideo() -> impl IntoView {
    let s = m().s;
    let td = s.xuat;
    s.da.with_untracked(|d| xuat::bo_neu_cu(d, td));
    let co = RwSignal::new("1080".to_string());
    let chua = Memo::new(move |_| {
        s.giong_ban.track();
        s.da.with(|d| m().chua_doc(d).len())
    });
    let co_chu = move || {
        let n: i32 = co.get().parse().unwrap_or(1080);
        s.da.with(|d| {
            let (w, h) = d.co(n);
            format!("{w} × {h}")
        })
    };
    let phu_de = move |_| {
        let da = s.da.get_untracked();
        let moc = s.moc.get_untracked();
        let t = srt(&da, &moc);
        let ten = format!("{}.srt", xuat::ten_tep(&da.ten));
        spawn_local(async move {
            let p = web_sys::BlobPropertyBag::new();
            p.set_type("text/plain");
            if let Ok(b) = web_sys::Blob::new_with_str_sequence_and_options(&js_sys::Array::of1(&t.into()), &p) {
                if let Err(e) = tai_ve(&ten, &b).await {
                    m().loi(e)
                }
            }
        })
    };
    view! {
        <CuaSo ten="Lưu video">
            {move || match td.get() {
                None => view! {
                    <p>{move || { s.moc.track(); format!("«{}», dài {}.", s.da.with(|d| if d.ten.is_empty() { "Video chưa đặt tên".to_string() } else { d.ten.clone() }), phut(s.dai())) }}</p>
                    <div class="ten tren">"Độ nét"</div>
                    <Chia nhan="Độ nét" ds=ds(&[("1080", "Full HD"), ("720", "HD, xong nhanh hơn")]) chon=Signal::derive(move || co.get()) doi=Callback::new(move |v| co.set(v))/>
                    <p class="phu duoi">{move || format!("Tệp MP4 {}, đăng thẳng lên TikTok, YouTube, Facebook được.", co_chu())}</p>
                    {move || (chua.get() > 0).then(|| view! { <p class="phu duoi">{format!("{} câu chưa có giọng, app sẽ đọc nốt trước khi lưu.", chua.get())}</p> })}
                    <button class="nut chinh rong tren" on:click=move |_| { let _ = m().ctx(); let n = co.get_untracked().parse().unwrap_or(1080); spawn_local(async move { m().xuat(n, td).await }) }>"Bắt đầu"</button>
                    <button class="nut lien_ket" on:click=phu_de>"Chỉ lấy phụ đề (.srt)"</button>
                }.into_any(),
                Some(t) if t.loi.is_some() => view! { <div class="bao_loi" role="alert"><p>{t.loi.unwrap_or_default()}</p><button class="nut" on:click=move |_| td.set(None)>"Thử lại"</button></div> }.into_any(),
                Some(t) if t.buoc == Buoc::Xong => { let ten = t.ten.clone(); view! {
                    <video class="xem_phim" src=t.url.clone().unwrap_or_default() controls playsinline></video>
                    <button class="nut chinh rong co_net tren" on:click=move |_| { let ten = ten.clone(); if let Some(b) = xuat::phim() { spawn_local(async move { match tai_ve(&ten, &b).await { Ok(true) => m().bao("Đã lưu vào máy"), Ok(false) => {} Err(e) => m().loi(e) } }) } }><Net ten="tai_ve"/><span>{format!("Tải về máy ({} MB)", so_viet(t.mb, 1))}</span></button>
                    <div class="hang tren"><button class="nut" on:click=phu_de>"Tải phụ đề"</button><button class="nut" on:click=move |_| td.set(None)>"Lưu lại bản khác"</button></div>
                }.into_any() }
                Some(t) => view! { <DangXuat t/> }.into_any(),
            }}
        </CuaSo>
    }
}
#[component]
fn DangXuat(t: TienDo) -> impl IntoView {
    let td = m().s.xuat;
    let ten = |b: Buoc| match b {
        Buoc::Giong => "Đọc giọng",
        Buoc::Tieng => "Trộn tiếng",
        Buoc::Hinh => "Vẽ từng khung hình",
        _ => "Đóng gói",
    };
    let ds = [Buoc::Giong, Buoc::Tieng, Buoc::Hinh, Buoc::Goi];
    let i = ds.iter().position(|b| *b == t.buoc).unwrap_or(0);
    view! {
        <ol class="buoc">{ds.iter().enumerate().map(|(k, b)| view! { <li class=if k < i { "xong" } else if k == i { "lam" } else { "cho" }><i class="dau_" aria-hidden="true"></i><b>{ten(*b)}</b>{(k == i && matches!(b, Buoc::Hinh | Buoc::Giong)).then(|| view! { <div class="kq"><progress max="1" value=t.xong></progress><p>{format!("{:.0}%{}", t.xong * 100.0, t.con.map(|c| format!(", còn chừng {}", if c > 90.0 { format!("{:.0} phút", (c / 60.0).ceil()) } else { format!("{:.0} giây", c.ceil()) })).unwrap_or_default())}</p></div> })}</li> }).collect_view()}</ol>
        <p class="phu">"Giữ trang này mở cho tới khi xong."</p>
        <button class="nut rong tren" on:click=move |_| { xuat::huy(); td.set(None) }>"Dừng"</button>
    }
}
/// Phụ đề theo đúng mốc giờ của video
fn srt(da: &DuAn, moc: &[Moc]) -> String {
    let g = |t: f32| {
        let ms = (t.max(0.0) * 1000.0) as u32;
        format!("{:02}:{:02}:{:02},{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
    };
    let mut o = String::new();
    let mut n = 0;
    for (c, m) in da.canh.iter().zip(moc) {
        if c.loi.trim().is_empty() {
            continue;
        }
        let het = m.tu.last().map_or(m.dai, |t| t.b);
        n += 1;
        o.push_str(&format!("{n}\n{} --> {}\n{}\n\n", g(m.dau), g(m.dau + het), c.loi.trim()));
    }
    o
}

// ---------- chọn hình ----------
#[component]
pub fn ChonHinh(canh: usize, vi_tri: Option<usize>) -> impl IntoView {
    let s = m().s;
    let q = RwSignal::new(String::new());
    let tep = NodeRef::<html::Input>::new();
    let dang = RwSignal::new(false);
    let loi_ = s.da.with_untracked(|d| d.canh.get(canh).map(|c| c.loi.clone()).unwrap_or_default());
    let goi_y: Vec<(String, String)> = {
        let tra = loi_van::Tra::moi();
        let mut v = tra.hop(&loi_, 12);
        for (_, k) in v.clone() {
            for (e, t) in loi::hinh::tim(&k, 4) {
                if !v.iter().any(|x| x.0 == e) {
                    v.push((e, t));
                }
            }
        }
        if v.len() < 8 {
            for k in ["mặt cười", "nhà", "cây", "tim", "ngôi sao", "mặt trời", "sách", "điện thoại", "xe", "tiền"]
            {
                for (e, t) in loi::hinh::tim(k, 2) {
                    if !v.iter().any(|x| x.0 == e) {
                        v.push((e, t));
                    }
                }
            }
        }
        v.into_iter()
            .map(|(e, _)| {
                let t = loi::hinh::ten(&e);
                (e, t)
            })
            .take(40)
            .collect()
    };
    let dat = move |e: String| {
        m().nho();
        m().sua(|d| {
            if let Some(c) = d.canh.get_mut(canh) {
                match vi_tri {
                    Some(k) if k < c.hinh.len() => c.hinh[k].e = e,
                    _ => c.hinh.push(HinhDat { e, ..Default::default() }),
                }
                if matches!(c.bo_cuc.as_str(), "chu_lon") && c.hinh.len() > 1 {
                    c.bo_cuc = "nhieu_hinh".into();
                }
            }
        });
        dong();
    };
    let dat_rieng = move |h: HinhRieng, anh: bool| {
        let ma = h.ma.clone();
        m().sua(|d| {
            if !d.rieng.iter().any(|r| r.ma == h.ma) {
                d.rieng.push(h);
            }
            if anh {
                if let Some(c) = d.canh.get_mut(canh) {
                    if c.hinh.is_empty() {
                        c.bo_cuc = "anh".into();
                    }
                }
            }
        });
        dat(ma)
    };
    let kq = Memo::new(move |_| {
        let t = q.get();
        if t.trim().is_empty() {
            None
        } else {
            Some(loi::hinh::tim(&t, 80))
        }
    });
    let luoi = move |v: Vec<(String, String)>| view! { <div class="luoi_hinh">{v.into_iter().map(|(e, t)| { let k = e.clone(); view! { <button title=t.clone() aria-label=t on:click=move |_| dat(k.clone())><HinhNho ma=e/></button> } }).collect_view()}</div> };
    let ve = move || {
        let t = q.get_untracked();
        if t.trim().is_empty() || dang.get_untracked() {
            return;
        }
        dang.set(true);
        spawn_local(async move {
            let r = m().ve_hinh(&t).await;
            dang.try_set(false);
            match r {
                Ok(h) => {
                    if m().s.hop.with_untracked(|x| *x == Hop::ChonHinh(canh, vi_tri)) {
                        dat_rieng(h, false)
                    } else {
                        m().sua(|d| d.rieng.push(h))
                    }
                }
                Err(e) => m().loi(e.chu),
            }
        })
    };
    view! {
        <CuaSo ten=if vi_tri.is_some() { "Đổi hình" } else { "Thêm hình" } lop="to">
            <input type="text" autofocus autocomplete="off" aria-label="Tìm hình" placeholder="Tìm trong 1.842 hình: con mèo, tô phở, xe máy, cờ Việt Nam…" prop:value=move || q.get() on:input=move |e| q.set(event_target_value(&e))/>
            <div class="hang gon_ tren">
                {move || matches!(ai::co_ai(), ai::CoAi::Co { .. }).then(|| view! { <button class="nut nho_ co_net" disabled=move || dang.get() || q.with(|q| q.trim().is_empty()) on:click=move |_| ve()><Net ten="but"/><span>{move || if dang.get() { "Đang vẽ…".to_string() } else if q.with(|q| q.trim().is_empty()) { "Gõ tên rồi nhờ AI vẽ".into() } else { format!("Nhờ AI vẽ «{}»", q.get().trim().chars().take(24).collect::<String>()) }}</span></button> })}
                <button class="nut nho_ co_net" on:click=move |_| if let Some(t) = tep.get_untracked() { t.click() }><Net ten="tai_len"/><span>"Dùng ảnh của tôi"</span></button>
                <input node_ref=tep type="file" accept="image/png,image/jpeg,image/webp" hidden on:change=move |_| if let Some(t) = tep.get_untracked() { if let Some(f) = t.files().and_then(|f| f.get(0)) { spawn_local(async move { match m().them_anh(&f).await { Ok(h) => dat_rieng(h, true), Err(e) => m().loi(e) } }) } t.set_value(""); }/>
            </div>
            {let r = s.da.with_untracked(|d| d.rieng.iter().map(|r| (r.ma.clone(), r.ten.clone())).collect::<Vec<_>>()); (!r.is_empty()).then(|| view! { <h3 class="tren">"Hình riêng của video này"</h3>{luoi(r)} })}
            {move || match kq.get() { Some(v) if v.is_empty() => view! { <p class="phu tren">"Không có hình nào khớp. Thử từ khác, hoặc nhờ AI vẽ."</p> }.into_any(), Some(v) => luoi(v).into_any(), None => view! { <h3 class="tren">"Gợi ý theo lời của cảnh"</h3>{luoi(goi_y.clone())} }.into_any() }}
        </CuaSo>
    }
}

// ---------- nguồn ----------
#[component]
pub fn Nguon() -> impl IntoView {
    let s = m().s;
    let v = s
        .lam
        .with_untracked(|l| l.as_ref().map(|l| l.nguon.clone()).filter(|v| !v.is_empty()))
        .unwrap_or_else(|| s.da.with_untracked(|d| d.nguon.clone()));
    let chu = v.iter().map(|(a, u)| format!("{a}: {u}")).collect::<Vec<_>>().join("\n");
    view! {
        <CuaSo ten="Nguồn tư liệu">
            {if v.is_empty() { view! { <p class="phu">"Video này không dùng tư liệu tìm trên mạng."</p> }.into_any() } else { view! {
                <p class="phu">"Các trang tổ AI đã dựa vào. Bạn nên mở vài trang để tự kiểm lại, và có thể dán vào phần mô tả khi đăng."</p>
                <ul class="ds_y">{v.into_iter().map(|(a, u)| if u.starts_with("https://") { view! { <li><a href=u target="_blank" rel="noopener noreferrer">{a}</a></li> }.into_any() } else { view! { <li>{format!("{a} {u}")}</li> }.into_any() }).collect_view()}</ul>
                <button class="nut co_net" on:click=move |_| { let t = chu.clone(); spawn_local(async move { if chep(&t).await { m().bao("Đã chép") } }) }><Net ten="chep"/><span>"Chép tất cả"</span></button>
            }.into_any() }}
        </CuaSo>
    }
}

// ---------- thu âm ----------
#[component]
pub fn ThuAm() -> impl IntoView {
    let s = m().s;
    // 0 chưa thu, 1 đang thu, 2 đang xử lý
    let tt = RwSignal::new(0u8);
    let giay_ = RwSignal::new(0.0f64);
    let loi_ = RwSignal::new(String::new());
    let bai: Vec<String> =
        s.da.with_untracked(|d| d.canh.iter().filter(|c| !c.loi.trim().is_empty()).map(|c| c.loi.clone()).collect());
    let co = !bai.is_empty();
    on_cleanup(move || {
        spawn_local(async {
            nhap::dung_thu(false).await;
        })
    });
    let bat = move || {
        m().dung();
        m().tat_nghe();
        loi_.set(String::new());
        spawn_local(async move {
            match nhap::bat_dau_thu().await {
                Ok(()) => {
                    tt.try_set(1);
                    let t0 = gio();
                    while tt.try_get_untracked() == Some(1) {
                        giay_.try_set((gio() - t0) / 1000.0);
                        cho(200).await;
                    }
                }
                Err(e) => {
                    loi_.try_set(e);
                }
            }
        })
    };
    let xong = move || {
        tt.set(2);
        spawn_local(async move {
            let r = match nhap::dung_thu(true).await {
                Some(b) => m().nhap_giong(vec![("Bản tự thu".into(), b)]).await,
                None => Err("Chưa thu được gì".into()),
            };
            match r {
                Ok(t) => {
                    dong();
                    m().bao(t)
                }
                Err(e) => {
                    tt.try_set(0);
                    loi_.try_set(e);
                }
            }
        })
    };
    view! {
        <CuaSo ten="Tự thu giọng" lop="vua">
            <p class="phu">"Đọc một mạch từ đầu tới cuối, nghỉ một nhịp giữa các câu. App tự chia cho từng cảnh."</p>
            {if co { view! { <ol class="bai_doc">{bai.into_iter().map(|c| view! { <li>{c}</li> }).collect_view()}</ol> }.into_any() } else { view! { <p>"Video này chưa có lời để đọc."</p> }.into_any() }}
            {move || { let l = loi_.get(); (!l.is_empty()).then(|| view! { <p class="chu_loi" role="alert">{l}</p> }) }}
            <div class="chan_cua">
                {move || match tt.get() {
                    0 => view! { <button class="nut chinh co_net rong" disabled=!co on:click=move |_| bat()><Net ten="mic"/><span>"Bắt đầu thu"</span></button> }.into_any(),
                    1 => view! { <span class="dang_thu">{move || phut(giay_.get())}</span><button class="nut chinh" on:click=move |_| xong()>"Xong, dùng bản này"</button><button class="nut" on:click=move |_| { tt.set(0); spawn_local(async { nhap::dung_thu(false).await; }) }>"Bỏ, thu lại"</button> }.into_any(),
                    _ => view! { <p>"Đang chia giọng cho từng cảnh…"</p> }.into_any(),
                }}
            </div>
        </CuaSo>
    }
}
