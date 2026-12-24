//! Phần tính của mô hình Gemma 4 (cỡ E2B, trọng số nén 4 bit), chỉ dùng CPU.
//!
//! Mỗi mẩu chữ đi qua 35 tầng. 15 tầng đầu ghi lại bảng nhớ (khoá, giá trị), 20 tầng sau đọc nhờ bảng nhớ đó, nên khi
//! đọc câu hỏi chỉ mẩu cuối cùng mới phải đi hết. Bảng chữ riêng cho từng tầng nặng 1,3 GB được để trên đĩa, cần mẩu nào
//! đọc đúng dòng của mẩu ấy.
use crate::{
    gguf::{doc_tai, Gguf, F32, Q4_0},
    nhan::{cham, cong_he, f16, nhanh, Luong, MaTran, KHOI},
    nhom::{Ghi, Nhom},
};
use rten_simd::{SimdOp, SimdUnaryOp};
use rten_vecmath::{ApproxGelu, Normalize, NormalizeOptions, Softmax, SumSquare};
use std::{fs::File, io};

/// Chia một dãy cho các luồng, mỗi khúc là bội của `dai`; dãy ngắn thì tự làm luôn
fn chia(p: &mut Nhom, x: &mut [f32], dai: usize, f: impl Fn(usize, &mut [f32]) + Sync) {
    let (n, khuc) = (x.len(), 4096usize.div_ceil(dai) * dai);
    if n <= 4 * khuc {
        return f(0, x);
    }
    let g = Ghi::moi(x);
    // Safety: mỗi việc một khúc riêng
    p.chay(n.div_ceil(khuc), &|i| f(i * khuc, unsafe { g.doan(i * khuc, khuc.min(n - i * khuc)) }));
}
/// Đưa mỗi dòng về cùng độ lớn, rồi nhân với trọng số riêng của từng ô
fn chuan(p: &mut Nhom, x: &mut [f32], w: Option<&[f32]>, dai: usize, nho: f32) {
    chia(p, x, dai, |_, x| {
        for x in x.chunks_exact_mut(dai) {
            let tb = SumSquare::new(x).dispatch() / dai as f32;
            let o = NormalizeOptions { scale: 1.0 / (tb + nho).sqrt(), element_scale: w, ..Default::default() };
            Normalize::new_mut(x, o).dispatch();
        }
    });
}
fn chuan_ra(p: &mut Nhom, x: &[f32], w: &[f32], nho: f32) -> Vec<f32> {
    let mut y = x.to_vec();
    chuan(p, &mut y, Some(w), w.len(), nho);
    y
}
fn cong(x: &mut [f32], y: &[f32]) {
    for (a, b) in x.iter_mut().zip(y) {
        *a += b;
    }
}

/// Bảng xoay theo vị trí: mỗi vị trí có `so` cặp cos, sin
struct Xoay {
    tan: Vec<f64>,
}
impl Xoay {
    fn moi(goc: f64, d: usize, chia: Option<&[f32]>) -> Xoay {
        let mut tan: Vec<f64> =
            (0..d / 2).map(|i| goc.powf(-2.0 * i as f64 / d as f64) / chia.map_or(1.0, |c| c[i] as f64)).collect();
        // các cặp không xoay nằm hết ở cuối
        while tan.last().is_some_and(|t| *t < 1e-20) {
            tan.pop();
        }
        Xoay { tan }
    }
    /// `x` gồm nhiều dòng dài `d`, cứ `dau` dòng thì chung một vị trí, vị trí đầu là `p`
    fn xoay(&self, x: &mut [f32], d: usize, dau: usize, p: usize) {
        for (r, x) in x.chunks_exact_mut(d * dau).enumerate() {
            let cs: Vec<(f32, f32)> = self
                .tan
                .iter()
                .map(|t| {
                    let (s, c) = ((p + r) as f64 * t).sin_cos();
                    (c as f32, s as f32)
                })
                .collect();
            for x in x.chunks_exact_mut(d) {
                let (a, b) = x.split_at_mut(d / 2);
                for ((a, b), (c, s)) in a.iter_mut().zip(b).zip(&cs) {
                    (*a, *b) = (*a * c - *b * s, *b * c + *a * s);
                }
            }
        }
    }
}

