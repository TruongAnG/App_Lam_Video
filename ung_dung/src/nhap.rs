//! Những thứ người dùng đưa vào: tệp chữ, ảnh, tệp giọng, thu âm. Và hộp chọn tệp của Windows.
use crate::{am_thanh::Mic, kho, may::May, nen::*, tho};
use image::{imageops, RgbaImage};
use loi::{canh::*, loi_van};
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
};
use tieng::HZ;

fn ma(d: &str) -> String {
    format!("{d}{}{:03}", bay_gio() as u64, (ngau_nhien() * 1000.0) as u32)
}

// ---------- hộp chọn tệp ----------
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Loai {
    ChuAnh,
    Anh,
    Tieng,
}
impl Loai {
    fn loc(self) -> (&'static str, &'static [&'static str]) {
        match self {
            Loai::ChuAnh => ("Tệp chữ và ảnh", &["txt", "md", "srt", "vtt", "png", "jpg", "jpeg", "webp"]),
            Loai::Anh => ("Ảnh", &["png", "jpg", "jpeg", "webp", "gif", "bmp"]),
            Loai::Tieng => ("Tệp tiếng", &["mp3", "wav", "m4a", "aac", "flac", "ogg"]),
        }
    }
    pub fn hop(self, p: &Path) -> bool {
        let d = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        self.loc().1.contains(&d.as_str())
    }
}
thread_local! {
    /// tay nắm cửa sổ app, để hộp chọn tệp nằm đè lên đúng chỗ
    static CHA: RefCell<Option<isize>> = const { RefCell::new(None) };
    /// khi chạy thử: trả lời thay cho hộp chọn tệp
    static GIA: RefCell<Option<Vec<PathBuf>>> = const { RefCell::new(None) };
}
pub fn dat_cua_so(h: isize) {
    CHA.with(|c| *c.borrow_mut() = Some(h));
}
#[cfg(test)]
pub fn dat_gia(v: Vec<PathBuf>) {
    GIA.with(|g| *g.borrow_mut() = Some(v));
}
#[cfg(windows)]
mod hop {
    use raw_window_handle as rwh;
    struct Cha(std::num::NonZeroIsize);
    impl rwh::HasWindowHandle for Cha {
        fn window_handle(&self) -> Result<rwh::WindowHandle<'_>, rwh::HandleError> {
            // SAFETY: cửa sổ chính sống lâu hơn mọi hộp thoại mở từ nó
            Ok(unsafe { rwh::WindowHandle::borrow_raw(rwh::Win32WindowHandle::new(self.0).into()) })
        }
    }
    impl rwh::HasDisplayHandle for Cha {
        fn display_handle(&self) -> Result<rwh::DisplayHandle<'_>, rwh::HandleError> {
            Ok(rwh::DisplayHandle::windows())
        }
    }
    pub fn moi(cha: Option<isize>) -> rfd::FileDialog {
        let h = rfd::FileDialog::new();
        match cha.and_then(std::num::NonZeroIsize::new) {
            Some(c) => h.set_parent(&Cha(c)),
            None => h,
        }
    }
}
/// Hỏi người dùng chọn tệp. Họ bấm Huỷ thì danh sách trống.
pub async fn chon_tep(l: Loai, nhieu: bool) -> Vec<PathBuf> {
    if let Some(v) = GIA.with(|g| g.borrow().clone()) {
        return v.into_iter().filter(|p| l.hop(p)).collect();
    }
    let cha = CHA.with(|c| *c.borrow());
    #[cfg(windows)]
    let f = move || {
        let (ten, loc) = l.loc();
        let h = hop::moi(cha).add_filter(ten, loc);
        if nhieu {
            h.pick_files().unwrap_or_default()
        } else {
            h.pick_file().into_iter().collect()
        }
    };
    #[cfg(not(windows))]
    let f = move || {
        let _ = (cha, nhieu);
        std::env::var_os("XUONG_VIDEO_TEP").map(|v| std::env::split_paths(&v).collect()).unwrap_or_default()
    };
    lam_nen(f).await.unwrap_or_default()
}
/// Hỏi chỗ lưu một tệp
pub async fn chon_cho_luu(ten: &str, duoi: &'static str, mo_ta: &'static str) -> Option<PathBuf> {
    if let Some(v) = GIA.with(|g| g.borrow().clone()) {
        return v.first().map(|p| p.parent().unwrap_or(p).join(ten));
    }
    let (cha, ten) = (CHA.with(|c| *c.borrow()), ten.to_string());
    #[cfg(windows)]
    let f = move || hop::moi(cha).add_filter(mo_ta, &[duoi]).set_file_name(ten).save_file();
    #[cfg(not(windows))]
    let f = move || {
        let _ = (cha, duoi, mo_ta);
        std::env::var_os("XUONG_VIDEO_LUU").map(|d| PathBuf::from(d).join(ten))
    };
    lam_nen(f).await.ok()?
}
/// Hỏi người dùng chọn một thư mục, mở sẵn ở `tu`. Hộp thoại chạy ở luồng riêng, chọn xong hay bấm Huỷ thì `xong` được gọi.
pub fn chon_thu_muc(ten: &'static str, tu: PathBuf, xong: impl FnOnce(Option<PathBuf>) + Send + 'static) {
    let gia = GIA.with(|g| g.borrow().clone());
    let cha = CHA.with(|c| *c.borrow());
    std::thread::spawn(move || {
        if let Some(v) = gia {
            return xong(v.into_iter().next());
        }
        #[cfg(windows)]
        let p = {
            let h = hop::moi(cha).set_title(ten);
            let co = tu.ancestors().find(|d| d.is_dir());
            co.map_or(h.clone(), |d| h.set_directory(d)).pick_folder()
        };
        #[cfg(not(windows))]
        let p = {
            let _ = (cha, ten, tu);
            std::env::var_os("XUONG_VIDEO_THU_MUC").map(PathBuf::from)
        };
        xong(p)
    });
}
/// Như trên, dùng trong việc chạy xen kẽ. Bấm Huỷ thì trả về `None`.
pub async fn hoi_thu_muc(ten: &'static str, tu: PathBuf) -> Option<PathBuf> {
    let (g, n) = futures_channel::oneshot::channel();
    chon_thu_muc(ten, tu, move |p| drop(g.send(p)));
    n.await.ok().flatten()
}
/// Hỏi chỗ rồi lưu. Trả về nơi đã lưu, hoặc `None` nếu người dùng bấm Huỷ.
pub async fn luu_tep(
    ten: &str,
    duoi: &'static str,
    mo_ta: &'static str,
    du: Vec<u8>,
) -> Result<Option<PathBuf>, String> {
    let Some(p) = chon_cho_luu(ten, duoi, mo_ta).await else { return Ok(None) };
    let p2 = p.clone();
    lam_nen(move || std::fs::write(p2, du).map_err(|e| kho::loi_dia(&e))).await??;
    Ok(Some(p))
}

