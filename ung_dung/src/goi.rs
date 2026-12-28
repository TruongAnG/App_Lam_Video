//! App được chia thành nhiều phần, mỗi phần một tệp zip: `app` là tệp chạy và giấy phép, các phần còn lại là
//! từng thư mục trong `kho`. Bản mới chỉ phải thay những phần đã đổi.
//!
//! Phần mới luôn nằm chờ ở thư mục `moi` cho tới khi đủ hết, rồi mới đổi chỗ một lượt lúc app vừa mở.
//! Mất điện hay tắt máy giữa chừng thì lần mở sau làm tiếp, không để lại một app nửa cũ nửa mới.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    time::Duration,
};
use zip::ZipArchive;

pub const EXE: &str = "Xuong-video.exe";
pub const GIAY_PHEP: &str = "Giay-phep.txt";
/// Thư mục hình, nhạc, giọng đọc, nằm cạnh tệp chạy
pub const KHO: &str = "kho";
/// Các phần trong thư mục đó
pub const PHAN: [&str; 7] = ["chu_ve", "giong", "giong_trung", "hinh", "mau", "nhac", "tieng"];
/// Tên tệp ghi bản đang cài, nằm cạnh tệp chạy. Có nó thì biết app được cài bằng bộ cài.
pub const TEP: &str = "goi.json";

/// Một bản của app: số bản, và mã của từng phần để biết phần nào đã đổi
#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
pub struct Goi {
    pub ban: String,
    pub phan: BTreeMap<String, String>,
}
impl Goi {
    pub fn doc(d: &Path) -> Option<Goi> {
        Goi::tu(&fs::read(d.join(TEP)).ok()?)
    }
    pub fn tu(b: &[u8]) -> Option<Goi> {
        let g: Goi = serde_json::from_slice(b).ok()?;
        (so_ban(&g.ban).is_some() && g.phan.contains_key("app") && g.phan.keys().all(|k| ten_sach(k))).then_some(g)
    }
    fn ghi(&self, d: &Path) -> io::Result<()> {
        crate::nen::ghi_chac(&d.join(TEP), &serde_json::to_vec_pretty(self)?)
    }
    /// Những phần của bản này mà app ở thư mục `app` chưa có đúng
    pub fn thieu(&self, app: &Path) -> Vec<String> {
        let cu = Goi::doc(app).unwrap_or_default();
        let co = |p: &str| if p == "app" { app.join(EXE).is_file() } else { app.join(KHO).join(p).is_dir() };
        self.phan.iter().filter(|(p, ma)| cu.phan.get(*p) != Some(ma) || !co(p)).map(|(p, _)| p.clone()).collect()
    }
}
/// Tên một phần chỉ gồm chữ thường, số và gạch dưới, nên không trỏ ra ngoài thư mục của app được
pub fn ten_sach(k: &str) -> bool {
    !k.is_empty() && k.len() < 40 && k.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
}
/// «1.4.12» thành (1, 4, 12) để so bản nào mới hơn
pub fn so_ban(b: &str) -> Option<(u32, u32, u32)> {
    let v: Vec<u32> = b.split('.').map(|x| x.parse().ok()).collect::<Option<_>>()?;
    let [a, b, c] = v[..] else { return None };
    Some((a, b, c))
}
pub fn moi_hon(a: &str, b: &str) -> bool {
    matches!((so_ban(a), so_ban(b)), (Some(a), Some(b)) if a > b)
}
pub fn sha_tep(p: &Path) -> io::Result<String> {
    let (mut f, mut h, mut b) = (File::open(p)?, Sha256::new(), vec![0u8; 1 << 20]);
    loop {
        match f.read(&mut b)? {
            0 => break,
            n => h.update(&b[..n]),
        }
    }
    Ok(h.finalize().iter().map(|x| format!("{x:02x}")).collect())
}

/// Windows hay giữ tệp thêm một lúc (quét virus, lập mục lục), nên đổi tên hay xoá hỏng thì thử lại vài lần
pub fn thu_lai<T>(mut f: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    let mut lan = 0;
    loop {
        match f() {
            Err(e) if lan < 12 && e.kind() != io::ErrorKind::NotFound => {
                lan += 1;
                std::thread::sleep(Duration::from_millis(60 * lan));
            }
            r => return r,
        }
    }
}
pub fn xoa(p: &Path) -> io::Result<()> {
    match fs::symlink_metadata(p) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
        Ok(m) if m.is_dir() => thu_lai(|| fs::remove_dir_all(p)),
        Ok(_) => thu_lai(|| fs::remove_file(p)),
    }
}

