//! Làm các tệp đưa lên trang tải về, từ tệp chạy đã dựng cho Windows và thư mục `app/`:
//!
//!   Cai-Xuong-video.exe   bộ cài: chính tệp chạy của app, nối thêm một gói zip ở cuối
//!   <phần>.zip            từng phần của app, để bản đã cài chỉ tải những phần đã đổi
//!   ban.json              bản kê: số bản, mã và cỡ của từng phần
use crate::{dung, goc};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs, io,
    io::{Seek, Write},
    path::Path,
};
use ung_dung::{
    cap_nhat::{Ke, Tep},
    goi::{self, Goi},
};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipWriter};

pub const BO_CAI: &str = "Cai-Xuong-video.exe";
/// Các tệp của một phần: đường dẫn và nội dung, xếp theo tên
type Phan = Vec<(String, Vec<u8>)>;

fn gom(d: &Path, dau: &str, ra: &mut Phan) -> io::Result<()> {
    for t in fs::read_dir(d)? {
        let t = t?;
        let ten = format!("{dau}{}", t.file_name().to_string_lossy());
        if t.file_type()?.is_dir() {
            gom(&t.path(), &format!("{ten}/"), ra)?;
        } else {
            ra.push((ten, fs::read(t.path())?));
        }
    }
    Ok(())
}
/// Trên trang claude.ai mỗi khúc của bộ giọng phải mặc vỏ `.wasm`; trong app thì bỏ vỏ cho gọn
fn bo_vo(ds: &mut Phan) -> Result<(), String> {
    for (ten, b) in ds.iter_mut() {
        if let Some(t) = ten.strip_suffix(".wasm") {
            *b = giong::goi::mo(b).ok_or(format!("tệp giọng {ten} hỏng"))?.to_vec();
            *ten = format!("{t}.bin");
        }
    }
    let co: BTreeMap<String, usize> = ds.iter().map(|(t, b)| (t.clone(), b.len())).collect();
    for (_, b) in ds.iter_mut().filter(|(t, _)| t == "muc_luc.json") {
        let mut v: serde_json::Value = serde_json::from_slice(b).map_err(|e| e.to_string())?;
        for x in v["muc"].as_array_mut().into_iter().flatten().flat_map(|m| m["tep"].as_array_mut()).flatten() {
            let ten = x[0].as_str().unwrap_or("").replace(".wasm", ".bin");
            let n = co.get(&ten).ok_or(format!("thiếu tệp giọng {ten}"))?;
            *x = serde_json::json!([ten, n]);
        }
        if let Some(m) = v["mo_ta"].as_str().map(|m| m.replace(", nằm trong phần tự do tên giong của mô-đun WebAssembly", "")) {
            v["mo_ta"] = m.into();
        }
        *b = serde_json::to_vec_pretty(&v).map_err(|e| e.to_string())?;
    }
    Ok(())
}
fn ma(ds: &Phan) -> String {
    let mut h = Sha256::new();
    for (ten, b) in ds {
        h.update((ten.len() as u64).to_le_bytes());
        h.update(ten);
        h.update((b.len() as u64).to_le_bytes());
        h.update(b);
    }
    h.finalize().iter().map(|x| format!("{x:02x}")).collect()
}
fn them<W: Write + Seek>(z: &mut ZipWriter<W>, dau: &str, ds: &Phan) -> io::Result<()> {
    for (ten, b) in ds {
        // nhạc, ảnh và bộ giọng đã nén sẵn, nén nữa chỉ làm bộ cài bung chậm đi
        let san = [".mp3", ".jpg", ".bin"].iter().any(|d| ten.ends_with(d));
        let k = SimpleFileOptions::default();
        let k = if san {
            k.compression_method(CompressionMethod::Stored)
        } else {
            k.compression_method(CompressionMethod::Deflated).compression_level(Some(9))
        };
        z.start_file(format!("{dau}{ten}"), k)?;
        z.write_all(b)?;
    }
    Ok(())
}
fn nang(p: &Path) -> f64 {
    fs::metadata(p).map_or(0.0, |m| m.len() as f64 / 1e6)
}