struct Tang {
    n1: Vec<f32>,
    nq: Vec<f32>,
    q: MaTran,
    /// chỉ 15 tầng đầu có: chuẩn khoá, khoá, giá trị
    kv: Option<(Vec<f32>, MaTran, MaTran)>,
    o: MaTran,
    n2: Vec<f32>,
    n3: Vec<f32>,
    cong: MaTran,
    len: MaTran,
    xuong: MaTran,
    n4: Vec<f32>,
    rieng_vao: MaTran,
    rieng_ra: MaTran,
    n5: Vec<f32>,
    he: f32,
    /// nhìn được cả bài, hay chỉ `cua` mẩu gần nhất
    xa: bool,
    /// tầng giữ bảng nhớ mà tầng này đọc
    nho: usize,
}
#[derive(Default)]
struct Nho {
    k: Vec<f32>,
    v: Vec<f32>,
}

pub struct MoHinh {
    tep: File,
    cho_rieng: u64,
    chu: MaTran,
    rieng: MaTran,
    n_rieng: Vec<f32>,
    n_ra: Vec<f32>,
    tang: Vec<Tang>,
    gan: Xoay,
    xa: Xoay,
    nho: Vec<Nho>,
    da: usize,
    d: usize,
    d_rieng: usize,
    dau: usize,
    cua: usize,
    eps: f32,
    pub ep: f32,
}