/// Bung các tệp trong zip vào thư mục `ra`. `doi` cho biết mỗi tệp nằm ở đâu trong đó, None là bỏ qua.
/// `tien` nhận số byte vừa ghi thêm và trả về false khi muốn dừng; dừng thì hàm trả về false.
pub fn bung<R: Read + Seek>(
    z: &mut ZipArchive<R>,
    ra: &Path,
    doi: impl Fn(&Path) -> Option<PathBuf>,
    tien: &mut dyn FnMut(u64) -> bool,
) -> io::Result<bool> {
    let mut b = vec![0u8; 256 << 10];
    for i in 0..z.len() {
        let mut f = z.by_index(i)?;
        // enclosed_name chỉ nhận đường dẫn nằm gọn bên trong, không có «..» hay ổ đĩa
        let Some(p) = f.enclosed_name() else { return Err(io::Error::other("tên tệp lạ trong gói")) };
        let Some(p) = doi(&p).filter(|_| !f.is_dir()) else { continue };
        let p = ra.join(p);
        if let Some(d) = p.parent() {
            fs::create_dir_all(d)?;
        }
        let mut t = File::create(&p)?;
        loop {
            let n = f.read(&mut b)?;
            if n == 0 {
                break;
            }
            t.write_all(&b[..n])?;
            if !tien(n as u64) {
                return Ok(false);
            }
        }
        t.flush()?;
    }
    Ok(true)
}

/// Đã có đủ một bản mới đang chờ hay chưa
pub fn dang_cho(app: &Path) -> Option<Goi> {
    Goi::doc(&app.join("moi"))
}
/// Báo là phần mới đã đủ, lần mở app sau sẽ dùng
pub fn xep_hang(app: &Path, g: &Goi) -> io::Result<()> {
    g.ghi(&app.join("moi"))
}
/// Bỏ những thứ cũ đã thay ra
pub fn don_cu(app: &Path) {
    let _ = fs::remove_dir_all(app.join("cu"));
}
/// Đổi các phần đang chờ vào chỗ. Tệp chạy đang mở vẫn đổi tên được trên Windows nên app tự thay được chính nó.
/// Trả về số bản vừa thay vào, None là không có gì để thay. Hỏng giữa chừng thì trả mọi thứ về như cũ.
pub fn ap_dung(app: &Path) -> io::Result<Option<String>> {
    let moi = app.join("moi");
    let Some(g) = dang_cho(app) else { return Ok(None) };
    don_cu(app);
    let cu = app.join("cu");
    fs::create_dir_all(&cu)?;
    let mut viec: Vec<(PathBuf, PathBuf, PathBuf)> = vec![];
    for p in g.phan.keys().filter(|p| *p != "app") {
        viec.push((moi.join(p), app.join(KHO).join(p), cu.join(p)));
    }
    for t in [GIAY_PHEP, EXE] {
        viec.push((moi.join("app").join(t), app.join(t), cu.join(t)));
    }
    // phần nào không nằm chờ thì hoặc không đổi, hoặc lần trước đã thay xong
    viec.retain(|v| v.0.exists());
    fs::create_dir_all(app.join(KHO))?;
    let mut da: Vec<&(PathBuf, PathBuf, PathBuf)> = vec![];
    let doi = |v: &(PathBuf, PathBuf, PathBuf)| -> io::Result<()> {
        let (moi, dich, cu) = v;
        if dich.exists() {
            // lần trước dừng giữa chừng có thể còn bản cũ ở đây
            xoa(cu)?;
            thu_lai(|| fs::rename(dich, cu))?;
        }
        thu_lai(|| fs::rename(moi, dich)).inspect_err(|_| {
            let _ = fs::rename(cu, dich);
        })
    };
    for v in &viec {
        if let Err(e) = doi(v) {
            for (moi, dich, cu) in da.into_iter().rev() {
                let _ = fs::rename(dich, moi).and_then(|_| if cu.exists() { fs::rename(cu, dich) } else { Ok(()) });
            }
            return Err(e);
        }
        da.push(v);
    }
    g.ghi(app)?;
    xoa(&moi)?;
    Ok(Some(g.ban))
}