// ---------- đọc tệp ----------
fn ten_cua(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}
/// Đọc một tệp người dùng chọn, tối đa `han` MB
pub async fn doc_tep(p: PathBuf, han: u64) -> Result<(String, Vec<u8>), String> {
    let ten = ten_cua(&p);
    lam_nen(move || {
        let co = std::fs::metadata(&p).map_err(|e| kho::loi_dia(&e))?.len();
        if co > han * 1_000_000 {
            return Err(format!("{ten} lớn quá, app nhận tệp dưới {han} MB"));
        }
        Ok((ten, std::fs::read(&p).map_err(|e| kho::loi_dia(&e))?))
    })
    .await?
}
/// Đọc tệp chữ. Tệp phụ đề thì bỏ số thứ tự và mốc giờ.
pub async fn doc_chu(p: PathBuf) -> Result<String, String> {
    let (ten, b) = doc_tep(p, 2).await?;
    let t = chu_tu(&b);
    let ten = ten.to_lowercase();
    Ok(if ten.ends_with(".srt") || ten.ends_with(".vtt") { bo_moc_gio(&t) } else { t })
}
/// Notepad đời cũ hay lưu UTF-16, còn lại coi như UTF-8
fn chu_tu(b: &[u8]) -> String {
    let u16_ = |f: fn([u8; 2]) -> u16| {
        String::from_utf16_lossy(&b[2..].as_chunks::<2>().0.iter().map(|c| f(*c)).collect::<Vec<_>>())
    };
    match b {
        [0xff, 0xfe, ..] => u16_(u16::from_le_bytes),
        [0xfe, 0xff, ..] => u16_(u16::from_be_bytes),
        _ => String::from_utf8_lossy(b).trim_start_matches('\u{feff}').to_string(),
    }
}
fn bo_moc_gio(t: &str) -> String {
    t.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.contains("-->") && !l.chars().all(|c| c.is_ascii_digit()) && *l != "WEBVTT")
        .collect::<Vec<_>>()
        .join("\n")
}