pub fn goi(exe: &Path, ra: &Path, ban: &str) {
    if goi::so_ban(ban).is_none() {
        dung(format!("«{ban}» không phải số bản, phải có dạng 1.2.3"));
    }
    if let Err(e) = lam(exe, ra, ban) {
        dung(format!("Chưa gói được: {e}"));
    }
}
fn lam(exe: &Path, ra: &Path, ban: &str) -> Result<(), String> {
    let dia = |p: &Path| {
        let p = p.display().to_string();
        move |e: io::Error| format!("{p}: {e}")
    };
    let app = goc().join("app");
    if !app.join("giong/muc_luc.json").exists() || !app.join("giong_trung/muc_luc.json").exists() {
        return Err("chưa có bộ giọng đọc, chạy `cargo giong` trước".into());
    }
    let chay = fs::read(exe).map_err(dia(exe))?;
    if !chay.starts_with(b"MZ") {
        return Err(format!("{} không phải tệp chạy của Windows", exe.display()));
    }
    fs::create_dir_all(ra).map_err(dia(ra))?;

    let mut phan: BTreeMap<String, Phan> = BTreeMap::new();
    for p in goi::PHAN {
        let d = app.join(p);
        let mut ds = vec![];
        gom(&d, "", &mut ds).map_err(dia(&d))?;
        if p.starts_with("giong") {
            bo_vo(&mut ds)?;
        }
        ds.sort();
        phan.insert(p.into(), ds);
    }
    // Notepad đọc đúng tiếng Việt khi có dấu BOM, và xuống dòng kiểu Windows
    let phep = format!("\u{feff}{}", ung_dung::GIAY_PHEP.replace("\r\n", "\n").replace('\n', "\r\n")).into_bytes();
    phan.insert("app".into(), vec![(goi::GIAY_PHEP.into(), phep.clone()), (goi::EXE.into(), chay.clone())]);

    let g = Goi { ban: ban.into(), phan: phan.iter().map(|(p, ds)| (p.clone(), ma(ds))).collect() };
    // mỗi phần một tệp, làm cùng lúc cho nhanh
    let tep: BTreeMap<String, Tep> = std::thread::scope(|s| {
        let viec: Vec<_> = phan
            .iter()
            .map(|(p, ds)| {
                s.spawn(move || -> Result<(String, Tep), String> {
                    let f = ra.join(format!("{p}.zip"));
                    let l = |e: io::Error| format!("{p}.zip: {e}");
                    let mut z = ZipWriter::new(io::BufWriter::new(fs::File::create(&f).map_err(l)?));
                    them(&mut z, "", ds).map_err(l)?;
                    z.finish().map_err(|e| e.to_string())?.flush().map_err(l)?;
                    let nang = fs::metadata(&f).map_err(l)?.len();
                    Ok((p.clone(), Tep { tep: format!("{p}.zip"), nang, sha: goi::sha_tep(&f).map_err(l)? }))
                })
            })
            .collect();
        viec.into_iter().map(|v| v.join().unwrap_or_else(|_| Err("luồng nén dừng".into()))).collect::<Result<_, _>>()
    })?;
    for (p, t) in &tep {
        println!("{:<16} {:>6.1} MB", format!("{p}.zip"), t.nang as f64 / 1e6);
    }
    let ke = serde_json::to_vec_pretty(&Ke { goi: g.clone(), tep }).map_err(|e| e.to_string())?;
    fs::write(ra.join("ban.json"), ke).map_err(dia(ra))?;

    // bộ cài: tệp chạy rồi tới gói zip. Trình đọc zip tính chỗ từ đầu gói nên tệp chạy đứng trước không sao.
    let f = ra.join(BO_CAI);
    let mut t = io::BufWriter::new(fs::File::create(&f).map_err(dia(&f))?);
    let mut z = ZipWriter::new(io::Cursor::new(vec![]));
    let k = serde_json::to_vec_pretty(&g).map_err(|e| e.to_string())?;
    them(&mut z, "", &vec![(goi::TEP.into(), k), (goi::GIAY_PHEP.into(), phep)]).map_err(dia(&f))?;
    for (p, ds) in phan.iter().filter(|(p, _)| *p != "app") {
        them(&mut z, &format!("{}/{p}/", goi::KHO), ds).map_err(dia(&f))?;
    }
    let goi_zip = z.finish().map_err(|e| e.to_string())?.into_inner();
    t.write_all(&chay).and_then(|_| t.write_all(&goi_zip)).and_then(|_| t.flush()).map_err(dia(&f))?;
    drop(t);
    // tự đọc lại như lúc người dùng mở bộ cài
    let b = ung_dung::cai::BoCai::mo(&f).ok_or("bộ cài vừa làm không đọc lại được")?;
    if b.goi != g {
        return Err("bản kê trong bộ cài không khớp".into());
    }
    println!("{BO_CAI}: bản {}, {:.0} MB, cài xong chiếm {:.0} MB", g.ban, nang(&f), b.nang as f64 / 1e6);
    Ok(())
}
