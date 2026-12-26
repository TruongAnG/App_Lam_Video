//! Mảnh ghép nhỏ dùng khắp giao diện: nét vẽ của nút, nút chia, ô chọn, thanh trượt, hình thu nhỏ, cửa sổ.
use crate::{
    js::*,
    may::{m, Hop},
};
use leptos::{html, prelude::*};
use wasm_bindgen::{Clamped, JsCast};

/// Nét vẽ của nút bấm, khung 24x24
fn duong(ten: &str) -> &'static str {
    match ten {
        "phat" => "M7.5 4.8v14.4L19 12z",
        "tam_dung" => "M8.5 5v14M15.5 5v14",
        "lui" => "M9 14 4 9l5-5M4 9h10a6 6 0 0 1 0 12h-3",
        "toi" => "m15 14 5-5-5-5M20 9H10a6 6 0 0 0 0 12h3",
        "len" => "m6 14 6-6 6 6",
        "xuong" => "m6 10 6 6 6-6",
        "xoa" => "M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v5M14 11v5",
        "chep" => "M9 9h11v11H9zM15 9V4H4v11h5",
        "them" => "M12 5v14M5 12h14",
        "dong" => "M6 6l12 12M18 6 6 18",
        "tim" => "M10.5 17a6.5 6.5 0 1 0 0-13 6.5 6.5 0 0 0 0 13zM15.5 15.5 20 20",
        "loa" => "M4 9.5v5h3.5L12 18V6L7.5 9.5zM15.5 9a4 4 0 0 1 0 6M18 6.5a8 8 0 0 1 0 11",
        "mic" => "M12 14a3 3 0 0 0 3-3V6a3 3 0 0 0-6 0v5a3 3 0 0 0 3 3zM6 11a6 6 0 0 0 12 0M12 17v4M9 21h6",
        "tai_len" => "M12 16V4M7 9l5-5 5 5M4 16v4h16v-4",
        "tai_ve" => "M12 4v12M7 11l5 5 5-5M4 16v4h16v-4",
        "luoi" => "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z",
        "thu_muc" => "M3.5 6h6l2 2.5h9V19h-17z",
        "gui" => "M12 19V5M6 11l6-6 6 6",
        "anh" => "M4 5h16v14H4zM4 16l5-5 4 4 2.5-2.5L20 17M15.5 9.5h.01",
        "but" => "M4 20l1-4L16.5 4.5l3 3L8 19zM14 7l3 3",
        "nguoi" => "M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM5 20a7 7 0 0 1 14 0",
        "xoay" => "M20 11a8 8 0 1 0-2.3 6M20 5v6h-6",
        "vuong" => "M7 7h10v10H7z",
        "nguon" => "M10 14a4 4 0 0 0 6 .4l3-3a4 4 0 0 0-5.6-5.7L12 7M14 10a4 4 0 0 0-6-.4l-3 3a4 4 0 0 0 5.6 5.7L12 17",
        "xong" => "m5 12.5 4.5 4.5L19 7.5",
        _ => "",
    }
}
#[component]
pub fn Net(ten: &'static str) -> impl IntoView {
    view! { <svg class=format!("net {}", if ten == "phat" { "dac" } else { "" }) viewBox="0 0 24 24" aria-hidden="true"><path d=duong(ten)></path></svg> }
}

/// Phút:giây
pub fn phut(t: f64) -> String {
    let t = t.max(0.0).floor() as u32;
    format!("{}:{:02}", t / 60, t % 60)
}
/// Số kiểu Việt, dấu phẩy thập phân
pub fn so_viet(v: f64, le: usize) -> String {
    format!("{v:.le$}").replace('.', ",")
}
/// Điểm 1 tới 10: «9 điểm», «7,5 điểm»
pub fn diem_viet(d: f64) -> String {
    format!("{} điểm", so_viet(d, if d.fract() < 0.05 || d.fract() > 0.95 { 0 } else { 1 }))
}

/// Hàng nút chọn một
#[component]
pub fn Chia(
    ds: Vec<(String, String)>,
    #[prop(into)] chon: Signal<String>,
    doi: Callback<String>,
    #[prop(into)] nhan: String,
) -> impl IntoView {
    view! {
        <div class="chia" role="group" aria-label=nhan>
            {ds.into_iter().map(|(ma, ten)| { let (a, b) = (ma.clone(), ma); view! { <button type="button" aria-pressed=move || (chon.get() == a).to_string() on:click=move |_| doi.run(b.clone())>{ten}</button> } }).collect_view()}
        </div>
    }
}
/// Ô chọn có nhãn
#[component]
pub fn Chon(
    #[prop(into)] nhan: String,
    ds: Vec<(String, String)>,
    #[prop(into)] gt: Signal<String>,
    doi: Callback<String>,
) -> impl IntoView {
    view! {
        <label class="chon_o"><span>{nhan}</span>
            <select on:change=move |e| doi.run(event_target_value(&e))>
                {ds.into_iter().map(|(a, b)| { let k = a.clone(); view! { <option value=a prop:selected=move || gt.get() == k>{b}</option> } }).collect_view()}
            </select>
        </label>
    }
}
/// Danh sách (mã, tên) từ bảng cố định
pub fn ds(v: &[(&str, &str)]) -> Vec<(String, String)> {
    v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
}
/// Thêm một dòng đầu với mã rỗng
pub fn ds_rong(ten: &str, mut v: Vec<(String, String)>) -> Vec<(String, String)> {
    v.insert(0, (String::new(), ten.into()));
    v
}

