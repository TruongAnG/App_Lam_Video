//! Các phép nhân. Trọng số nén 4 bit, cứ 8 số ra thì nằm xen nhau thành một nhóm để một lệnh AVX2 tính được cả 8,
//! cùng cách xếp với phần `repack` của llama.cpp. Máy không có AVX2 thì chạy bản thường, chậm hơn nhiều.
use crate::{
    gguf::{doc_tai, Gguf, Q4_0},
    nhom::{Ghi, Nhom},
};
use std::io;

/// Số giá trị nén chung một hệ số
pub const KHOI: usize = 32;
/// Một khối của nhóm: 8 hệ số f16, rồi 8 × 32 số 4 bit
const NANG: usize = 16 + 128;

/// Máy này có đủ lệnh để chạy nhanh không
pub fn nhanh() -> bool {
    #[cfg(target_arch = "x86_64")]
    return is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") && is_x86_feature_detected!("f16c");
    #[cfg(not(target_arch = "x86_64"))]
    false
}
pub fn f16(b: [u8; 2]) -> f32 {
    let h = u16::from_le_bytes(b) as u32;
    let (dau, mu, tri) = ((h & 0x8000) << 16, h >> 10 & 31, h & 0x3FF);
    match mu {
        0 => f32::from_bits(dau | (tri as f32 / 16_777_216.0).to_bits()),
        31 => f32::from_bits(dau | 0x7F80_0000 | tri << 13),
        _ => f32::from_bits(dau | (mu + 112) << 23 | tri << 13),
    }
}

/// Bảng trọng số nén 4 bit: nhận `vao` số, cho ra `ra` số
pub struct MaTran {
    w: Vec<u8>,
    pub vao: usize,
    pub ra: usize,
}
/// Đầu vào của phép nhân, đã nén còn 8 bit
pub struct Luong {
    q: Vec<i8>,
    /// hệ số của từng khối 32 số
    s: Vec<f32>,
    /// 8 lần tổng của từng khối, để bù việc số 4 bit được lưu lệch 8 đơn vị
    t: Vec<i32>,
}
/// Xếp 8 dòng, mỗi dòng `k` khối 18 byte, thành một nhóm
fn xep(tho: &[u8], k: usize, o: &mut [u8]) {
    for (b, o) in o.chunks_exact_mut(NANG).enumerate() {
        for r in 0..8 {
            let x = &tho[(r * k + b) * 18..][..18];
            o[r * 2..r * 2 + 2].copy_from_slice(&x[..2]);
            for v in 0..4 {
                o[16 + v * 32 + r * 4..][..4].copy_from_slice(&x[2 + v * 4..][..4]);
            }
        }
    }
}