// ---------- ảnh ----------
/// Mở ảnh, xoay cho đúng chiều chụp, thu về cạnh dài tối đa `canh`
pub fn mo_anh(b: &[u8], canh: u32) -> Result<RgbaImage, String> {
    use image::ImageDecoder;
    let hong = |_| "Không đọc được ảnh này. Bạn thử PNG, JPG hoặc WebP nhé".to_string();
    let mut d = image::ImageReader::new(std::io::Cursor::new(b))
        .with_guessed_format()
        .map_err(|e| hong(image::ImageError::IoError(e)))?
        .into_decoder()
        .map_err(hong)?;
    let huong = d.orientation().unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut a = image::DynamicImage::from_decoder(d).map_err(hong)?;
    a.apply_orientation(huong);
    let (w, h) = (a.width(), a.height());
    if w == 0 || h == 0 {
        return Err("Ảnh trống".into());
    }
    let k = (canh as f64 / w.max(h) as f64).min(1.0);
    if k < 1.0 {
        let c = |v: u32| ((v as f64 * k).round() as u32).max(1);
        a = a.resize_exact(c(w), c(h), imageops::FilterType::Triangle);
    }
    Ok(a.into_rgba8())
}
pub fn png(a: &RgbaImage) -> Vec<u8> {
    let mut o = std::io::Cursor::new(vec![]);
    let _ = a.write_to(&mut o, image::ImageFormat::Png);
    o.into_inner()
}
pub fn jpeg(a: &RgbaImage, chat: u8) -> Vec<u8> {
    let mut o = vec![];
    // JPEG không có độ trong, nên trải ảnh lên nền trắng
    let rgb = image::RgbImage::from_fn(a.width(), a.height(), |x, y| {
        let p = a.get_pixel(x, y).0;
        let f = |v: u8| ((v as u32 * p[3] as u32 + 255 * (255 - p[3] as u32) + 127) / 255) as u8;
        image::Rgb([f(p[0]), f(p[1]), f(p[2])])
    });
    let _ = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut o, chat).encode_image(&rgb);
    o
}
/// Thu nhỏ ảnh để gửi cho AI xem, kèm mã ảnh nhỏ để hiện lại trong cuộc trò chuyện
pub async fn anh_cho_ai(b: Vec<u8>) -> Result<(Anh, String), String> {
    let (du, nho) = lam_nen(move || {
        let a = mo_anh(&b, 1200)?;
        let k = 160.0 / a.width().max(a.height()) as f32;
        let c = |v: u32| ((v as f32 * k.min(1.0)) as u32).max(1);
        let n = imageops::resize(&a, c(a.width()), c(a.height()), imageops::FilterType::Triangle);
        Ok::<_, String>((png(&a), n))
    })
    .await??;
    let m = ma("n");
    crate::gd::dat_anh_nho(&m, &nho);
    Ok((Anh { loai: "image/png", du: Arc::new(du) }, m))
}

