//! Cài app vào máy, gỡ app, xoá sạch dữ liệu. Không cần quyền quản trị: người dùng không chọn gì thì tệp của app nằm ở
//! `%LOCALAPPDATA%\Programs\XuongVideo`, chọn ổ khác thì nằm trong thư mục `XuongVideo` ở đó. Dữ liệu ở `%LOCALAPPDATA%\XuongVideo`.
use crate::{
    goi::{self, Goi},
    kho::loi_dia,
    trong_may::{self, con_trong},
};
use std::{
    ffi::OsString,
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

/// App luôn nằm trong thư mục riêng mang tên này, dù người dùng chọn ổ nào
const THU_MUC: &str = "XuongVideo";
/// Thư mục của AI trong máy
const AI: &str = "ai";
/// Phần ổ đĩa phải còn dư sau khi cài
const DU: u64 = 100 << 20;

// ---------- app nằm ở đâu ----------
fn bien(k: &str) -> Option<PathBuf> {
    std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from)
}
/// Lúc thử thì dặn sẵn chỗ cài bằng biến này, khỏi đụng tới app thật trong máy
const NOI_CAI: &str = "XUONG_VIDEO_NOI_CAI";
/// Chỗ đặt app khi người dùng không chọn gì
fn mac_dinh() -> PathBuf {
    if let Some(d) = bien(NOI_CAI) {
        return d;
    }
    let (nha, trong) = if cfg!(windows) { ("USERPROFILE", "AppData/Local") } else { ("HOME", ".local/share") };
    let goc = bien("LOCALAPPDATA").unwrap_or_else(|| bien(nha).unwrap_or_else(std::env::temp_dir).join(trong));
    goc.join("Programs").join(THU_MUC)
}
/// App đang được cài ở đâu trên máy này
pub fn dang_o() -> Option<PathBuf> {
    let so = noi_trong_so().filter(|_| bien(NOI_CAI).is_none());
    so.into_iter().chain([mac_dinh()]).find(|d| ban_da_cai(d).is_some())
}
/// Nơi đặt app: máy có rồi thì cài đè đúng chỗ đó
pub fn noi_cai() -> PathBuf {
    dang_o().unwrap_or_else(mac_dinh)
}
/// Thư mục của app đang chạy
pub fn noi_chay() -> PathBuf {
    std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)).unwrap_or_default()
}
/// Người dùng chọn thư mục `p` thì app nằm ở đâu. App có thư mục riêng ở trong đó, không trộn với tệp của họ.
pub fn noi_trong(p: &Path) -> PathBuf {
    // chọn trúng app đang có, hay một thư mục nằm trong nó
    if let Some(a) = p.ancestors().find(|a| ban_da_cai(a).is_some()) {
        return a.into();
    }
    if p.file_name().is_some_and(|t| t.eq_ignore_ascii_case(THU_MUC)) {
        p.into()
    } else {
        p.join(THU_MUC)
    }
}
/// `a` là `b` hoặc nằm trong `b`. Windows không phân biệt chữ hoa chữ thường.
pub fn nam_trong(a: &Path, b: &Path) -> bool {
    let thuong = |p: &Path| PathBuf::from(p.to_string_lossy().to_lowercase());
    !b.as_os_str().is_empty() && thuong(a).starts_with(thuong(b))
}
pub fn cung_cho(a: &Path, b: &Path) -> bool {
    nam_trong(a, b) && nam_trong(b, a)
}
/// Để tệp vào thư mục `d` thì có ngày app xoá mất không: chỗ để dữ liệu bị xoá khi gỡ, các ngăn của app nằm cạnh tệp chạy
/// bị thay khi cập nhật. Thư mục người dùng tự tạo ngay trong chỗ cài app thì không bao giờ bị đụng tới.
pub fn app_hay_don(d: &Path, app: &Path, du_lieu: &Path) -> bool {
    let mut ngan = CUA_APP.into_iter().chain([AI]);
    nam_trong(d, du_lieu) || ban_da_cai(app).is_some() && ngan.any(|t| nam_trong(d, &app.join(t)))
}
/// Ổ đĩa của một đường dẫn, dạng «D:»
#[cfg(windows)]
pub fn o_dia(p: &Path) -> Option<String> {
    match p.components().next()? {
        std::path::Component::Prefix(x) => {
            Some(x.as_os_str().to_string_lossy().trim_start_matches(r"\\?\").to_uppercase())
        }
        _ => None,
    }
}
/// Trên Linux chỉ dùng để thử: thư mục tên «o_d» coi như ổ D
#[cfg(not(windows))]
pub fn o_dia(p: &Path) -> Option<String> {
    let o = p.iter().filter_map(|t| t.to_str()).find_map(|t| t.strip_prefix("o_"))?;
    Some(format!("{}:", o.to_uppercase()))
}
/// Trong thư mục này có gì trùng tên với đồ của app mà lại không phải của app không. Có thì cài vào là mất đồ của người ta.
fn vuong(app: &Path) -> bool {
    let la = |con: &str, cua_app: &dyn Fn(&str) -> bool| {
        let mut ds = fs::read_dir(app.join(con)).into_iter().flatten().flatten();
        ds.any(|f| !cua_app(&f.file_name().to_string_lossy()))
    };
    let phan = |t: &str| goi::PHAN.contains(&t);
    app.is_file()
        || ban_da_cai(app).is_none()
            && (la(goi::KHO, &phan)
                || la("moi", &|t| phan(t) || ["app", "tai", "dang_tai.txt", goi::TEP].contains(&t))
                || la("cu", &|t| phan(t) || [goi::EXE, goi::GIAY_PHEP].contains(&t))
                || la(AI, &|t| t.starts_with(trong_may::TEP)))
}
/// Những chỗ ghi được mà vẫn không nên đặt app vào. `bien` tra biến môi trường của máy.
fn khong_nen(app: &Path, bien: &dyn Fn(&str) -> Option<OsString>) -> Option<&'static str> {
    let trong = |ds: &[&str]| ds.iter().filter_map(|k| bien(k)).any(|d| nam_trong(app, Path::new(&d)));
    // bộ cài có khi được mở bằng quyền quản trị nên ghi vào đây vẫn được, nhưng sau đó app không tự cập nhật nổi
    if trong(&["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432", "SystemRoot"]) {
        return Some("Chỗ này chỉ người quản trị mới ghi được, app sẽ không tự cập nhật nổi. Chọn chỗ khác nhé");
    }
    // app và AI trong máy nặng vài GB sẽ bị tải hết lên mạng
    trong(&["OneDrive", "OneDriveConsumer", "OneDriveCommercial"])
        .then_some("OneDrive đang chép mọi thứ trong thư mục này lên mạng, app sẽ rất chậm. Chọn chỗ khác nhé")
}
/// Cài vào đây được không, khi app cần `can` byte. Được thì cho biết ổ này còn trống bao nhiêu, không thì nói lý do.
pub fn xem_noi(app: &Path, du_lieu: &Path, can: u64) -> Result<Option<u64>, String> {
    // thư mục của máy khác trong mạng thì Windows cứ hỏi lại mỗi lần mở app
    let o_may = !cfg!(windows) || o_dia(app).is_some_and(|o| o.len() == 2);
    if !app.is_absolute() || app.file_name().is_none() || !o_may {
        return Err("Chọn một thư mục trên ổ đĩa của máy nhé".into());
    }
    // Windows không mở nổi chương trình có đường dẫn dài hơn 260 chữ
    if app.to_string_lossy().chars().count() > 200 {
        return Err("Đường dẫn này dài quá. Chọn thư mục ở ngoài hơn nhé".into());
    }
    if nam_trong(app, du_lieu) || nam_trong(du_lieu, app) {
        return Err("App đang giữ video và cài đặt của bạn ở thư mục này. Chọn chỗ khác nhé".into());
    }
    if let Some(e) = khong_nen(app, &|k| std::env::var_os(k)) {
        return Err(e.into());
    }
    if vuong(app) {
        return Err(format!("Trong «{}» đang có thứ khác trùng tên với đồ của app. Chọn chỗ khác nhé", app.display()));
    }
    let goc = app.ancestors().find(|d| d.is_dir()).ok_or("Không thấy ổ đĩa này. Chọn chỗ khác nhé")?;
    let thu = goc.join(format!(".xuong_video_thu_{}", std::process::id()));
    fs::create_dir(&thu).map_err(|e| loi_dia(&e))?;
    let ghi = fs::write(thu.join("a"), "a");
    let _ = fs::remove_dir_all(&thu);
    ghi.map_err(|e| loi_dia(&e))?;
    let trong = con_trong(goc);
    if let Some(c) = trong.filter(|c| *c < can + DU) {
        let mb = |n: u64| n.div_ceil(1_000_000);
        return Err(format!("Ổ này chỉ còn trống {} MB, cần {} MB. Chọn ổ khác nhé", mb(c), mb(can + DU)));
    }
    Ok(trong)
}
/// Tệp của AI trong máy ở một thư mục, kể cả đang tải dở. Tệp khác ai đó để vào thì không tính.
fn tep_ai(d: &Path) -> Vec<PathBuf> {
    let la = |f: &fs::DirEntry| {
        f.file_name().to_string_lossy().starts_with(trong_may::TEP) && f.file_type().is_ok_and(|t| t.is_file())
    };
    fs::read_dir(d).into_iter().flatten().flatten().filter(la).map(|f| f.path()).collect()
}
fn co_ai(d: &Path) -> bool {
    !tep_ai(d).is_empty()
}
fn nang_ai(d: &Path) -> u64 {
    tep_ai(d).iter().map(|f| nang(f)).sum()
}
/// AI trong máy nặng vài GB nên đi theo app: app ở ổ khác với thư mục dữ liệu thì nó nằm ngay cạnh app
fn cho_ai(app: &Path, du_lieu: &Path) -> PathBuf {
    if o_dia(app) == o_dia(du_lieu) { du_lieu } else { app }.join(AI)
}
/// AI trong máy đang nằm ở đâu, hoặc sẽ được tải về đâu
pub fn noi_ai(app: &Path, du_lieu: &Path) -> PathBuf {
    let trong_dl = du_lieu.join(AI);
    if ban_da_cai(app).is_none() {
        return trong_dl;
    }
    let dung = cho_ai(app, du_lieu);
    if co_ai(&dung) {
        return dung;
    }
    [trong_dl, app.join(AI)].into_iter().find(|d| co_ai(d)).unwrap_or(dung)
}
/// Bản đang cài ở một thư mục
pub fn ban_da_cai(app: &Path) -> Option<String> {
    Goi::doc(app).filter(|_| app.join(goi::EXE).is_file()).map(|g| g.ban)
}

// ---------- cài ----------
/// Bộ cài: số bản và cỡ của app khi bung ra
pub struct BoCai {
    pub goi: Goi,
    pub nang: u64,
    tep: PathBuf,
}
impl BoCai {
    /// Tệp này có phải là bộ cài không
    pub fn mo(tep: &Path) -> Option<BoCai> {
        let (mut z, dau) = goi::goi_kem(tep)?;
        let nang = dau + (0..z.len()).filter_map(|i| z.by_index_raw(i).ok().map(|f| f.size())).sum::<u64>();
        Some(BoCai { goi: goi::ke(&mut z)?, nang, tep: tep.into() })
    }
    /// AI trong máy có phải đi theo khi app chuyển từ `cu` sang `app` không: đang ở đâu, sẽ tới đâu
    fn ai_di_theo(&self, app: &Path, cu: Option<&Path>, du_lieu: &Path) -> Option<(PathBuf, PathBuf)> {
        let (tu, toi) = (noi_ai(khac_cho(app, cu)?, du_lieu), cho_ai(app, du_lieu));
        (!cung_cho(&tu, &toi) && co_ai(&tu) && !co_ai(&toi)).then_some((tu, toi))
    }
    /// Cỡ của AI trong máy phải chép sang ổ khác khi app chuyển từ `cu` sang `app`
    pub fn ai_phai_chep(&self, app: &Path, cu: Option<&Path>, du_lieu: &Path) -> u64 {
        let d = self.ai_di_theo(app, cu, du_lieu).filter(|(tu, toi)| o_dia(tu) != o_dia(toi));
        d.map_or(0, |(tu, _)| nang_ai(&tu))
    }
    /// Cài vào `app`. Máy đang có app ở chỗ khác (`cu`) thì chuyển hẳn sang chỗ mới: AI trong máy đi theo, chỗ cũ được dọn.
    /// Chỗ mới đủ hết rồi mới đụng tới chỗ cũ, nên dừng hay hỏng giữa chừng thì app cũ còn nguyên.
    pub fn cai_hay_chuyen(
        &self,
        app: &Path,
        cu: Option<&Path>,
        du_lieu: &Path,
        ngoai_man: bool,
        tien: &mut dyn FnMut(f32) -> bool,
    ) -> Result<bool, String> {
        let ai = self.ai_phai_chep(app, cu, du_lieu);
        xem_noi(app, du_lieu, self.nang + ai)?;
        let theo = self.ai_di_theo(app, cu, du_lieu);
        let tam = cho_ai(app, du_lieu).with_extension(DANG_CHUYEN);
        let bo = || {
            let _ = goi::xoa(&tam);
            let _ = fs::remove_dir(app);
        };
        let k = ai as f32 / (ai + self.nang) as f32;
        if let Some((tu, _)) = theo.as_ref().filter(|_| ai > 0) {
            let mut da = 0;
            let r = chep(tu, &tam, &mut |n| {
                da += n;
                tien(k * da as f32 / ai as f32)
            });
            if !matches!(r, Ok(true)) {
                bo();
                return r.map_err(|e| loi_dia(&e));
            }
        }
        let r = self.cai(app, ngoai_man, &mut |x| tien(k + (1.0 - k) * x));
        if !matches!(r, Ok(true)) {
            bo();
            return r;
        }
        // từ đây chỗ mới đã đủ để chạy, dọn chỗ cũ không hết cũng không sao
        if let Some((tu, toi)) = theo {
            let r = doi_ai(if ai > 0 { &tam } else { &tu }, &toi);
            let _ = if r.is_ok() { xoa_ai(&tu) } else { goi::xoa(&tam) };
        }
        if let Some(cu) = khac_cho(app, cu) {
            for t in CUA_APP {
                let _ = goi::xoa(&cu.join(t));
            }
            let _ = xoa_ai(&cu.join(AI));
            let _ = fs::remove_dir(cu);
        }
        Ok(true)
    }
    /// Bung app vào chỗ. Đã có bản khác thì chỉ thay những phần đã đổi. `tien` nhận số từ 0 tới 1 và trả về false
    /// khi muốn dừng; dừng thì hàm trả về false và app cũ (nếu có) còn nguyên.
    fn cai(&self, app: &Path, ngoai_man: bool, tien: &mut dyn FnMut(f32) -> bool) -> Result<bool, String> {
        let dia = |e: io::Error| loi_dia(&e);
        fs::create_dir_all(app).map_err(dia)?;
        let moi = app.join("moi");
        goi::xoa(&moi).map_err(dia)?;
        let thieu = self.goi.thieu(app);
        let (mut z, dau) = goi::goi_kem(&self.tep).ok_or("Bộ cài bị thiếu, tải lại giúp mình")?;
        let phan = |p: &Path| -> Option<PathBuf> {
            let p = p.strip_prefix(goi::KHO).ok()?;
            let ten = p.components().next()?.as_os_str().to_str()?;
            thieu.iter().any(|t| t == ten).then(|| p.to_path_buf())
        };
        let tong = (0..z.len())
            .filter_map(|i| z.by_index_raw(i).ok().filter(|f| f.name().is_ok_and(|t| phan(Path::new(&*t)).is_some())).map(|f| f.size()))
            .sum::<u64>()
            + dau;
        let mut da = 0u64;
        let mut them = |n: u64| {
            da += n;
            tien(da as f32 / tong.max(1) as f32)
        };
        let xong = goi::bung(&mut z, &moi, phan, &mut them).and_then(|co| {
            if !co {
                return Ok(false);
            }
            // tệp chạy của app chính là phần đầu của bộ cài, trước gói zip
            fs::create_dir_all(moi.join("app"))?;
            let mut f = fs::File::open(&self.tep)?.take(dau);
            let n = io::copy(&mut f, &mut fs::File::create(moi.join("app").join(goi::EXE))?)?;
            if n != dau {
                return Err(io::Error::other("bộ cài bị thiếu"));
            }
            let doi = |p: &Path| (p == Path::new(goi::GIAY_PHEP)).then(|| p.to_path_buf());
            goi::bung(&mut z, &moi.join("app"), doi, &mut |_| true)?;
            Ok(them(dau))
        });
        match xong {
            Ok(true) => {}
            Ok(false) => {
                goi::xoa(&moi).map_err(dia)?;
                let _ = fs::remove_dir(app);
                return Ok(false);
            }
            Err(e) => {
                let _ = goi::xoa(&moi);
                return Err(loi_dia(&e));
            }
        }
        goi::xep_hang(app, &self.goi).map_err(dia)?;
        goi::ap_dung(app).map_err(dia)?;
        goi::don_cu(app);
        dat_loi_tat(app, ngoai_man);
        ghi_so(app, &self.goi.ban);
        Ok(true)
    }
}

/// App đang có ở chỗ khác. Không thấy app nằm ở `cu` thì coi như không có, để khỏi dọn nhầm thư mục của người ta.
fn khac_cho<'a>(app: &Path, cu: Option<&'a Path>) -> Option<&'a Path> {
    cu.filter(|c| !cung_cho(c, app) && ban_da_cai(c).is_some())
}
/// Đuôi tên của thư mục AI đang chép dở sang chỗ mới
const DANG_CHUYEN: &str = "dang_chuyen";
/// Dời AI trong máy sang thư mục khác trên cùng ổ đĩa
fn doi_ai(tu: &Path, toi: &Path) -> io::Result<()> {
    fs::create_dir_all(toi)?;
    for f in tep_ai(tu) {
        goi::thu_lai(|| fs::rename(&f, toi.join(f.file_name().unwrap_or_default())))?;
    }
    let _ = fs::remove_dir(tu);
    Ok(())
}
fn xoa_ai(d: &Path) -> io::Result<()> {
    for f in tep_ai(d) {
        goi::xoa(&f)?;
    }
    let _ = fs::remove_dir(d);
    Ok(())
}
/// Chép AI trong máy từ thư mục `tu` sang thư mục `toi`. `tien` nhận số byte vừa chép, trả về false khi muốn dừng.
fn chep(tu: &Path, toi: &Path, tien: &mut dyn FnMut(u64) -> bool) -> io::Result<bool> {
    goi::xoa(toi)?;
    fs::create_dir_all(toi)?;
    let mut b = vec![0u8; 4 << 20];
    for f in tep_ai(tu) {
        let (mut a, mut c) = (fs::File::open(&f)?, fs::File::create(toi.join(f.file_name().unwrap_or_default()))?);
        loop {
            let n = a.read(&mut b)?;
            if n == 0 {
                break;
            }
            c.write_all(&b[..n])?;
            if !tien(n as u64) {
                return Ok(false);
            }
        }
        // bản gốc sắp bị xoá nên bản chép phải nằm hẳn trên đĩa
        c.sync_all()?;
    }
    Ok(true)
}

