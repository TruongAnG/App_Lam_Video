//! Khớp một tệp giọng dài với từng cảnh: tìm chỗ ngắt hơi rồi chia sao cho hợp số tiếng của mỗi cảnh nhất.
/// Các khoảng im đủ dài: (bắt đầu, kết thúc) tính bằng giây
pub fn khoang_im(x: &[f32], hz: u32, it_nhat: f32) -> Vec<(f32, f32)> {
    let b = (hz as usize / 100).max(1);
    let m: Vec<f32> = x.chunks(b).map(|c| (c.iter().map(|v| v * v).sum::<f32>() / c.len() as f32).sqrt()).collect();
    let mut s = m.clone();
    s.sort_by(f32::total_cmp);
    let to = s.get(s.len() * 9 / 10).copied().unwrap_or(0.0);
    let nen = s.get(s.len() / 20).copied().unwrap_or(0.0);
    let ng = (to * 0.09).max(nen * 1.8).min(to * 0.3);
    let mut o = vec![];
    let mut a = None;
    for (i, v) in m.iter().chain(std::iter::once(&f32::MAX)).enumerate() {
        if *v < ng {
            a.get_or_insert(i);
        } else if let Some(k) = a.take() {
            if (i - k) as f32 * 0.01 >= it_nhat {
                o.push((k as f32 * 0.01, i as f32 * 0.01));
            }
        }
    }
    o
}
/// Chia `x` thành `nang.len()` đoạn, `nang[i]` là số tiếng của cảnh `i`. Trả về (đầu, cuối) từng đoạn theo giây
pub fn chia(x: &[f32], hz: u32, nang: &[f32]) -> Vec<(f32, f32)> {
    let n = nang.len();
    let dai = x.len() as f32 / hz as f32;
    if n == 0 {
        return vec![];
    }
    let im = khoang_im(x, hz, 0.12);
    let dau = im.first().filter(|g| g.0 < 0.02).map_or(0.0, |g| (g.1 - 0.06).max(0.0));
    let cuoi = im.last().filter(|g| g.1 > dai - 0.03).map_or(dai, |g| (g.0 + 0.12).min(dai));
    if n == 1 {
        return vec![(dau, cuoi)];
    }
    let g: Vec<(f32, f32)> = im.into_iter().filter(|g| g.0 > dau + 0.05 && g.1 < cuoi - 0.05).collect();
    let tong: f32 = nang.iter().map(|v| v.max(0.5)).sum();
    let toc = (cuoi - dau) / tong;
    // không đủ chỗ ngắt: chia theo số tiếng
    if g.len() < n - 1 {
        let mut t = dau;
        return nang
            .iter()
            .map(|v| {
                let a = t;
                t += v.max(0.5) * toc;
                (a, t.min(cuoi))
            })
            .collect();
    }
    // quy hoạch động: phạt khi đoạn dài ngắn khác dự đoán, thưởng chỗ ngắt hơi dài
    let phi = |a: f32, b: f32, v: f32| {
        let d = v.max(0.5) * toc;
        let r = ((b - a).max(0.05) / d).ln();
        r * r * (4.0 + d)
    };
    let m = g.len();
    let mut c = vec![vec![f32::MAX; m]; n - 1];
    let mut l = vec![vec![0usize; m]; n - 1];
    for j in 0..m {
        c[0][j] = phi(dau, g[j].0, nang[0]) - (g[j].1 - g[j].0).min(1.2) * 1.6;
    }
    for i in 1..n - 1 {
        for j in i..m {
            for k in i - 1..j {
                if c[i - 1][k] == f32::MAX {
                    continue;
                }
                let v = c[i - 1][k] + phi(g[k].1, g[j].0, nang[i]) - (g[j].1 - g[j].0).min(1.2) * 1.6;
                if v < c[i][j] {
                    c[i][j] = v;
                    l[i][j] = k;
                }
            }
        }
    }
    let mut j = (n - 2..m)
        .min_by(|a, b| {
            (c[n - 2][*a] + phi(g[*a].1, cuoi, nang[n - 1]))
                .total_cmp(&(c[n - 2][*b] + phi(g[*b].1, cuoi, nang[n - 1])))
        })
        .unwrap_or(m - 1);
    let mut o = vec![0; n - 1];
    for i in (0..n - 1).rev() {
        o[i] = j;
        j = l[i][j];
    }
    (0..n)
        .map(|i| {
            let a = if i == 0 { dau } else { (g[o[i - 1]].1 - 0.06).max(g[o[i - 1]].0) };
            let b = if i == n - 1 { cuoi } else { (g[o[i]].0 + 0.12).min(g[o[i]].1) };
            (a, b)
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chia_dung_cho_ngat() {
        let hz = 16000;
        let mut x = vec![];
        let noi = |x: &mut Vec<f32>, s: f32| {
            let n = (s * hz as f32) as usize;
            x.extend((0..n).map(|i| (i as f32 * 0.3).sin() * 0.4));
        };
        let im = |x: &mut Vec<f32>, s: f32| x.extend(vec![0.0; (s * hz as f32) as usize]);
        im(&mut x, 0.3);
        noi(&mut x, 1.0);
        im(&mut x, 0.15);
        noi(&mut x, 1.1);
        im(&mut x, 0.5);
        noi(&mut x, 1.0);
        im(&mut x, 0.45);
        noi(&mut x, 3.0);
        im(&mut x, 0.3);
        let r = chia(&x, hz, &[8.0, 4.0, 12.0]);
        assert_eq!(r.len(), 3);
        assert!((r[1].0 - 3.05).abs() < 0.12, "{r:?}");
        assert!((r[2].0 - 4.5).abs() < 0.12, "{r:?}");
    }
}