/// Giọng người dùng đưa vào: tên tệp và nội dung
pub type TepGiong = (String, Vec<u8>);
async fn song_tu(b: Vec<u8>) -> Result<Vec<f32>, String> {
    lam_nen(move || Ok(tieng::giai_ma::giai_ma(b)?.ve_hz(HZ).mono())).await?
}
async fn cat_giong(x: &[f32]) -> Result<String, String> {
    let (id, x) = (ma("g"), x.to_vec());
    let w = lam_nen(move || tieng::tron::wav(&[x], HZ)).await?;
    kho::ghi("am", &id, w).await?;
    Ok(id)
}
impl May {
    /// Cất ảnh của người dùng và trả về hình riêng để đặt vào cảnh
    pub async fn them_anh(&self, p: PathBuf) -> Result<HinhRieng, String> {
        let (ten, b) = doc_tep(p, 60).await?;
        let du = lam_nen(move || mo_anh(&b, 1280).map(|a| png(&a))).await??;
        let id = ma("a");
        kho::ghi("anh", &id, du).await?;
        let ten = ten.rsplit_once('.').map_or(ten.as_str(), |x| x.0);
        Ok(HinhRieng { ma: id.clone(), ten: ten.chars().take(40).collect(), svg: String::new(), anh: id })
    }

    // ---------- giọng ----------
    /// Dùng giọng người dùng đưa vào: một tệp cho cả video thì tự chia cho từng cảnh, nhiều tệp thì mỗi tệp một cảnh
    pub async fn nhap_giong(self: &Rc<Self>, ds: Vec<TepGiong>) -> Result<String, String> {
        let n = ds.len();
        let mut song = vec![];
        for (_, b) in ds {
            song.push(song_tu(b).await?);
        }
        debug_assert_eq!(n, song.len());
        self.dat_giong(song).await
    }
    /// Đặt các đoạn tiếng đã giải mã vào video
    pub async fn dat_giong(self: &Rc<Self>, mut ds: Vec<Vec<f32>>) -> Result<String, String> {
        let da = self.s.da.get();
        let co: Vec<usize> = (0..da.canh.len()).filter(|i| !da.canh[*i].loi.trim().is_empty()).collect();
        if co.is_empty() {
            return Err("Video chưa có lời. Viết hoặc dán lời trước, app mới biết chia giọng cho cảnh nào".into());
        }
        let hz = HZ as f32;
        let mut am: Vec<(usize, String)> = vec![];
        if ds.len() > 1 {
            if ds.len() != co.len() {
                return Err(format!(
                    "Có {} tệp mà video có {} cảnh có lời. Đưa đúng {} tệp, hoặc gộp thành một tệp để app tự chia",
                    ds.len(),
                    co.len(),
                    co.len()
                ));
            }
            for (i, x) in co.iter().zip(&ds) {
                let id = cat_giong(x).await?;
                am.push((*i, format!("kho/{id}@0-{:.2}", x.len() as f32 / hz)));
            }
        } else {
            let x = ds.pop().unwrap_or_default();
            if (x.len() as f32) < hz * 0.5 {
                return Err("Tệp này ngắn quá, không nghe thấy gì".into());
            }
            let nang: Vec<f32> = co
                .iter()
                .map(|i| {
                    loi_van::tach_tu(&da.canh[*i].loi).iter().map(|w| loi_van::nang(w, &da.ngu)).sum::<f32>().max(0.5)
                })
                .collect();
            let id = cat_giong(&x).await?;
            let k = lam_nen(move || tieng::khop::chia(&x, HZ, &nang)).await?;
            if k.len() != co.len() {
                return Err("App chưa chia được tệp này cho các cảnh".into());
            }
            am.extend(co.iter().zip(k).map(|(i, (a, b))| (*i, format!("kho/{id}@{a:.2}-{b:.2}"))));
        }
        self.nho();
        self.sua(|d| {
            for (i, a) in am {
                d.canh[i].am = a;
            }
        });
        let n = co.len();
        self.doc_canh(co).await?;
        Ok(format!("Đã đặt giọng của bạn vào {n} cảnh. Nghe thử, cảnh nào lệch thì kéo lại ở ngăn Từng cảnh"))
    }
    /// Một đoạn giọng dành riêng cho một cảnh
    pub async fn giong_mot_canh(self: &Rc<Self>, i: usize, x: Vec<f32>) -> Result<(), String> {
        let id = cat_giong(&x).await?;
        let dai = x.len() as f32 / HZ as f32;
        self.nho();
        self.sua(|d| {
            if let Some(c) = d.canh.get_mut(i) {
                c.am = format!("kho/{id}@0-{dai:.2}");
            }
        });
        self.doc_canh(vec![i]).await
    }
    pub async fn tep_mot_canh(self: &Rc<Self>, i: usize, b: Vec<u8>) -> Result<(), String> {
        self.giong_mot_canh(i, song_tu(b).await?).await
    }
    /// Bỏ giọng đưa vào, trở về giọng của app
    pub fn bo_giong_rieng(self: &Rc<Self>) {
        self.nho();
        self.sua(|d| {
            for c in &mut d.canh {
                if c.am.starts_with("kho/") {
                    c.am.clear();
                }
            }
        });
    }
    /// Nạp hình riêng của dự án (SVG do AI vẽ, ảnh người dùng) vào kho hình chung
    pub async fn nap_rieng(self: &Rc<Self>, da: &DuAn) {
        for r in &da.rieng {
            let khoa = format!("{}|{}|{}", r.ma, r.anh, loi::nhip::bam_chu(&r.svg));
            if self.rieng_co.borrow().contains(&khoa) {
                continue;
            }
            self.rieng_co.borrow_mut().insert(khoa);
            let anh = if r.anh.is_empty() {
                None
            } else {
                let b = kho::doc("anh", &r.anh).await.unwrap_or_default();
                match lam_nen(move || mo_anh(&b, 1280)).await.and_then(|r| r) {
                    Ok(a) => Some(a),
                    Err(_) => {
                        self.loi(format!("Ảnh «{}» không còn trong máy này. Mở cảnh đó rồi chọn lại ảnh nhé", r.ten));
                        continue;
                    }
                }
            };
            tho::dat_hinh_rieng(&r.ma, &r.ten, &r.svg, anh);
            self.s.hinh_ban.update(|x| *x += 1);
        }
    }
}