impl MoHinh {
    pub fn mo(p: &mut Nhom, g: Gguf) -> io::Result<MoHinh> {
        let hong = |s: &str| io::Error::new(io::ErrorKind::InvalidData, s.to_string());
        if g.chu("general.architecture") != "gemma4" {
            return Err(hong("tệp này không phải Gemma 4"));
        }
        let so = |k: &str| g.so(&format!("gemma4.{k}")).map(|x| x as usize);
        let (d, so_tang) = (so("embedding_length")?, so("block_count")?);
        let (dau, dau_kv) = (so("attention.head_count")?, so("attention.head_count_kv")?);
        let (d_xa, d_gan) = (so("attention.key_length")?, so("attention.key_length_swa")?);
        let (cua, chung) = (so("attention.sliding_window")?, so("attention.shared_kv_layers")?);
        let d_rieng = so("embedding_length_per_layer_input")?;
        let ffn = g.ds_so("gemma4.feed_forward_length")?;
        let kieu = g.ds_so("gemma4.attention.sliding_window_pattern")?;
        let tu = so_tang.saturating_sub(chung);
        if dau_kv != 1
            || tu < 2
            || ffn.len() != so_tang
            || kieu.len() != so_tang
            || kieu[tu - 1] != 0.0
            || kieu[tu - 2] == 0.0
        {
            return Err(hong("cỡ mô hình này chưa dùng được"));
        }
        let eps = g.so("gemma4.attention.layer_norm_rms_epsilon")? as f32;
        let f = |ten: &str, n: usize| -> io::Result<Vec<f32>> {
            let mut b = vec![0u8; n * 4];
            doc_tai(&g.tep, g.bang(ten, F32, &[n])?.cho, &mut b)?;
            Ok(b.chunks_exact(4).map(|x| f32::from_le_bytes([x[0], x[1], x[2], x[3]])).collect())
        };
        let mut m = |ten: &str, a: usize, b: usize| MaTran::doc(p, &g, ten, a, b);
        let mut tang = vec![];
        for i in 0..so_tang {
            let t = |s: &str| format!("blk.{i}.{s}.weight");
            let xa = kieu[i] == 0.0;
            let (dk, h) = (if xa { d_xa } else { d_gan }, ffn[i] as usize);
            tang.push(Tang {
                n1: f(&t("attn_norm"), d)?,
                nq: f(&t("attn_q_norm"), dk)?,
                q: m(&t("attn_q"), d, dk * dau)?,
                kv: if i < tu {
                    Some((f(&t("attn_k_norm"), dk)?, m(&t("attn_k"), d, dk)?, m(&t("attn_v"), d, dk)?))
                } else {
                    None
                },
                o: m(&t("attn_output"), dk * dau, d)?,
                n2: f(&t("post_attention_norm"), d)?,
                n3: f(&t("ffn_norm"), d)?,
                cong: m(&t("ffn_gate"), d, h)?,
                len: m(&t("ffn_up"), d, h)?,
                xuong: m(&t("ffn_down"), h, d)?,
                n4: f(&t("post_ffw_norm"), d)?,
                rieng_vao: m(&t("inp_gate"), d, d_rieng)?,
                rieng_ra: m(&t("proj"), d_rieng, d)?,
                n5: f(&t("post_norm"), d)?,
                he: f(&t("layer_output_scale"), 1)?[0],
                xa,
                nho: if i < tu { i } else { tu - if xa { 1 } else { 2 } },
            });
        }
        let chia = f("rope_freqs.weight", d_xa / 2)?;
        let so_mau = g.bang_dai("token_embd.weight");
        Ok(MoHinh {
            cho_rieng: g.bang("per_layer_token_embd.weight", Q4_0, &[d_rieng * so_tang, so_mau])?.cho,
            chu: m("token_embd.weight", d, so_mau)?,
            rieng: m("per_layer_model_proj.weight", d, d_rieng * so_tang)?,
            n_rieng: f("per_layer_proj_norm.weight", d_rieng)?,
            n_ra: f("output_norm.weight", d)?,
            nho: (0..tu).map(|_| Nho::default()).collect(),
            gan: Xoay::moi(g.so("gemma4.rope.freq_base_swa")?, d_gan, None),
            xa: Xoay::moi(g.so("gemma4.rope.freq_base")?, d_xa, Some(&chia)),
            ep: g.so("gemma4.final_logit_softcapping")? as f32,
            tep: g.tep,
            tang,
            da: 0,
            d,
            d_rieng,
            dau,
            cua,
            eps,
        })
    }
    /// Đã đọc bao nhiêu mẩu
    pub fn da(&self) -> usize {
        self.da
    }
    pub fn so_mau(&self) -> usize {
        self.chu.ra
    }
    /// Quên bớt, chỉ giữ `n` mẩu đầu
    pub fn ve(&mut self, n: usize) {
        self.da = self.da.min(n);
        for (t, b) in self.tang.iter().zip(&mut self.nho) {
            b.k.truncate(self.da * t.nq.len());
            b.v.truncate(self.da * t.nq.len());
        }
    }
    /// Phần chữ dành riêng cho từng tầng, mỗi mẩu một dòng gồm các tầng nối nhau
    fn chu_rieng(&self, p: &mut Nhom, mau: &[u32], x: &[f32]) -> io::Result<Vec<f32>> {
        let n = self.rieng.ra;
        let x = Luong::moi(p, x);
        let mut ra = self.rieng.nhan(p, &x);
        let nua = 0.5f32.sqrt();
        let w: Vec<f32> = self.n_rieng.iter().map(|x| x * nua).collect();
        chuan(p, &mut ra, Some(&w), self.d_rieng, self.eps * self.d as f32);
        let nang = n / KHOI * 18;
        let mut b = vec![0u8; nang];
        let he = (self.d_rieng as f32).sqrt() * nua;
        for (id, ra) in mau.iter().zip(ra.chunks_exact_mut(n)) {
            doc_tai(&self.tep, self.cho_rieng + *id as u64 * nang as u64, &mut b)?;
            for (b, o) in b.chunks_exact(18).zip(ra.chunks_exact_mut(KHOI)) {
                let s = f16([b[0], b[1]]) * he;
                let (o1, o2) = o.split_at_mut(16);
                for ((b, o1), o2) in b[2..].iter().zip(o1).zip(o2) {
                    *o1 += ((b & 15) as f32 - 8.0) * s;
                    *o2 += ((b >> 4) as f32 - 8.0) * s;
                }
            }
        }
        Ok(ra)
    }
    /// Đọc thêm một nhóm mẩu. `can` thì trả về điểm của mọi mẩu có thể đứng sau mẩu cuối.
    pub fn doc(&mut self, p: &mut Nhom, mau: &[u32], can: bool) -> io::Result<Option<Vec<f32>>> {
        let d = self.d;
        let mut m = mau.len();
        let mut x = vec![0f32; m * d];
        for (id, x) in mau.iter().zip(x.chunks_exact_mut(d)) {
            self.chu.dong(*id as usize, (d as f32).sqrt(), x);
        }
        let mut rieng = self.chu_rieng(p, mau, &x)?;
        let n_rieng = self.rieng.ra;
        for i in 0..self.tang.len() {
            let t = &self.tang[i];
            if t.kv.is_none() && self.tang[i - 1].kv.is_some() {
                // các tầng còn lại không ghi nhớ gì nữa, chỉ mẩu cuối cần đi tiếp
                if !can {
                    break;
                }
                x.drain(..(m - 1) * d);
                rieng.drain(..(m - 1) * n_rieng);
                m = 1;
            }
            // vị trí của dòng đầu trong nhóm
            let vt = self.da + mau.len() - m;
            let dk = t.nq.len();
            let xoay = if t.xa { &self.xa } else { &self.gan };

            let y = chuan_ra(p, &x, &t.n1, self.eps);
            let y = Luong::moi(p, &y);
            let mut q = t.q.nhan(p, &y);
            chuan(p, &mut q, Some(&t.nq), dk, self.eps);
            xoay.xoay(&mut q, dk, self.dau, vt);
            if let Some((nk, k, v)) = &t.kv {
                let (mut k, mut v) = (k.nhan(p, &y), v.nhan(p, &y));
                chuan(p, &mut k, Some(nk), dk, self.eps);
                chuan(p, &mut v, None, dk, self.eps);
                xoay.xoay(&mut k, dk, 1, vt);
                let b = &mut self.nho[i];
                b.k.extend_from_slice(&k);
                b.v.extend_from_slice(&v);
            }
            let cua = if t.xa { usize::MAX } else { self.cua };
            let a = xem(p, &q, &self.nho[t.nho], dk, self.dau, vt, cua);
            let a = Luong::moi(p, &a);
            let mut a = t.o.nhan(p, &a);
            chuan(p, &mut a, Some(&t.n2), d, self.eps);
            cong(&mut x, &a);

            let y = chuan_ra(p, &x, &t.n3, self.eps);
            let y = Luong::moi(p, &y);
            let (mut c, l) = (t.cong.nhan(p, &y), t.len.nhan(p, &y));
            chia(p, &mut c, 1, |k, c| {
                ApproxGelu {}.map_mut(c);
                c.iter_mut().zip(&l[k..]).for_each(|(a, b)| *a *= b);
            });
            let c = Luong::moi(p, &c);
            let mut c = t.xuong.nhan(p, &c);
            chuan(p, &mut c, Some(&t.n4), d, self.eps);
            cong(&mut x, &c);

            let y = Luong::moi(p, &x);
            let mut c = t.rieng_vao.nhan(p, &y);
            ApproxGelu {}.map_mut(&mut c);
            for (c, r) in c.chunks_exact_mut(self.d_rieng).zip(rieng.chunks_exact(n_rieng)) {
                c.iter_mut().zip(&r[i * self.d_rieng..]).for_each(|(a, b)| *a *= b);
            }
            let c = Luong::moi(p, &c);
            let mut c = t.rieng_ra.nhan(p, &c);
            chuan(p, &mut c, Some(&t.n5), d, self.eps);
            for (a, b) in x.iter_mut().zip(&c) {
                *a = (*a + b) * t.he;
            }
        }
        self.da += mau.len();
        if !can {
            return Ok(None);
        }
        let y = chuan_ra(p, &x[x.len() - d..], &self.n_ra, self.eps);
        let y = Luong::moi(p, &y);
        Ok(Some(self.chu.nhan(p, &y)))
    }
}