impl MaTran {
    pub fn doc(p: &mut Nhom, g: &Gguf, ten: &str, vao: usize, ra: usize) -> io::Result<MaTran> {
        let cho = g.bang(ten, Q4_0, &[vao, ra])?.cho;
        if vao % KHOI != 0 || ra % 8 != 0 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, format!("bảng {ten} khác cỡ")));
        }
        let k = vao / KHOI;
        let nhom = k * NANG;
        let mut w = vec![0u8; ra / 8 * nhom];
        // đọc từng khúc cỡ 4 MB
        let khuc = (4usize << 20).div_ceil(nhom) * nhom;
        let het = w.len();
        let loi = std::sync::Mutex::new(None);
        let o = Ghi::moi(&mut w);
        p.chay(het.div_ceil(khuc), &|i| {
            // Safety: mỗi việc một khúc riêng
            let o = unsafe { o.doan(i * khuc, khuc.min(het - i * khuc)) };
            let mut tho = vec![0u8; o.len()];
            match doc_tai(&g.tep, cho + (i * khuc) as u64, &mut tho) {
                Ok(()) => o.chunks_exact_mut(nhom).zip(tho.chunks_exact(nhom)).for_each(|(o, t)| xep(t, k, o)),
                Err(e) => *loi.lock().expect("khoá") = Some(e),
            }
        });
        match loi.into_inner().expect("khoá") {
            Some(e) => Err(e),
            None => Ok(MaTran { w, vao, ra }),
        }
    }
    #[cfg(test)]
    fn tu(tho: &[u8], vao: usize, ra: usize) -> MaTran {
        let nhom = vao / KHOI * NANG;
        let mut w = vec![0u8; ra / 8 * nhom];
        w.chunks_exact_mut(nhom).zip(tho.chunks_exact(nhom)).for_each(|(o, t)| xep(t, vao / KHOI, o));
        MaTran { w, vao, ra }
    }
    /// Nhân mọi dòng của `x` với bảng này
    pub fn nhan(&self, p: &mut Nhom, x: &Luong) -> Vec<f32> {
        let k = self.vao / KHOI;
        let m = x.s.len() / k;
        assert!(m > 0 && x.s.len() == m * k);
        let mut ra = vec![0f32; m * self.ra];
        let o = Ghi::moi(&mut ra);
        let nhom = k * NANG;
        let so = self.ra / 8;
        // mỗi việc đủ lớn để bõ công chia, đủ nhỏ để các luồng xong cùng lúc
        let gom = (32_768 / (self.vao * 8 * m)).max(1).max(so / (p.so() * 16));
        let nhanh = nhanh();
        p.chay(so.div_ceil(gom), &|i| {
            for n in i * gom..((i + 1) * gom).min(so) {
                let w = &self.w[n * nhom..][..nhom];
                let mut r = 0;
                while r < m {
                    let c = if nhanh && m - r >= 4 { 4 } else { 1 };
                    let (q, s, t) =
                        (&x.q[r * k * KHOI..][..c * k * KHOI], &x.s[r * k..][..c * k], &x.t[r * k..][..c * k]);
                    #[cfg(target_arch = "x86_64")]
                    let kq = match (nhanh, c) {
                        // Safety: đã xem máy có các lệnh này, và các mảng đủ dài
                        (true, 4) => unsafe { avx2::nhan8::<4>(w, k, q, s, t) },
                        (true, _) => unsafe { avx2::nhan8::<1>(w, k, q, s, t) },
                        _ => [nhan8(w, q, s, t); 4],
                    };
                    #[cfg(not(target_arch = "x86_64"))]
                    let kq = [nhan8(w, q, s, t); 4];
                    for (j, kq) in kq[..c].iter().enumerate() {
                        // Safety: mỗi nhóm 8 cột chỉ một luồng ghi
                        unsafe { o.doan((r + j) * self.ra + n * 8, 8) }.copy_from_slice(kq);
                    }
                    r += c;
                }
            }
        });
        ra
    }
    /// Mở nén một dòng thành số thường
    pub fn dong(&self, i: usize, he: f32, ra: &mut [f32]) {
        let nhom = self.vao / KHOI * NANG;
        let r = i % 8;
        for (w, o) in self.w[i / 8 * nhom..][..nhom].chunks_exact(NANG).zip(ra.chunks_exact_mut(KHOI)) {
            let s = f16([w[r * 2], w[r * 2 + 1]]) * he;
            for v in 0..4 {
                for i in 0..4 {
                    let b = w[16 + v * 32 + r * 4 + i];
                    o[v * 4 + i] = ((b & 15) as f32 - 8.0) * s;
                    o[16 + v * 4 + i] = ((b >> 4) as f32 - 8.0) * s;
                }
            }
        }
    }
}

/// Một dòng nhân với một nhóm 8 cột, bản không cần lệnh đặc biệt
fn nhan8(w: &[u8], q: &[i8], s: &[f32], t: &[i32]) -> [f32; 8] {
    let mut kq = [0f32; 8];
    for (((w, q), s), t) in w.chunks_exact(NANG).zip(q.as_chunks::<KHOI>().0).zip(s).zip(t) {
        for (r, o) in kq.iter_mut().enumerate() {
            let mut a = 0i32;
            for v in 0..4 {
                for i in 0..4 {
                    let b = w[16 + v * 32 + r * 4 + i] as i32;
                    a += (b & 15) * q[v * 4 + i] as i32 + (b >> 4) * q[16 + v * 4 + i] as i32;
                }
            }
            *o += (a - t) as f32 * (f16([w[r * 2], w[r * 2 + 1]]) * s);
        }
    }
    kq
}