// ---------- gỡ ----------
/// Mọi thứ của app trong thư mục của nó. Gỡ hay dọn chỗ cũ thì chỉ đụng tới những tên này.
const CUA_APP: [&str; 7] = [goi::KHO, "moi", "cu", "ai.dang_chuyen", goi::GIAY_PHEP, goi::EXE, goi::TEP];
/// Những gì đang có trên máy, để người dùng biết gỡ là mất gì
#[derive(Clone, Default, Debug, PartialEq)]
pub struct DangCo {
    pub app: u64,
    /// số video đang sửa dở, đã lưu trong app
    pub du_an: usize,
    pub co_khoa: bool,
    /// AI trong máy
    pub ai: u64,
    /// mọi dữ liệu khác của app
    pub khac: u64,
    /// video đã xuất: số tệp và dung lượng
    pub phim: usize,
    pub phim_nang: u64,
}
fn nang(p: &Path) -> u64 {
    match fs::symlink_metadata(p) {
        Ok(m) if m.is_dir() => fs::read_dir(p).into_iter().flatten().flatten().map(|f| nang(&f.path())).sum(),
        Ok(m) if m.is_file() => m.len(),
        _ => 0,
    }
}
/// `phim` là những tệp app đã lưu ra máy, xem `xuat::da_luu`
pub fn dang_co(app: &Path, du_lieu: &Path, phim: &[PathBuf]) -> DangCo {
    let ai = nang(&du_lieu.join(AI));
    let ten = |f: &fs::DirEntry| f.file_name().to_string_lossy().ends_with(".muc.json");
    DangCo {
        app: CUA_APP.iter().map(|t| nang(&app.join(t))).sum(),
        du_an: fs::read_dir(du_lieu.join("du_an")).into_iter().flatten().flatten().filter(ten).count(),
        co_khoa: crate::khoa::co(du_lieu),
        ai: ai + if ban_da_cai(app).is_some() { nang_ai(&app.join(AI)) } else { 0 },
        khac: nang(du_lieu).saturating_sub(ai),
        phim: phim.len(),
        phim_nang: phim.iter().map(|p| nang(p)).sum(),
    }
}
/// Đây có đúng là thư mục dữ liệu của app không. Nhầm một li là mất đồ của người dùng, nên thấy lạ thì không xoá.
fn xoa_duoc(du_lieu: &Path) -> bool {
    let ten =
        du_lieu.file_name().is_some_and(|t| t == THU_MUC) || bien("XUONG_VIDEO_DU_LIEU").is_some_and(|d| d == du_lieu);
    ten && du_lieu.is_absolute() && du_lieu.components().count() > 2
}
/// Xoá mọi thứ app nhớ: video đang sửa, khoá AI, AI trong máy, cài đặt. Chỉ đụng tới thư mục dữ liệu của app,
/// và AI trong máy khi nó nằm cạnh app.
pub fn xoa_du_lieu(app: &Path, du_lieu: &Path) -> Result<(), String> {
    if !xoa_duoc(du_lieu) {
        return Err("Chỗ để dữ liệu của app hơi lạ nên mình không xoá".into());
    }
    let ai = if ban_da_cai(app).is_some() { xoa_ai(&app.join(AI)) } else { Ok(()) };
    ai.and_then(|_| goi::xoa(du_lieu)).map_err(|e| format!("Chưa xoá hết được dữ liệu. {}", loi_dia(&e)))
}
/// Xoá những video đã lưu ra máy. Chỉ xoá tệp, không bao giờ xoá thư mục.
fn xoa_phim(phim: &[PathBuf]) -> Result<(), String> {
    for p in phim.iter().filter(|p| p.is_file()) {
        goi::thu_lai(|| fs::remove_file(p)).map_err(|e| format!("Chưa xoá được «{}». {}", p.display(), loi_dia(&e)))?;
    }
    Ok(())
}
/// Gỡ app và mọi dữ liệu của nó. `phim` là những video đã lưu ra máy mà người dùng muốn xoá luôn, không muốn thì để trống.
/// Tệp đang chạy được dời ra ngoài; trả về chỗ mới của nó để dọn nốt sau khi tắt.
pub fn go(app: &Path, du_lieu: &Path, phim: &[PathBuf]) -> Result<Option<PathBuf>, String> {
    // app chạy thẳng, không qua bộ cài, thì quanh nó là đồ của người dùng
    if ban_da_cai(app).is_none() {
        return Err("App này không qua bộ cài nên không có gì để gỡ, xoá tệp chạy là xong".into());
    }
    xoa_phim(phim)?;
    xoa_du_lieu(app, du_lieu)?;
    xoa_loi_tat();
    let dia = |e: io::Error| format!("Chưa gỡ hết được app. {}", loi_dia(&e));
    // đang đứng trong thư mục nào thì Windows không cho xoá thư mục đó
    let _ = std::env::set_current_dir(std::env::temp_dir());
    let exe = app.join(goi::EXE);
    let dang_chay = std::env::current_exe().is_ok_and(|e| cung_tep(&e, &exe));
    // chỉ xoá đúng những gì bộ cài đã đặt vào; tệp kê để cuối, còn nó thì còn gỡ lại được
    for t in CUA_APP.into_iter().filter(|t| *t != goi::TEP && !(dang_chay && *t == goi::EXE)) {
        goi::xoa(&app.join(t)).map_err(dia)?;
    }
    let con = if dang_chay {
        // Windows cho đổi tên tệp đang chạy nhưng chỉ trong cùng một ổ đĩa. App ở ổ khác với thư mục tạm thì để cạnh
        // thư mục app. Chỗ đó cũng không cho ghi thì để nguyên, đợi app tắt rồi xoá.
        let ten = format!("xuong-video-go-{}.exe", std::process::id());
        let cho = [std::env::temp_dir().join(&ten), app.with_file_name(&ten)];
        Some(cho.into_iter().find(|t| fs::rename(&exe, t).is_ok()).unwrap_or(exe))
    } else {
        None
    };
    goi::xoa(&app.join(goi::TEP)).map_err(dia)?;
    xoa_so();
    let _ = fs::remove_dir(app);
    Ok(con)
}
fn cung_tep(a: &Path, b: &Path) -> bool {
    matches!((fs::canonicalize(a), fs::canonicalize(b)), (Ok(a), Ok(b)) if a == b)
}
/// Dọn nốt tệp chạy đã dời đi lúc gỡ. Một chương trình không tự xoá mình khi đang chạy được,
/// nên nhờ Windows xoá sau khi app tắt.
pub fn don_tep_cuoi(tam: &Path, app: &Path) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const KHONG_CUA_SO: u32 = 0x0800_0000;
        // chỉ đưa vào câu lệnh những tên không có dấu cách hay ký hiệu lạ
        let sach = |t: &&str| t.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.'));
        let ten = |p: &Path| p.file_name().and_then(|t| t.to_str()).filter(sach).map(String::from);
        let (Some(d), Some(t)) = (tam.parent(), ten(tam)) else { return };
        let (dung, t, roi) = match (d.parent(), ten(d)) {
            // tệp còn nằm trong thư mục app: đứng ở ngoài mà xoá, xong thì bỏ luôn thư mục trống đó
            (Some(ngoai), Some(a)) if d == app => (ngoai, format!("{a}\\{t}"), format!(" else rd {a}")),
            _ => (d, t, String::new()),
        };
        // còn ai giữ app vừa tắt (như cửa sổ Cài đặt của Windows) thì chưa xoá được, nên mỗi giây thử lại một lần
        let xoa = format!("if exist {t} (del /f /q {t} & ping -n 2 127.0.0.1 >nul){roi}");
        let lenh = format!("/d /c \"for /l %i in (1,1,90) do {xoa}\"");
        let _ =
            std::process::Command::new("cmd.exe").raw_arg(lenh).current_dir(dung).creation_flags(KHONG_CUA_SO).spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = fs::remove_file(tam).and_then(|_| fs::remove_dir(app));
    }
}

