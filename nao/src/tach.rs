//! Tách chữ thành các mẩu (token) mà mô hình hiểu, và ghép ngược lại.
use crate::gguf::{DsChu, Gguf};
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    hash::{BuildHasherDefault, Hasher},
    io,
};

#[derive(Default)]
struct Bam(u64);
impl Hasher for Bam {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, b: &[u8]) {
        for k in b.chunks(8) {
            let mut x = [0; 8];
            x[..k.len()].copy_from_slice(k);
            self.write_u64(u64::from_le_bytes(x) ^ (k.len() as u64) << 56);
        }
    }
    fn write_u64(&mut self, x: u64) {
        let y = (self.0.rotate_left(23) ^ x).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        self.0 = y ^ (y >> 29);
    }
}
type Nhanh = BuildHasherDefault<Bam>;

const KHONG: u32 = u32::MAX;

pub struct Tach {
    mau: DsChu,
    kieu: Vec<u8>,
    /// chữ → số của mẩu
    so: HashMap<Box<[u8]>, u32, Nhanh>,
    /// hai mẩu đứng cạnh nhau → (thứ tự ưu tiên, mẩu ghép)
    ghep: HashMap<u64, (u32, u32), Nhanh>,
    byte: [u32; 256],
}
fn cap(a: u32, b: u32) -> u64 {
    (a as u64) << 32 | b as u64
}

impl Tach {
    pub fn moi(g: &mut Gguf) -> io::Result<Tach> {
        let kieu: Vec<u8> = g.ds_so("tokenizer.ggml.token_type")?.iter().map(|x| *x as u8).collect();
        let mau = g.lay_ds_chu("tokenizer.ggml.tokens")?;
        let ds = g.lay_ds_chu("tokenizer.ggml.merges")?;
        if mau.len() != kieu.len() || mau.len() < 300 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "tệp AI hỏng: bảng chữ sai"));
        }
        let mut so = HashMap::with_capacity_and_hasher(mau.len(), Nhanh::default());
        for i in 0..mau.len() {
            so.entry(mau.lay(i).into()).or_insert(i as u32);
        }
        let mut ghep = HashMap::with_capacity_and_hasher(ds.len(), Nhanh::default());
        let mut noi = vec![];
        for i in 0..ds.len() {
            let m = ds.lay(i);
            let Some(k) = m.iter().skip(1).position(|c| *c == b' ').map(|k| k + 1) else { continue };
            let (a, b) = (&m[..k], &m[k + 1..]);
            noi.clear();
            noi.extend_from_slice(a);
            noi.extend_from_slice(b);
            if let (Some(a), Some(b), Some(c)) = (so.get(a), so.get(b), so.get(&noi[..])) {
                ghep.entry(cap(*a, *b)).or_insert((i as u32, *c));
            }
        }
        let byte = std::array::from_fn(|i| so.get(format!("<0x{i:02X}>").as_bytes()).copied().unwrap_or(KHONG));
        Ok(Tach { mau, kieu, so, ghep, byte })
    }
    pub fn len(&self) -> usize {
        self.mau.len()
    }
    pub fn is_empty(&self) -> bool {
        self.mau.is_empty()
    }
    /// Các mẩu điều khiển, không bao giờ được viết ra thành chữ
    pub fn dieu_khien(&self) -> Vec<u32> {
        (0..self.kieu.len() as u32).filter(|i| !matches!(self.kieu[*i as usize], 1 | 6)).collect()
    }
    /// Chữ thường thành các mẩu. Tên các mẩu điều khiển nằm trong chữ chỉ được coi là chữ thường.
    pub fn tach(&self, s: &str) -> Vec<u32> {
        let s = s.replace(' ', "▁");
        let mut ra = Vec::with_capacity(s.len() / 3 + 4);
        let mut con = &s[..];
        while !con.is_empty() {
            let dong = con.starts_with('\n');
            let n = con.find(|c| (c == '\n') != dong).unwrap_or(con.len());
            let (doan, sau) = con.split_at(n);
            con = sau;
            match self.so.get(doan.as_bytes()) {
                Some(i) if dong => ra.push(*i),
                _ => self.tach_doan(doan, &mut ra),
            }
        }
        ra
    }
    fn tach_doan(&self, s: &str, ra: &mut Vec<u32>) {
        #[derive(Clone, Copy)]
        struct Nut {
            id: u32,
            /// vị trí trong chữ, để tách ra từng byte khi không có mẩu nào khớp
            a: u32,
            b: u32,
            truoc: u32,
            sau: u32,
        }
        let mut n: Vec<Nut> = vec![];
        for (i, c) in s.char_indices() {
            let k = n.len() as u32;
            let b = i + c.len_utf8();
            let id = self.so.get(&s.as_bytes()[i..b]).copied().unwrap_or(KHONG);
            n.push(Nut { id, a: i as u32, b: b as u32, truoc: k.wrapping_sub(1), sau: k + 1 });
        }
        let het = n.len() as u32;
        let mut hang = BinaryHeap::new();
        let xet = |n: &[Nut], hang: &mut BinaryHeap<_>, i: u32| {
            if i == KHONG {
                return;
            }
            let x = n[i as usize];
            if x.sau < het {
                let y = n[x.sau as usize];
                if let Some(&(uu, moi)) = self.ghep.get(&cap(x.id, y.id)) {
                    hang.push(Reverse((uu, i, x.id, y.id, moi)));
                }
            }
        };
        for i in 0..het {
            xet(&n, &mut hang, i);
        }
        while let Some(Reverse((_, i, x, y, moi))) = hang.pop() {
            let t = n[i as usize];
            // một bên đã bị ghép vào mẩu khác từ trước
            if t.id != x || t.sau >= het || n[t.sau as usize].id != y || t.a == t.b {
                continue;
            }
            let p = n[t.sau as usize];
            n[t.sau as usize] = Nut { id: KHONG, a: 0, b: 0, ..p };
            n[i as usize] = Nut { id: moi, b: p.b, sau: p.sau, ..t };
            if p.sau < het {
                n[p.sau as usize].truoc = i;
            }
            xet(&n, &mut hang, t.truoc);
            xet(&n, &mut hang, i);
        }
        let mut i = 0;
        while i < het {
            let x = n[i as usize];
            if x.id != KHONG {
                ra.push(x.id);
            } else {
                ra.extend(
                    s.as_bytes()[x.a as usize..x.b as usize]
                        .iter()
                        .map(|b| self.byte[*b as usize])
                        .filter(|b| *b != KHONG),
                );
            }
            i = x.sau;
        }
    }
    /// Thêm phần chữ của một mẩu vào cuối `ra`
    pub fn ghep(&self, id: u32, ra: &mut Vec<u8>) {
        let m = self.mau.lay(id as usize);
        match self.kieu[id as usize] {
            6 => ra.extend(self.byte.iter().position(|b| *b == id).map(|b| b as u8)),
            1 => {
                let mut i = 0;
                while i < m.len() {
                    if m[i..].starts_with("▁".as_bytes()) {
                        ra.push(b' ');
                        i += 3;
                    } else {
                        ra.push(m[i]);
                        i += 1;
                    }
                }
            }
            _ => {}
        }
    }
}