// ---------- thu âm ----------
thread_local! { static THU: RefCell<Option<Mic>> = const { RefCell::new(None) }; }
pub async fn bat_dau_thu() -> Result<(), String> {
    let m = Mic::bat().await?;
    THU.with(|t| *t.borrow_mut() = Some(m));
    Ok(())
}
/// Độ to lúc này của micro, 0 tới 1. `None` là không thu, hoặc micro vừa hỏng.
pub fn muc_thu() -> Option<f32> {
    THU.with(|t| {
        let t = t.borrow();
        let g = t.as_ref()?.thu.lock().unwrap_or_else(|e| e.into_inner());
        (!g.hong).then_some(g.muc)
    })
}
/// Dừng thu; `giu` là lấy bản thu, không thì bỏ
pub async fn dung_thu(giu: bool) -> Option<Vec<f32>> {
    let t = THU.with(|t| t.borrow_mut().take())?;
    lam_nen(move || {
        let x = t.xong();
        giu.then_some(x).filter(|x| !x.is_empty())
    })
    .await
    .ok()?
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn srt() {
        assert_eq!(
            bo_moc_gio("1\n00:00:01,000 --> 00:00:03,000\nXin chào\n\n2\n00:00:03,000 --> 00:00:05,000\nTạm biệt\n"),
            "Xin chào\nTạm biệt"
        );
    }
    #[test]
    fn chu_notepad() {
        let mut b = vec![0xff, 0xfe];
        b.extend("Mèo ơi".encode_utf16().flat_map(u16::to_le_bytes));
        assert_eq!(chu_tu(&b), "Mèo ơi");
        assert_eq!(chu_tu("\u{feff}Mèo".as_bytes()), "Mèo");
    }
    #[test]
    fn anh_thu_nho_va_nen() {
        let a = RgbaImage::from_fn(3000, 1000, |x, _| image::Rgba([(x / 12) as u8, 9, 9, 255]));
        let b = mo_anh(&png(&a), 1280).unwrap();
        assert_eq!((b.width(), b.height()), (1280, 427));
        assert!(jpeg(&b, 80).starts_with(&[0xff, 0xd8]));
        assert!(mo_anh(b"khong phai anh", 100).is_err());
        // chỗ trong suốt ra trắng, không ra đen
        let t = RgbaImage::from_pixel(16, 16, image::Rgba([0, 0, 0, 0]));
        let j = mo_anh(&jpeg(&t, 90), 100).unwrap();
        assert!(j.get_pixel(8, 8).0[0] > 250);
    }
}