impl Luong {
    pub fn moi(p: &mut Nhom, x: &[f32]) -> Luong {
        let n = x.len() / KHOI;
        let mut l = Luong { q: vec![0; n * KHOI], s: vec![0.0; n], t: vec![0; n] };
        const GOM: usize = 128;
        let (q, s, t) = (Ghi::moi(&mut l.q), Ghi::moi(&mut l.s), Ghi::moi(&mut l.t));
        let nhanh = nhanh();
        let viec = |i: usize| {
            let (a, c) = (i * GOM, GOM.min(n - i * GOM));
            // Safety: mỗi việc một đoạn riêng
            let (q, s, t) = unsafe { (q.doan(a * KHOI, c * KHOI), s.doan(a, c), t.doan(a, c)) };
            let x = &x[a * KHOI..][..c * KHOI];
            #[cfg(target_arch = "x86_64")]
            if nhanh {
                // Safety: đã xem máy có các lệnh này
                return unsafe { avx2::nen(x, q, s, t) };
            }
            let _ = nhanh;
            nen(x, q, s, t)
        };
        // vài nghìn số thì tự làm luôn nhanh hơn là gọi luồng khác
        if n <= 4 * GOM {
            (0..n.div_ceil(GOM)).for_each(viec);
        } else {
            p.chay(n.div_ceil(GOM), &viec);
        }
        l
    }
}
#[inline(always)]
fn nen(x: &[f32], q: &mut [i8], s: &mut [f32], t: &mut [i32]) {
    for (((x, q), s), t) in x.as_chunks::<KHOI>().0.iter().zip(q.as_chunks_mut::<KHOI>().0).zip(s).zip(t) {
        let mut lon = [0f32; 8];
        for k in x.as_chunks::<8>().0 {
            for i in 0..8 {
                let a = k[i].abs();
                lon[i] = if a > lon[i] { a } else { lon[i] };
            }
        }
        let lon = lon.into_iter().fold(0.0, f32::max);
        let he = if lon > 0.0 { 127.0 / lon } else { 0.0 };
        let mut tong = 0i32;
        for (x, q) in x.iter().zip(q.iter_mut()) {
            // cộng số này thì phần lẻ tự làm tròn, đọc thẳng được số nguyên ở các bit cuối
            *q = (x * he + 12_582_912.0).to_bits() as i8;
            tong += *q as i32;
        }
        *s = lon / 127.0;
        *t = tong * 8;
    }
}

/// Tích vô hướng của hai dãy dài bằng nhau
pub fn cham(a: &[f32], b: &[f32], nhanh: bool) -> f32 {
    assert_eq!(a.len(), b.len());
    #[cfg(target_arch = "x86_64")]
    if nhanh {
        // Safety: đã xem máy có các lệnh này, hai dãy dài bằng nhau
        return unsafe { avx2::cham(a, b) };
    }
    let _ = nhanh;
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}
/// y += h × x
pub fn cong_he(y: &mut [f32], h: f32, x: &[f32], nhanh: bool) {
    #[cfg(target_arch = "x86_64")]
    if nhanh {
        // Safety: đã xem máy có các lệnh này
        return unsafe { avx2::cong_he(y, h, x) };
    }
    let _ = nhanh;
    y.iter_mut().zip(x).for_each(|(y, x)| *y += h * x);
}

#[cfg(target_arch = "x86_64")]
mod avx2 {
    use super::{KHOI, NANG};
    use std::arch::x86_64::*;