// ---------- biểu tượng ngoài màn hình và trong menu Start ----------
#[cfg(windows)]
fn loi_tat() -> [Option<PathBuf>; 2] {
    use windows_sys::Win32::UI::Shell::{FOLDERID_Desktop, FOLDERID_Programs};
    [&FOLDERID_Programs, &FOLDERID_Desktop]
        .map(|d| crate::he::thu_muc_quen(d).map(|d| d.join(format!("{}.lnk", crate::TEN))))
}
#[cfg(windows)]
fn dat_loi_tat(app: &Path, ngoai_man: bool) {
    use windows::{
        core::{Interface, HSTRING},
        Win32::{
            System::Com::{CoCreateInstance, CoInitializeEx, IPersistFile, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED},
            UI::Shell::{IShellLinkW, ShellLink},
        },
    };
    let exe = app.join(goi::EXE);
    let tao = |lnk: &Path| -> windows::core::Result<()> {
        // SAFETY: gọi COM đúng thứ tự trên một luồng, mọi chuỗi sống tới hết lời gọi
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            l.SetPath(&HSTRING::from(exe.as_path()))?;
            l.SetWorkingDirectory(&HSTRING::from(app))?;
            l.SetIconLocation(&HSTRING::from(exe.as_path()), 0)?;
            l.SetDescription(&HSTRING::from("Làm video từ một câu"))?;
            l.cast::<IPersistFile>()?.Save(&HSTRING::from(lnk), true)
        }
    };
    let [menu, man] = loi_tat();
    // app vừa chuyển chỗ thì biểu tượng cũ trỏ vào chỗ trống
    if let Some(l) = man.as_ref().filter(|_| !ngoai_man) {
        let _ = goi::xoa(l);
    }
    for l in menu.into_iter().chain(man.filter(|_| ngoai_man)) {
        let _ = tao(&l);
    }
}
#[cfg(windows)]
fn xoa_loi_tat() {
    for l in loi_tat().into_iter().flatten() {
        let _ = goi::xoa(&l);
    }
}
#[cfg(not(windows))]
fn dat_loi_tat(_: &Path, _: bool) {}
#[cfg(not(windows))]
fn xoa_loi_tat() {}

