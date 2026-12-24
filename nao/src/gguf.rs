//! Đọc tệp mô hình dạng GGUF: phần đầu ghi các thông số và danh sách bảng số, phần sau là số.
use std::{
    collections::HashMap,
    fs::File,
    io::{self, BufReader, Read, Seek},
    path::Path,
};

/// Rất nhiều chuỗi ngắn nằm chung một khối chữ cho đỡ tốn RAM
#[derive(Default)]
pub struct DsChu {
    chu: Vec<u8>,
    moc: Vec<u32>,
}
impl DsChu {
    pub fn len(&self) -> usize {
        self.moc.len()
    }
    pub fn is_empty(&self) -> bool {
        self.moc.is_empty()
    }
    pub fn lay(&self, i: usize) -> &[u8] {
        let a = if i == 0 { 0 } else { self.moc[i - 1] as usize };
        &self.chu[a..self.moc[i] as usize]
    }
}
pub enum Gia {
    So(f64),
    Chu(String),
    DsChu(DsChu),
    DsSo(Vec<f64>),
}
/// Một bảng số trong tệp. `dai` ghi chiều chạy nhanh nhất trước.
pub struct Bang {
    pub dai: Vec<usize>,
    pub kieu: u32,
    pub cho: u64,
}
pub const F32: u32 = 0;
pub const Q4_0: u32 = 2;

pub struct Gguf {
    pub tep: File,
    kv: HashMap<String, Gia>,
    bang: HashMap<String, Bang>,
}

fn hong(s: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("tệp AI hỏng: {s}"))
}
struct Doc<R: Read>(R);
impl<R: Read> Doc<R> {
    fn n<const N: usize>(&mut self) -> io::Result<[u8; N]> {
        let mut b = [0; N];
        self.0.read_exact(&mut b)?;
        Ok(b)
    }
    fn u32(&mut self) -> io::Result<u32> {
        Ok(u32::from_le_bytes(self.n()?))
    }
    fn u64(&mut self) -> io::Result<u64> {
        Ok(u64::from_le_bytes(self.n()?))
    }
    fn chu(&mut self, vao: &mut Vec<u8>) -> io::Result<()> {
        let n = self.u64()?;
        if n > 1 << 24 {
            return Err(hong("chuỗi dài quá"));
        }
        let a = vao.len();
        vao.resize(a + n as usize, 0);
        self.0.read_exact(&mut vao[a..])
    }
    fn ten(&mut self) -> io::Result<String> {
        let mut v = vec![];
        self.chu(&mut v)?;
        String::from_utf8(v).map_err(|_| hong("tên không đọc được"))
    }
    fn so(&mut self, kieu: u32) -> io::Result<f64> {
        Ok(match kieu {
            0 | 7 => self.n::<1>()?[0] as f64,
            1 => self.n::<1>()?[0] as i8 as f64,
            2 => u16::from_le_bytes(self.n()?) as f64,
            3 => i16::from_le_bytes(self.n()?) as f64,
            4 => self.u32()? as f64,
            5 => self.u32()? as i32 as f64,
            6 => f32::from_le_bytes(self.n()?) as f64,
            10 => self.u64()? as f64,
            11 => self.u64()? as i64 as f64,
            12 => f64::from_le_bytes(self.n()?),
            _ => return Err(hong("kiểu số lạ")),
        })
    }
    fn gia(&mut self, kieu: u32) -> io::Result<Gia> {
        Ok(match kieu {
            8 => Gia::Chu(self.ten()?),
            9 => {
                let (k, n) = (self.u32()?, self.u64()?);
                if n > 1 << 24 {
                    return Err(hong("danh sách dài quá"));
                }
                if k == 8 {
                    let mut d = DsChu::default();
                    for _ in 0..n {
                        self.chu(&mut d.chu)?;
                        d.moc.push(d.chu.len() as u32);
                    }
                    Gia::DsChu(d)
                } else {
                    Gia::DsSo((0..n).map(|_| self.so(k)).collect::<io::Result<_>>()?)
                }
            }
            _ => Gia::So(self.so(kieu)?),
        })
    }
}