/// Tệp này là bộ cài hay là app: bộ cài có gói zip nối ở cuối. Trả về gói đó, và chỗ gói bắt đầu.
pub fn goi_kem(tep: &Path) -> Option<(ZipArchive<File>, u64)> {
    let mut f = File::open(tep).ok()?;
    // 22 byte cuối của một tệp zip không có lời ghi chú luôn mở đầu bằng PK\5\6
    let mut b = [0u8; 4];
    f.seek(SeekFrom::End(-22)).ok()?;
    f.read_exact(&mut b).ok()?;
    if b != *b"PK\x05\x06" {
        return None;
    }
    let z = ZipArchive::new(f).ok()?;
    let dau = z.offset();
    (dau > 0 && z.index_for_name(TEP).is_some()).then_some((z, dau))
}
/// Đọc bản kê nằm trong gói
pub fn ke(z: &mut ZipArchive<File>) -> Option<Goi> {
    let mut b = vec![];
    z.by_name(TEP).ok()?.take(1 << 20).read_to_end(&mut b).ok()?;
    Goi::tu(&b)
}

#[cfg(test)]
pub mod thu {
    use super::*;
    use zip::{write::SimpleFileOptions, ZipWriter};

    pub fn thu_muc(ten: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("xuong_goi_{ten}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }
    pub fn goi(ban: &str, phan: &[(&str, &str)]) -> Goi {
        Goi { ban: ban.into(), phan: phan.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() }
    }
    /// Một app đã cài, mỗi phần có một tệp ghi tên bản
    pub fn dung_app(d: &Path, g: &Goi) {
        fs::write(d.join(EXE), format!("exe {}", g.ban)).unwrap();
        for p in g.phan.keys().filter(|p| *p != "app") {
            fs::create_dir_all(d.join(KHO).join(p)).unwrap();
            fs::write(d.join(KHO).join(p).join("a.txt"), format!("{p} {}", g.ban)).unwrap();
        }
        g.ghi(d).unwrap();
    }
    fn doc(p: PathBuf) -> String {
        fs::read_to_string(p).unwrap_or_default()
    }
    fn xep(d: &Path, g: &Goi, phan: &[&str]) {
        for p in phan {
            let m = d.join("moi").join(p);
            fs::create_dir_all(&m).unwrap();
            if *p == "app" {
                fs::write(m.join(EXE), format!("exe {}", g.ban)).unwrap();
                fs::write(m.join(GIAY_PHEP), "giấy phép").unwrap();
            } else {
                fs::write(m.join("a.txt"), format!("{p} {}", g.ban)).unwrap();
            }
        }
        xep_hang(d, g).unwrap();
    }

    #[test]
    fn so_ban_nao_moi_hon() {
        assert!(moi_hon("0.10.0", "0.9.9") && moi_hon("1.0.0", "0.99.99") && moi_hon("0.3.1", "0.3.0"));
        assert!(!moi_hon("0.3.0", "0.3.0") && !moi_hon("0.2.9", "0.3.0"));
        assert!(!moi_hon("mới", "0.3.0") && !moi_hon("1.0", "0.3.0") && !moi_hon("9.9.9-x", "0.3.0"));
    }
    #[test]
    fn ten_phan_khong_ra_ngoai() {
        assert!(ten_sach("giong_trung") && ten_sach("app"));
        for k in ["", "..", "a/b", "a\\b", "C:", "Giong", "a.b"] {
            assert!(!ten_sach(k), "{k}");
        }
        assert!(Goi::tu(br#"{"ban":"1.0.0","phan":{"app":"a","../x":"b"}}"#).is_none());
        assert!(Goi::tu(br#"{"ban":"1.0.0","phan":{"giong":"b"}}"#).is_none());
    }
    #[test]
    fn thay_phan_da_doi() {
        let d = thu_muc("thay");
        let cu = goi("0.3.0", &[("app", "1"), ("giong", "g1"), ("mau", "m1")]);
        dung_app(&d, &cu);
        assert_eq!(ap_dung(&d).unwrap(), None);
        let moi = goi("0.3.1", &[("app", "2"), ("giong", "g1"), ("mau", "m2"), ("nhac", "n1")]);
        assert_eq!(moi.thieu(&d), ["app", "mau", "nhac"]);
        xep(&d, &moi, &["app", "mau", "nhac"]);
        assert_eq!(ap_dung(&d).unwrap().as_deref(), Some("0.3.1"));
        assert_eq!(doc(d.join(EXE)), "exe 0.3.1");
        assert_eq!(doc(d.join("kho/giong/a.txt")), "giong 0.3.0");
        assert_eq!(doc(d.join("kho/mau/a.txt")), "mau 0.3.1");
        assert_eq!(doc(d.join("kho/nhac/a.txt")), "nhac 0.3.1");
        assert_eq!(doc(d.join("cu").join(EXE)), "exe 0.3.0");
        assert!(!d.join("moi").exists() && moi.thieu(&d).is_empty());
        don_cu(&d);
        assert!(!d.join("cu").exists());
        // mất một thư mục thì biết là thiếu, dù mã vẫn đúng
        fs::remove_dir_all(d.join("kho/giong")).unwrap();
        assert_eq!(moi.thieu(&d), ["giong"]);
        fs::remove_dir_all(&d).unwrap();
    }
    #[test]
    fn dut_giua_chung_thi_lam_tiep() {
        let d = thu_muc("dut");
        dung_app(&d, &goi("0.3.0", &[("app", "1"), ("giong", "g1"), ("mau", "m1")]));
        let moi = goi("0.3.1", &[("app", "2"), ("giong", "g2"), ("mau", "m2")]);
        xep(&d, &moi, &["app", "giong", "mau"]);
        // như thể mất điện sau khi đã thay xong phần giọng và mới cất bản cũ của phần mẫu
        fs::create_dir_all(d.join("cu")).unwrap();
        fs::rename(d.join("kho/giong"), d.join("cu/giong")).unwrap();
        fs::rename(d.join("moi/giong"), d.join("kho/giong")).unwrap();
        fs::rename(d.join("kho/mau"), d.join("cu/mau")).unwrap();
        assert_eq!(ap_dung(&d).unwrap().as_deref(), Some("0.3.1"));
        for p in ["giong", "mau"] {
            assert_eq!(doc(d.join(KHO).join(p).join("a.txt")), format!("{p} 0.3.1"));
        }
        assert_eq!(doc(d.join(EXE)), "exe 0.3.1");
        fs::remove_dir_all(&d).unwrap();
    }
    #[test]
    fn chua_du_thi_khong_dung() {
        let d = thu_muc("chua_du");
        dung_app(&d, &goi("0.3.0", &[("app", "1"), ("mau", "m1")]));
        fs::create_dir_all(d.join("moi/mau")).unwrap();
        fs::write(d.join("moi/mau/a.txt"), "dở").unwrap();
        assert_eq!(ap_dung(&d).unwrap(), None);
        assert_eq!(doc(d.join("kho/mau/a.txt")), "mau 0.3.0");
        fs::remove_dir_all(&d).unwrap();
    }
    pub fn nen(p: &Path, dau: &[u8], tep: &[(&str, &[u8])]) {
        let mut b = dau.to_vec();
        let mut z = ZipWriter::new(io::Cursor::new(vec![]));
        for (ten, du) in tep {
            z.start_file(*ten, SimpleFileOptions::default()).unwrap();
            z.write_all(du).unwrap();
        }
        b.extend(z.finish().unwrap().into_inner());
        fs::write(p, b).unwrap();
    }
    #[test]
    fn goi_noi_duoi_tep_chay() {
        let d = thu_muc("kem");
        let k = serde_json::to_vec(&goi("0.3.0", &[("app", "1"), ("mau", "m1")])).unwrap();
        nen(&d.join("cai.exe"), b"MZ day la tep chay", &[(TEP, &k), ("kho/mau/a.txt", b"hinh mau")]);
        let (mut z, dau) = goi_kem(&d.join("cai.exe")).unwrap();
        assert_eq!(dau, 18);
        assert_eq!(ke(&mut z).unwrap().ban, "0.3.0");
        let mut n = 0;
        let doi = |p: &Path| p.strip_prefix(KHO).ok().map(PathBuf::from);
        assert!(bung(&mut z, &d.join("ra"), doi, &mut |x| {
            n += x;
            true
        })
        .unwrap());
        assert_eq!((doc(d.join("ra/mau/a.txt")).as_str(), n), ("hinh mau", 8));
        assert!(!d.join("ra").join(TEP).exists());
        // bấm dừng thì dừng
        assert!(!bung(&mut z, &d.join("ra2"), doi, &mut |_| false).unwrap());
        // tệp chạy thường thì không có gói
        fs::write(d.join("app.exe"), b"MZ day la tep chay, khong co goi nao o cuoi").unwrap();
        assert!(goi_kem(&d.join("app.exe")).is_none());
        fs::remove_dir_all(&d).unwrap();
    }
}