/// Mỗi mẩu nhìn lại các mẩu trước nó, nhiều nhất `cua` mẩu kể cả chính nó, và gom lại những gì liên quan.
/// `q` có `dau` dòng cho mỗi mẩu, mẩu đầu ở vị trí `vt`.
fn xem(p: &mut Nhom, q: &[f32], nho: &Nho, dk: usize, dau: usize, vt: usize, cua: usize) -> Vec<f32> {
    if q.len() == dk * dau {
        return xem_mot(p, q, nho, dk, dau, vt, cua);
    }
    /// xem từng khúc bấy nhiêu mẩu để bảng nhớ nằm gọn trong bộ nhớ đệm
    const KHUC: usize = 32;
    let m = q.len() / (dk * dau);
    let mut ra = vec![0f32; q.len()];
    let gom = m.div_ceil(p.so() * 2) * dau;
    let nhanh = nhanh();
    let o = Ghi::moi(&mut ra);
    p.chay((m * dau).div_ceil(gom), &|i| {
        let hang = i * gom..((i + 1) * gom).min(m * dau);
        let tu = |r: usize| (vt + r / dau + 1).saturating_sub(cua);
        let den = |r: usize| vt + r / dau + 1;
        let (a, b) = (tu(hang.start), den(hang.end - 1));
        let n = b - a;
        let mut diem = vec![0f32; hang.len() * n];
        for k in (a..b).step_by(KHUC) {
            for (r, diem) in hang.clone().zip(diem.chunks_exact_mut(n)) {
                let q = &q[r * dk..][..dk];
                for j in k.max(tu(r))..(k + KHUC).min(den(r)) {
                    diem[j - a] = cham(q, &nho.k[j * dk..][..dk], nhanh);
                }
            }
        }
        for (r, diem) in hang.clone().zip(diem.chunks_exact_mut(n)) {
            Softmax::new_mut(&mut diem[tu(r) - a..den(r) - a]).dispatch();
        }
        for k in (a..b).step_by(KHUC) {
            for (r, diem) in hang.clone().zip(diem.chunks_exact(n)) {
                // Safety: mỗi dòng chỉ một luồng ghi
                let o = unsafe { o.doan(r * dk, dk) };
                for j in k.max(tu(r))..(k + KHUC).min(den(r)) {
                    cong_he(o, diem[j - a], &nho.v[j * dk..][..dk], nhanh);
                }
            }
        }
    });
    ra
}
/// Như trên khi chỉ có một mẩu: chia bảng nhớ cho các luồng, mỗi dòng đọc từ RAM đúng một lần cho cả `dau` đầu
fn xem_mot(p: &mut Nhom, q: &[f32], nho: &Nho, dk: usize, dau: usize, vt: usize, cua: usize) -> Vec<f32> {
    let a = (vt + 1).saturating_sub(cua);
    let n = vt + 1 - a;
    let khuc = n.div_ceil(p.so()).max(64);
    let so = n.div_ceil(khuc);
    let nhanh = nhanh();
    let (k, v) = (&nho.k[a * dk..][..n * dk], &nho.v[a * dk..][..n * dk]);
    let mut diem = vec![0f32; dau * n];
    let o = Ghi::moi(&mut diem);
    p.chay(so, &|i| {
        for j in i * khuc..((i + 1) * khuc).min(n) {
            for (r, q) in q.chunks_exact(dk).enumerate() {
                // Safety: mỗi cột chỉ một luồng ghi
                unsafe { o.doan(r * n + j, 1)[0] = cham(q, &k[j * dk..][..dk], nhanh) };
            }
        }
    });
    diem.chunks_exact_mut(n).for_each(|d| {
        Softmax::new_mut(d).dispatch();
    });
    // mỗi luồng cộng phần của mình, xong gộp lại
    let mut phan = vec![0f32; so * dau * dk];
    let o = Ghi::moi(&mut phan);
    p.chay(so, &|i| {
        // Safety: mỗi luồng một phần riêng
        let o = unsafe { o.doan(i * dau * dk, dau * dk) };
        for j in i * khuc..((i + 1) * khuc).min(n) {
            for (r, o) in o.chunks_exact_mut(dk).enumerate() {
                cong_he(o, diem[r * n + j], &v[j * dk..][..dk], nhanh);
            }
        }
    });
    let mut ra = phan[..dau * dk].to_vec();
    phan[dau * dk..].chunks_exact(dau * dk).for_each(|x| cong(&mut ra, x));
    ra
}