impl Gguf {
    pub fn mo(duong: &Path) -> io::Result<Gguf> {
        let mut d = Doc(BufReader::with_capacity(1 << 20, File::open(duong)?));
        if &d.n::<4>()? != b"GGUF" || !(2..=3).contains(&d.u32()?) {
            return Err(hong("không phải tệp GGUF"));
        }
        let (so_bang, so_kv) = (d.u64()?, d.u64()?);
        if so_bang > 100_000 || so_kv > 100_000 {
            return Err(hong("phần đầu sai"));
        }
        let mut kv = HashMap::new();
        for _ in 0..so_kv {
            let ten = d.ten()?;
            let kieu = d.u32()?;
            kv.insert(ten, d.gia(kieu)?);
        }
        let mut bang = HashMap::new();
        for _ in 0..so_bang {
            let ten = d.ten()?;
            let n = d.u32()?;
            if n > 4 {
                return Err(hong("bảng số sai"));
            }
            let dai = (0..n).map(|_| d.u64().map(|x| x as usize)).collect::<io::Result<Vec<_>>>()?;
            bang.insert(ten, Bang { dai, kieu: d.u32()?, cho: d.u64()? });
        }
        let can = match kv.get("general.alignment") {
            Some(Gia::So(x)) if *x >= 1.0 => *x as u64,
            _ => 32,
        };
        let goc = d.0.stream_position()?.next_multiple_of(can);
        let tep = d.0.into_inner();
        let het = tep.metadata()?.len();
        for b in bang.values_mut() {
            b.cho += goc;
            let n: usize = b.dai.iter().product();
            let nang = match b.kieu {
                F32 => n * 4,
                Q4_0 if n % 32 == 0 => n / 32 * 18,
                _ => return Err(hong("kiểu bảng số chưa hỗ trợ")),
            };
            if b.cho + nang as u64 > het {
                return Err(hong("tệp bị cụt"));
            }
        }
        Ok(Gguf { tep, kv, bang })
    }
    pub fn so(&self, k: &str) -> io::Result<f64> {
        match self.kv.get(k) {
            Some(Gia::So(x)) => Ok(*x),
            _ => Err(hong(&format!("thiếu {k}"))),
        }
    }
    pub fn chu(&self, k: &str) -> &str {
        match self.kv.get(k) {
            Some(Gia::Chu(x)) => x,
            _ => "",
        }
    }
    pub fn ds_so(&self, k: &str) -> io::Result<&[f64]> {
        match self.kv.get(k) {
            Some(Gia::DsSo(x)) => Ok(x),
            _ => Err(hong(&format!("thiếu {k}"))),
        }
    }
    /// Lấy hẳn danh sách chữ ra ngoài
    pub fn lay_ds_chu(&mut self, k: &str) -> io::Result<DsChu> {
        match self.kv.remove(k) {
            Some(Gia::DsChu(x)) => Ok(x),
            _ => Err(hong(&format!("thiếu {k}"))),
        }
    }
    /// Bảng này có bao nhiêu dòng
    pub fn bang_dai(&self, ten: &str) -> usize {
        self.bang.get(ten).and_then(|b| b.dai.last().copied()).unwrap_or(0)
    }
    /// Tìm bảng số, và bắt buộc đúng kiểu, đúng cỡ
    pub fn bang(&self, ten: &str, kieu: u32, dai: &[usize]) -> io::Result<&Bang> {
        let b = self.bang.get(ten).ok_or_else(|| hong(&format!("thiếu bảng {ten}")))?;
        if b.kieu != kieu || b.dai != dai {
            return Err(hong(&format!("bảng {ten} khác cỡ")));
        }
        Ok(b)
    }
}

/// Đọc đúng một đoạn của tệp mà không đụng tới chỗ đọc chung
pub fn doc_tai(tep: &File, cho: u64, b: &mut [u8]) -> io::Result<()> {
    #[cfg(unix)]
    return std::os::unix::fs::FileExt::read_exact_at(tep, b, cho);
    #[cfg(windows)]
    {
        let (mut b, mut cho) = (b, cho);
        while !b.is_empty() {
            let n = std::os::windows::fs::FileExt::seek_read(tep, b, cho)?;
            if n == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            b = &mut b[n..];
            cho += n as u64;
        }
        Ok(())
    }
}