    /// `N` dòng nhân với một nhóm 8 cột.
    ///
    /// Số 4 bit không dấu nhân số 8 bit có dấu bằng `maddubs`: mỗi cặp lớn nhất 15 × 127 × 2 = 3810, cộng dồn 8 lần được
    /// 30480 vẫn vừa số 16 bit.
    #[target_feature(enable = "avx2,fma,f16c")]
    pub unsafe fn nhan8<const N: usize>(w: &[u8], k: usize, q: &[i8], s: &[f32], t: &[i32]) -> [[f32; 8]; 4] {
        assert!(w.len() >= k * NANG && q.len() >= N * k * KHOI && s.len() >= N * k && t.len() >= N * k && N <= 4);
        let (m4, mot) = (_mm256_set1_epi8(15), _mm256_set1_epi16(1));
        let mut tong = [_mm256_setzero_ps(); N];
        for b in 0..k {
            unsafe {
                let w = w.as_ptr().add(b * NANG);
                _mm_prefetch::<_MM_HINT_T0>(w.add(NANG * 8).cast());
                _mm_prefetch::<_MM_HINT_T0>(w.add(NANG * 8 + 64).cast());
                let mut a = [_mm256_setzero_si256(); N];
                for v in 0..4 {
                    let x = _mm256_loadu_si256(w.add(16 + v * 32).cast());
                    let (thap, cao) = (_mm256_and_si256(x, m4), _mm256_and_si256(_mm256_srli_epi16::<4>(x), m4));
                    for (r, a) in a.iter_mut().enumerate() {
                        let q = q.as_ptr().add((r * k + b) * KHOI + v * 4).cast::<i32>();
                        *a = _mm256_add_epi16(*a, _mm256_maddubs_epi16(thap, _mm256_set1_epi32(q.read_unaligned())));
                        *a = _mm256_add_epi16(
                            *a,
                            _mm256_maddubs_epi16(cao, _mm256_set1_epi32(q.add(4).read_unaligned())),
                        );
                    }
                }
                let he = _mm256_cvtph_ps(_mm_loadu_si128(w.cast()));
                for r in 0..N {
                    let i =
                        _mm256_sub_epi32(_mm256_madd_epi16(a[r], mot), _mm256_set1_epi32(*t.get_unchecked(r * k + b)));
                    let he = _mm256_mul_ps(he, _mm256_set1_ps(*s.get_unchecked(r * k + b)));
                    tong[r] = _mm256_fmadd_ps(_mm256_cvtepi32_ps(i), he, tong[r]);
                }
            }
        }
        let mut kq = [[0f32; 8]; 4];
        for (o, t) in kq.iter_mut().zip(tong) {
            unsafe { _mm256_storeu_ps(o.as_mut_ptr(), t) };
        }
        kq
    }
    #[target_feature(enable = "avx2,fma")]
    pub unsafe fn nen(x: &[f32], q: &mut [i8], s: &mut [f32], t: &mut [i32]) {
        super::nen(x, q, s, t)
    }
    #[target_feature(enable = "avx2,fma")]
    pub unsafe fn cham(a: &[f32], b: &[f32]) -> f32 {
        let mut t = [_mm256_setzero_ps(); 4];
        let (a4, b4) = (a.as_chunks::<32>(), b.as_chunks::<32>());
        for (a, b) in a4.0.iter().zip(b4.0) {
            for (i, t) in t.iter_mut().enumerate() {
                unsafe {
                    *t = _mm256_fmadd_ps(
                        _mm256_loadu_ps(a.as_ptr().add(i * 8)),
                        _mm256_loadu_ps(b.as_ptr().add(i * 8)),
                        *t,
                    )
                };
            }
        }
        let t = _mm256_add_ps(_mm256_add_ps(t[0], t[1]), _mm256_add_ps(t[2], t[3]));
        let t = _mm_add_ps(_mm256_castps256_ps128(t), _mm256_extractf128_ps::<1>(t));
        let t = _mm_add_ps(t, _mm_movehl_ps(t, t));
        let t = _mm_add_ss(t, _mm_movehdup_ps(t));
        _mm_cvtss_f32(t) + a4.1.iter().zip(b4.1).map(|(a, b)| a * b).sum::<f32>()
    }
    #[target_feature(enable = "avx2,fma")]
    pub unsafe fn cong_he(y: &mut [f32], h: f32, x: &[f32]) {
        for (y, x) in y.iter_mut().zip(x) {
            *y = h.mul_add(*x, *y);
        }
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    fn xuc(n: &mut u32) -> u32 {
        *n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        *n >> 8
    }
    #[test]
    fn nua_so() {
        for (b, x) in [(0x3C00u16, 1.0), (0xC000, -2.0), (0x3555, 0.333_251_95), (0x0001, 5.960_464_5e-8), (0, 0.0)] {
            assert_eq!(f16(b.to_le_bytes()), x);
        }
    }
    /// So phép nhân nhanh, phép nhân thường, và phép nhân bằng số thực
    #[test]
    fn nhan_dung() {
        let mut p = Nhom::moi(3, || {}).unwrap();
        let mut n = 7;
        for (vao, ra, m) in [(32, 8, 1), (64, 24, 5), (256, 64, 9), (96, 16, 4), (2048, 256, 6)] {
            let tho: Vec<u8> = (0..ra * vao / 32)
                .flat_map(|_| {
                    // hệ số từ 0,25 tới gần 4, có cả số âm
                    let h = (0x3400 + xuc(&mut n) % 0x1000) as u16 | ((xuc(&mut n) & 1) as u16) << 15;
                    let mut b = h.to_le_bytes().to_vec();
                    b.extend((0..16).map(|_| xuc(&mut n) as u8));
                    b
                })
                .collect();
            let w = MaTran::tu(&tho, vao, ra);
            let x: Vec<f32> = (0..m * vao).map(|_| (xuc(&mut n) % 2001) as f32 / 1000.0 - 1.0).collect();
            let l = Luong::moi(&mut p, &x);
            let kq = w.nhan(&mut p, &l);
            let mut dong = vec![0f32; vao];
            for i in 0..ra {
                w.dong(i, 1.0, &mut dong);
                for r in 0..m {
                    let that: f64 = (0..vao)
                        .map(|j| dong[j] as f64 * l.q[r * vao + j] as f64 * l.s[(r * vao + j) / 32] as f64)
                        .sum();
                    let gan: f64 = (0..vao).map(|j| dong[j] as f64 * x[r * vao + j] as f64).sum();
                    let k = kq[r * ra + i] as f64;
                    assert!((k - that).abs() < 1e-3 * (1.0 + that.abs()), "{vao}x{ra} dòng {r} cột {i}: {k} {that}");
                    assert!((k - gan).abs() < 0.1 * (vao as f64).sqrt(), "{k} {gan}");
                }
            }
            let nhom = vao / 32 * NANG;
            for r in 0..m {
                let k = vao / 32;
                let t = nhan8(&w.w[..nhom], &l.q[r * vao..][..vao], &l.s[r * k..][..k], &l.t[r * k..][..k]);
                for i in 0..8 {
                    assert!((t[i] - kq[r * ra + i]).abs() < 1e-3 * (1.0 + t[i].abs()));
                }
            }
        }
    }
    #[test]
    fn cham_dung() {
        let a: Vec<f32> = (0..77).map(|i| i as f32 * 0.5).collect();
        let b: Vec<f32> = (0..77).map(|i| 3.0 - i as f32).collect();
        let that: f32 = a.iter().zip(&b).map(|(a, b)| a * b).sum();
        assert!((cham(&a, &b, nhanh()) - that).abs() < 0.5);
        assert!((cham(&a, &b, false) - that).abs() < 0.5);
        let mut y = b.clone();
        cong_he(&mut y, 2.0, &a, nhanh());
        assert!(y.iter().zip(a.iter().zip(&b)).all(|(y, (a, b))| (y - (b + 2.0 * a)).abs() < 1e-4));
    }
}