// ---------- mục «Xưởng video» trong Cài đặt > Ứng dụng của Windows ----------
#[cfg(windows)]
const SO: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\XuongVideo";
/// Ghi vào sổ của Windows để gỡ app được từ phần Cài đặt. Gọi lại sau mỗi lần cập nhật cho đúng số bản.
#[cfg(windows)]
pub fn ghi_so(app: &Path, ban: &str) {
    use crate::he::rong;
    use windows_sys::Win32::System::Registry::{RegSetKeyValueW, HKEY_CURRENT_USER, REG_DWORD, REG_SZ};
    let exe = app.join(goi::EXE).display().to_string();
    let chu = |ten: &str, gt: &str| {
        let (k, t, v) = (rong(SO), rong(ten), rong(gt));
        // SAFETY: các chuỗi kết thúc bằng 0, cỡ dữ liệu tính bằng byte và gồm cả số 0 cuối
        unsafe {
            RegSetKeyValueW(HKEY_CURRENT_USER, k.as_ptr(), t.as_ptr(), REG_SZ, v.as_ptr().cast(), v.len() as u32 * 2);
        }
    };
    let so = |ten: &str, gt: u32| {
        let (k, t) = (rong(SO), rong(ten));
        // SAFETY: như trên, dữ liệu là một số 4 byte sống tới hết lời gọi
        unsafe {
            RegSetKeyValueW(HKEY_CURRENT_USER, k.as_ptr(), t.as_ptr(), REG_DWORD, (&raw const gt).cast(), 4);
        }
    };
    chu("DisplayName", crate::TEN);
    chu("DisplayVersion", ban);
    chu("Publisher", crate::TEN);
    chu("DisplayIcon", &exe);
    chu("InstallLocation", &app.display().to_string());
    chu("UninstallString", &format!("\"{exe}\" --go"));
    chu("QuietUninstallString", &format!("\"{exe}\" --go --im"));
    so("EstimatedSize", (nang(app) >> 10) as u32);
    so("NoModify", 1);
    so("NoRepair", 1);
}
/// Lần cài trước nằm ở đâu
#[cfg(windows)]
fn noi_trong_so() -> Option<PathBuf> {
    use crate::he::rong;
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_SZ};
    let (k, t) = (rong(SO), rong("InstallLocation"));
    let mut b = vec![0u16; 2048];
    let mut n = b.len() as u32 * 2;
    // SAFETY: hai chuỗi kết thúc bằng 0, `n` là cỡ chỗ chứa tính bằng byte và nhận lại cỡ thật, gồm cả số 0 cuối
    let r = unsafe {
        let loai = std::ptr::null_mut();
        RegGetValueW(HKEY_CURRENT_USER, k.as_ptr(), t.as_ptr(), RRF_RT_REG_SZ, loai, b.as_mut_ptr().cast(), &mut n)
    };
    let p = PathBuf::from(std::ffi::OsString::from_wide(b.get(..(n as usize / 2).saturating_sub(1))?));
    (r == 0 && p.is_absolute()).then_some(p)
}
#[cfg(windows)]
fn xoa_so() {
    use windows_sys::Win32::System::Registry::{RegDeleteTreeW, HKEY_CURRENT_USER};
    let k = crate::he::rong(SO);
    // SAFETY: chuỗi kết thúc bằng 0; chỉ xoá đúng mục của app
    unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, k.as_ptr()) };
}
#[cfg(not(windows))]
pub fn ghi_so(_: &Path, _: &str) {}
#[cfg(not(windows))]
fn noi_trong_so() -> Option<PathBuf> {
    None
}
#[cfg(not(windows))]
fn xoa_so() {}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::goi::{thu::*, EXE, GIAY_PHEP, TEP};

    fn bo_cai(p: &Path, g: &Goi) {
        let k = serde_json::to_vec(g).unwrap();
        let mut ds: Vec<(String, Vec<u8>)> = vec![(TEP.into(), k), (GIAY_PHEP.into(), "giấy phép".into())];
        for t in g.phan.keys().filter(|t| *t != "app") {
            ds.push((format!("kho/{t}/a.txt"), format!("{t} {}", g.ban).into_bytes()));
        }
        let ds: Vec<(&str, &[u8])> = ds.iter().map(|(a, b)| (a.as_str(), b.as_slice())).collect();
        nen(p, format!("exe {}", g.ban).as_bytes(), &ds);
    }
    fn doc(p: PathBuf) -> String {
        fs::read_to_string(p).unwrap_or_default()
    }

    #[test]
    fn cai_moi_cai_de_roi_go() {
        let d = thu_muc("cai");
        let (app, dl, phim) = (d.join("Programs/XuongVideo"), d.join("XuongVideo"), d.join("Video/Xưởng video"));
        bo_cai(&d.join("cai1.exe"), &goi("0.3.0", &[("app", "1"), ("giong", "g1"), ("mau", "m1")]));
        let b = BoCai::mo(&d.join("cai1.exe")).unwrap();
        assert_eq!((ban_da_cai(&app), b.goi.ban.as_str()), (None, "0.3.0"));
        // bấm dừng giữa chừng thì không để lại gì
        assert_eq!(b.cai(&app, true, &mut |_| false), Ok(false));
        assert!(!app.exists());
        let mut cuoi = 0.0;
        assert_eq!(
            b.cai(&app, true, &mut |x| {
                assert!(x >= cuoi && x <= 1.0);
                cuoi = x;
                true
            }),
            Ok(true)
        );
        assert_eq!((cuoi, ban_da_cai(&app).as_deref()), (1.0, Some("0.3.0")));
        assert_eq!((doc(app.join(EXE)), doc(app.join(GIAY_PHEP))), ("exe 0.3.0".into(), "giấy phép".into()));
        assert_eq!(doc(app.join("kho/giong/a.txt")), "giong 0.3.0");
        assert!(!app.join("moi").exists() && !app.join("cu").exists());
        // người dùng tạo thư mục video ngay cạnh app: cài đè, gỡ rồi cài lại đều không được đụng tới
        let canh = app.join("Phim của tôi");
        viet(canh.join("Mưa.mp4"), "mưa");
        // cài đè bản mới: phần không đổi giữ nguyên
        bo_cai(&d.join("cai2.exe"), &goi("0.3.1", &[("app", "2"), ("giong", "g1"), ("mau", "m2")]));
        assert_eq!(BoCai::mo(&d.join("cai2.exe")).unwrap().cai(&app, false, &mut |_| true), Ok(true));
        assert_eq!(ban_da_cai(&app).as_deref(), Some("0.3.1"));
        assert_eq!((doc(app.join("kho/giong/a.txt")), doc(app.join("kho/mau/a.txt"))), ("giong 0.3.0".into(), "mau 0.3.1".into()));

        // dữ liệu của người dùng
        for (t, b) in [("du_an/a1.json", "{}"), ("du_an/a1.muc.json", "{}"), ("ai/mo_hinh.gguf", "12345"), ("nho.json", "{}")] {
            let p = dl.join(t);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, b).unwrap();
        }
        fs::write(dl.join("ai_config.json"), r#"{"api_keys":{"gemini":"abc"}}"#).unwrap();
        fs::create_dir_all(&phim).unwrap();
        for t in ["Mèo.mp4", "Mèo.srt", "ghi chú của tôi.docx"] {
            fs::write(phim.join(t), "123").unwrap();
        }
        fs::write(app.join("tệp của tôi.txt"), "giữ lại").unwrap();
        let da_luu = [phim.join("Mèo.mp4"), phim.join("Mèo.srt")];
        for t in ["kho", "KHO/giong", "moi", "cu/x", "ai", "ai.dang_chuyen"] {
            assert!(app_hay_don(&app.join(t), &app, &dl), "{t}");
        }
        assert!(app_hay_don(&dl, &app, &dl) && app_hay_don(&dl.join("Phim"), &app, &dl));
        for p in [&canh, &app, &phim, &app.join("kho phim"), &d.join("Programs")] {
            assert!(!app_hay_don(p, &app, &dl), "{}", p.display());
        }
        let c = dang_co(&app, &dl, &da_luu);
        assert_eq!((c.du_an, c.co_khoa, c.ai, c.phim, c.phim_nang), (1, true, 5, 2, 6));

        // gỡ mà giữ video đã xuất
        assert_eq!(go(&app, &dl, &[]), Ok(None));
        assert!(!dl.exists() && !app.join(EXE).exists() && !app.join(goi::KHO).exists() && !app.join(TEP).exists());
        assert_eq!(doc(app.join("tệp của tôi.txt")), "giữ lại", "tệp lạ trong thư mục app thì không đụng tới");
        assert!(da_luu.iter().all(|p| p.is_file()));
        assert_eq!((ds(&app).len(), doc(canh.join("Mưa.mp4"))), (2, "mưa".into()));
        // cài lại ngay chỗ đó rồi gỡ, lần này xoá luôn video
        fs::remove_file(app.join("tệp của tôi.txt")).unwrap();
        assert!(xem_noi(&app, &dl, 1000).is_ok());
        assert_eq!(b.cai(&app, true, &mut |_| true), Ok(true));
        let ca = [&da_luu[..], &[canh.join("Mưa.mp4")]].concat();
        assert_eq!(go(&app, &dl, &ca), Ok(None));
        assert_eq!((ds(&app).len(), ds(&canh).len()), (1, 0));
        crate::xuat::don_noi_luu(&[canh], &app);
        assert!(!app.exists(), "chỗ cài app chỉ còn cái vỏ trống thì bỏ luôn");
        assert_eq!(fs::read_dir(&phim).unwrap().count(), 1, "chỉ còn tệp ghi chú của người dùng");
        fs::remove_dir_all(&d).unwrap();
    }
    /// Chỉ hỏi có được xoá không chứ không xoá thử
    #[test]
    fn khong_xoa_nham_cho() {
        let d = std::env::temp_dir();
        assert!(xoa_duoc(&d.join("XuongVideo")));
        for la in [d.as_path(), &d.join("Ảnh cưới"), Path::new(""), Path::new("tuong/doi/XuongVideo")] {
            assert!(!xoa_duoc(la), "{}", la.display());
        }
        assert!(d.ancestors().all(|x| !xoa_duoc(x)));
    }
    fn viet(p: PathBuf, t: &str) {
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, t).unwrap();
    }
    fn ds(d: &Path) -> Vec<String> {
        let ten = |f: fs::DirEntry| f.file_name().to_string_lossy().into_owned();
        let mut v: Vec<String> = fs::read_dir(d).into_iter().flatten().flatten().map(ten).collect();
        v.sort();
        v
    }
    #[test]
    fn chon_thu_muc_nao_thi_nam_o_dau() {
        let d = thu_muc("noi");
        // có thư mục riêng, trừ khi người dùng đã chọn đúng thư mục mang tên app
        assert_eq!(noi_trong(&d), d.join("XuongVideo"));
        assert_eq!(noi_trong(&d.join("Phần mềm")), d.join("Phần mềm/XuongVideo"));
        assert_eq!(noi_trong(&d.join("xuongvideo")), d.join("xuongvideo"));
        // chọn trúng app đang có, hay thư mục bên trong nó
        let co = d.join("Đồ của tôi");
        fs::create_dir_all(&co).unwrap();
        dung_app(&co, &goi("0.3.0", &[("app", "1"), ("giong", "g1")]));
        assert_eq!((noi_trong(&co), noi_trong(&co.join("kho/giong"))), (co.clone(), co.clone()));
        assert!(cung_cho(&d.join("A/b"), &d.join("a/B")) && !cung_cho(&d.join("ab"), &d.join("a")));
        fs::remove_dir_all(&d).unwrap();
    }
    #[test]
    fn cho_nao_cai_duoc() {
        let d = thu_muc("cho");
        let dl = d.join("Local/XuongVideo");
        fs::create_dir_all(&dl).unwrap();
        let xem = |p: PathBuf| xem_noi(&p, &dl, 1000);
        // thư mục chưa có thì vẫn được, và xem xong không để lại gì
        assert!(xem(d.join("Mới/XuongVideo")).is_ok());
        assert_eq!(ds(&d), ["Local"]);
        // trúng thư mục dữ liệu, nằm trong nó, hay trùm lên nó
        for p in ["Local/XuongVideo", "local/xuongvideo", "Local/XuongVideo/ai/XuongVideo", "Local"] {
            assert!(xem(d.join(p)).unwrap_err().contains("video và cài đặt"), "{p}");
        }
        for p in ["", "XuongVideo", "a/XuongVideo"] {
            assert!(xem_noi(Path::new(p), &dl, 1000).is_err(), "{p}");
        }
        assert!(xem(d.join("rất dài ".repeat(30)).join("XuongVideo")).unwrap_err().contains("dài quá"));
        // đồ của người ta trùng tên thì không đè lên
        for (i, t) in ["kho/ảnh cưới.jpg", "moi/a.txt", "cu/a.txt", "ai/ghi chú.txt"].iter().enumerate() {
            let a = d.join(format!("o{i}/XuongVideo"));
            viet(a.join(t), "x");
            assert!(xem(a).unwrap_err().contains("thứ khác"), "{t}");
        }
        viet(d.join("tep/XuongVideo"), "là một tệp");
        assert!(xem(d.join("tep/XuongVideo")).is_err());
        // đồ của app sót lại từ lần gỡ dở, hay tệp không trùng tên, thì cài tiếp được
        for t in ["kho/giong/a.txt", "moi/app/Xuong-video.exe", "ai/gemma-4-e2b.gguf.tai", "của tôi.txt"] {
            viet(d.join("sot/XuongVideo").join(t), "x");
        }
        assert!(xem(d.join("sot/XuongVideo")).is_ok());
        // ổ không đủ chỗ; trên Linux app không đo ổ đĩa
        if cfg!(windows) {
            assert!(xem_noi(&d.join("Mới/XuongVideo"), &dl, 1 << 60).unwrap_err().contains("còn trống"));
        }
        let bien = |k: &str| match k {
            "ProgramFiles" => Some(d.join("Program Files").into_os_string()),
            "OneDrive" => Some(d.join("OneDrive").into_os_string()),
            "OneDriveCommercial" => Some(OsString::new()),
            _ => None,
        };
        let cam = |p: &str| khong_nen(&d.join(p), &bien).unwrap_or_default();
        assert!(cam("program files/XuongVideo").contains("quản trị"));
        assert!(cam("OneDrive/Desktop/XuongVideo").contains("OneDrive"));
        assert_eq!(cam("Program Files khác/XuongVideo"), "");
        fs::remove_dir_all(&d).unwrap();
    }
    /// Chuyển app đi chỗ khác trên cùng ổ đĩa: chỗ mới đủ, chỗ cũ sạch, dữ liệu còn nguyên
    #[test]
    fn chuyen_cho() {
        let d = thu_muc("chuyen");
        let (a, b, dl) = (d.join("Programs/XuongVideo"), d.join("Phần mềm của tôi/XuongVideo"), d.join("XuongVideo"));
        let phan = [("app", "1"), ("giong", "g1"), ("mau", "m1")];
        bo_cai(&d.join("cai1.exe"), &goi("0.3.2", &phan));
        bo_cai(&d.join("cai2.exe"), &goi("0.3.3", &phan));
        let (b1, b2) = (BoCai::mo(&d.join("cai1.exe")).unwrap(), BoCai::mo(&d.join("cai2.exe")).unwrap());
        assert_eq!(b1.cai_hay_chuyen(&a, None, &dl, true, &mut |_| true), Ok(true));
        viet(dl.join("ai/gemma-4-e2b.gguf"), "mô hình");
        viet(dl.join("du_an/a.json"), "{}");
        viet(a.join("của tôi.txt"), "giữ");
        viet(a.join("Phim/Mưa.mp4"), "mưa");
        // dừng giữa chừng thì app cũ còn nguyên, chỗ mới không còn gì
        for lan in 0..3 {
            let mut n = 0;
            let dung = &mut |_: f32| {
                n += 1;
                n <= lan
            };
            assert_eq!(b2.cai_hay_chuyen(&b, Some(&a), &dl, true, dung), Ok(false), "dừng ở nhịp {lan}");
            assert_eq!((ban_da_cai(&a).as_deref(), b.exists()), (Some("0.3.2"), false));
        }
        // chỗ không cài được thì báo, cũng không đụng tới app cũ
        assert!(b2.cai_hay_chuyen(&dl.join("XuongVideo"), Some(&a), &dl, true, &mut |_| true).is_err());
        assert_eq!(ban_da_cai(&a).as_deref(), Some("0.3.2"));
        // chuyển thật
        assert_eq!(b2.cai_hay_chuyen(&b, Some(&a), &dl, true, &mut |_| true), Ok(true));
        assert_eq!((ban_da_cai(&b).as_deref(), ban_da_cai(&a)), (Some("0.3.3"), None));
        assert_eq!(ds(&b), [GIAY_PHEP, EXE, TEP, goi::KHO]);
        assert_eq!(ds(&a), ["Phim", "của tôi.txt"], "tệp của người dùng ở chỗ cũ thì để lại");
        assert_eq!(doc(a.join("Phim/Mưa.mp4")), "mưa");
        assert_eq!((doc(dl.join("ai/gemma-4-e2b.gguf")), noi_ai(&b, &dl)), ("mô hình".into(), dl.join("ai")));
        // chỗ cũ không có app thì không dọn gì ở đó, dù có thư mục trùng tên
        let nguoi = d.join("Của người ta");
        viet(nguoi.join("cu/ảnh.jpg"), "x");
        assert_eq!(b2.cai_hay_chuyen(&b, Some(&nguoi), &dl, true, &mut |_| true), Ok(true));
        assert!(nguoi.join("cu/ảnh.jpg").exists());
        assert!(go(&nguoi, &dl, &[]).is_err() && nguoi.join("cu/ảnh.jpg").exists() && dl.exists());
        // cài đè ngay chỗ đang có
        assert_eq!(b2.cai_hay_chuyen(&b, Some(&b), &dl, true, &mut |_| true), Ok(true));
        assert_eq!(ban_da_cai(&b).as_deref(), Some("0.3.3"));
        assert_eq!(go(&b, &dl, &[]), Ok(None));
        assert!(!b.exists() && !dl.exists());
        fs::remove_dir_all(&d).unwrap();
    }
    /// Sang ổ khác thì AI trong máy đi theo. Trên Linux một thư mục tên «o_d» đóng vai ổ D.
    #[cfg(not(windows))]
    #[test]
    fn chuyen_o_dia() {
        let d = thu_muc("o_dia");
        let (a, dl) = (d.join("o_c/Programs/XuongVideo"), d.join("o_c/XuongVideo"));
        let (b, c) = (d.join("o_d/XuongVideo"), d.join("o_d/Khác/XuongVideo"));
        let ai = "gemma-4-e2b.gguf";
        bo_cai(&d.join("cai.exe"), &goi("0.3.3", &[("app", "1"), ("giong", "g1")]));
        let bo = BoCai::mo(&d.join("cai.exe")).unwrap();
        // cài thẳng vào ổ D: AI sẽ được tải về cạnh app, chưa cài thì vẫn ở thư mục dữ liệu
        assert_eq!(noi_ai(&b, &dl), dl.join("ai"));
        assert_eq!(bo.cai_hay_chuyen(&b, None, &dl, true, &mut |_| true), Ok(true));
        assert_eq!(noi_ai(&b, &dl), b.join("ai"));
        assert_eq!(go(&b, &dl, &[]), Ok(None));
        assert!(!b.exists());

        assert_eq!(bo.cai_hay_chuyen(&a, None, &dl, true, &mut |_| true), Ok(true));
        assert_eq!(noi_ai(&a, &dl), dl.join("ai"));
        viet(dl.join("ai").join(ai), "mô hình rất nặng");
        viet(dl.join("ai").join(format!("{ai}.khuc")), "1,2");
        let nang = "mô hình rất nặng1,2".len() as u64;
        assert_eq!((bo.ai_phai_chep(&b, Some(&a), &dl), bo.ai_phai_chep(&a, Some(&a), &dl)), (nang, 0));
        // dừng lúc đang chép
        assert_eq!(bo.cai_hay_chuyen(&b, Some(&a), &dl, true, &mut |_| false), Ok(false));
        assert_eq!((ds(&d.join("o_d")).len(), ds(&dl.join("ai")).len()), (0, 2));
        // C sang D: chép sang rồi xoá bản cũ
        let mut cuoi = 0.0;
        let nhip = &mut |x: f32| {
            assert!((cuoi..=1.0).contains(&x), "{cuoi} rồi {x}");
            cuoi = x;
            true
        };
        assert_eq!(bo.cai_hay_chuyen(&b, Some(&a), &dl, true, nhip), Ok(true));
        assert_eq!((cuoi, a.exists(), dl.join("ai").exists()), (1.0, false, false));
        assert_eq!((ds(&b.join("ai")).len(), doc(b.join("ai").join(ai))), (2, "mô hình rất nặng".into()));
        assert_eq!((noi_ai(&b, &dl), dang_co(&b, &dl, &[]).ai), (b.join("ai"), nang));
        // sang chỗ khác cùng ổ D: chỉ đổi tên, không phải chép
        assert_eq!(bo.ai_phai_chep(&c, Some(&b), &dl), 0);
        assert_eq!(bo.cai_hay_chuyen(&c, Some(&b), &dl, true, &mut |_| true), Ok(true));
        assert_eq!((b.exists(), ds(&c.join("ai")).len()), (false, 2));
        // về lại ổ C thì AI về thư mục dữ liệu
        assert_eq!(bo.cai_hay_chuyen(&a, Some(&c), &dl, true, &mut |_| true), Ok(true));
        assert_eq!((c.exists(), ds(&dl), noi_ai(&a, &dl)), (false, vec!["ai".to_string()], dl.join("ai")));
        assert_eq!(ds(&dl.join("ai")).len(), 2);
        // app ở ổ D mà bảo quên hết, hay gỡ, thì AI cạnh app cũng đi; tệp lạ để lại
        assert_eq!(bo.cai_hay_chuyen(&b, Some(&a), &dl, true, &mut |_| true), Ok(true));
        assert_eq!(xoa_du_lieu(&b, &dl), Ok(()));
        assert_eq!((b.join("ai").exists(), ban_da_cai(&b).as_deref()), (false, Some("0.3.3")));
        viet(b.join("ai").join(ai), "tải lại");
        viet(b.join("ai/của tôi.txt"), "giữ");
        assert_eq!(go(&b, &dl, &[]), Ok(None));
        assert_eq!((ds(&b), ds(&b.join("ai"))), (vec!["ai".to_string()], vec!["của tôi.txt".to_string()]));
        fs::remove_dir_all(&d).unwrap();
    }
}