/// Thanh trượt có nhãn và số
#[component]
pub fn Truot(
    #[prop(into)] nhan: String,
    tu: f64,
    den: f64,
    buoc: f64,
    #[prop(into)] gt: Signal<f64>,
    hien: fn(f64) -> String,
    doi: Callback<f64>,
) -> impl IntoView {
    view! {
        <label class="truot"><span>{nhan}</span>
            <input type="range" min=tu max=den step=buoc prop:value=move || gt.get() on:pointerdown=move |_| m().nho() on:input=move |e| if let Ok(v) = event_target_value(&e).parse() { doi.run(v) }/>
            <output>{move || hien(gt.get())}</output>
        </label>
    }
}
#[component]
pub fn Tick(
    #[prop(into)] nhan: String,
    #[prop(into)] gt: Signal<bool>,
    doi: Callback<bool>,
    #[prop(optional, into)] tat: Option<Signal<bool>>,
) -> impl IntoView {
    view! { <label class="tick"><input type="checkbox" prop:checked=move || gt.get() disabled=move || tat.is_some_and(|t| t.get()) on:change=move |e| doi.run(event_target_checked(&e))/><span>{nhan}</span></label> }
}

/// Vẽ một hình trong kho lên thẻ canvas nhỏ
pub fn ve_hinh(c: &web_sys::HtmlCanvasElement, ma: &str, co: i32) {
    c.set_width(co as u32);
    c.set_height(co as u32);
    let Some(px) = loi::hinh::nho(ma, co) else { return };
    let Ok(a) = web_sys::ImageData::new_with_u8_clamped_array_and_sh(Clamped(&px), co as u32, co as u32) else {
        return;
    };
    if let Ok(Some(x)) = c.get_context("2d") {
        let _ = x.unchecked_into::<web_sys::CanvasRenderingContext2d>().put_image_data(&a, 0.0, 0.0);
    }
}
#[component]
pub fn HinhNho(#[prop(into)] ma: Signal<String>, #[prop(default = 88)] co: i32) -> impl IntoView {
    let s = m().s;
    let r = NodeRef::<html::Canvas>::new();
    Effect::new(move |_| {
        s.san.track();
        s.hinh_ban.track();
        let ma = ma.get();
        if let Some(c) = r.get() {
            ve_hinh(&c, &ma, co);
        }
    });
    view! { <canvas node_ref=r class="hinh_nho" aria-hidden="true"></canvas> }
}

/// Cửa sổ mở đè lên trang; phím Esc hoặc bấm ra ngoài thì đóng
#[component]
pub fn CuaSo(#[prop(into)] ten: String, #[prop(default = "")] lop: &'static str, children: Children) -> impl IntoView {
    let s = m().s;
    let r = NodeRef::<html::Dialog>::new();
    Effect::new(move |_| {
        if let Some(d) = r.get() {
            if !d.open() {
                let _ = d.show_modal();
            }
        }
    });
    let dong = move || s.hop.set(Hop::Khong);
    let nhan = ten.clone();
    view! {
        <dialog node_ref=r class=format!("cua {lop}") aria-label=nhan on:close=move |_| dong()
            on:pointerdown=move |e| if e.target() == e.current_target() { dong() }>
            <div class="long">
                <header><h2>{ten}</h2><button class="nut tron vuong" aria-label="Đóng" on:click=move |_| dong()><Net ten="dong"/></button></header>
                <div class="trong_cua">{children()}</div>
            </div>
            <BaoTin/>
        </dialog>
    }
}

/// Dòng báo ở cuối màn hình
#[component]
pub fn BaoTin() -> impl IntoView {
    let s = m().s;
    view! {
        <div class="bao_tin" role="status" aria-live="polite">
            {move || s.bao.get().map(|b| view! {
                <div class="tin" class:loi=b.loi><span>{b.chu}</span><button class="nut tron vuong" aria-label="Đóng" on:click=move |_| s.bao.set(None)><Net ten="dong"/></button></div>
            })}
        </div>
    }
}

/// Chép chữ; trình duyệt không cho thì trả về false
pub async fn chep(t: &str) -> bool {
    doi(cua_so().navigator().clipboard().write_text(t).into()).await.is_ok()
}
