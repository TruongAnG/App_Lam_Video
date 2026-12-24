//! Đóng gói hình H.264 và tiếng AAC thành một tệp MP4 mở được ở mọi nơi (mục lục nằm đầu tệp).
/// Một khung hình đã nén
#[derive(Clone, Debug)]
pub struct KhungNen {
    pub du_lieu: Vec<u8>,
    /// thời điểm hiện, micro giây
    pub luc: i64,
    pub khoa: bool,
}
pub struct HinhNen<'a> {
    pub w: u32,
    pub h: u32,
    pub nhip: f64,
    /// AVCDecoderConfigurationRecord
    pub cau_hinh: &'a [u8],
    pub khung: &'a [KhungNen],
}
pub struct TiengNen<'a> {
    pub hz: u32,
    pub kenh: u16,
    pub so_mau: u64,
    pub goi: &'a [Vec<u8>],
}
struct Hop(Vec<u8>);
impl Hop {
    fn b(mut self, v: &[u8]) -> Self {
        self.0.extend_from_slice(v);
        self
    }
    fn u8(self, v: u8) -> Self {
        self.b(&[v])
    }
    fn u16(self, v: u16) -> Self {
        self.b(&v.to_be_bytes())
    }
    fn u32(self, v: u32) -> Self {
        self.b(&v.to_be_bytes())
    }
    fn i32(self, v: i32) -> Self {
        self.b(&v.to_be_bytes())
    }
    fn khong(self, n: usize) -> Self {
        self.b(&vec![0; n])
    }
    fn bang(mut self) -> Self {
        for v in [0x10000u32, 0, 0, 0, 0x10000, 0, 0, 0, 0x40000000] {
            self = self.u32(v);
        }
        self
    }
}
fn n() -> Hop {
    Hop(vec![])
}
fn hop(ten: &[u8; 4], v: Hop) -> Vec<u8> {
    let mut o = ((v.0.len() + 8) as u32).to_be_bytes().to_vec();
    o.extend_from_slice(ten);
    o.extend(v.0);
    o
}
fn gop(ten: &[u8; 4], v: &[Vec<u8>]) -> Vec<u8> {
    hop(ten, Hop(v.concat()))
}
/// Bảng thời lượng: gộp các mẫu liền nhau có cùng thời lượng
fn stts(d: &[u32]) -> Vec<u8> {
    let mut g: Vec<(u32, u32)> = vec![];
    for v in d {
        match g.last_mut() {
            Some(l) if l.1 == *v => l.0 += 1,
            _ => g.push((1, *v)),
        }
    }
    let mut h = n().u32(0).u32(g.len() as u32);
    for (a, b) in g {
        h = h.u32(a).u32(b);
    }
    hop(b"stts", h)
}
fn stsz(d: &[usize]) -> Vec<u8> {
    let mut h = n().u32(0).u32(0).u32(d.len() as u32);
    for v in d {
        h = h.u32(*v as u32);
    }
    hop(b"stsz", h)
}
fn stsc(d: &[u32]) -> Vec<u8> {
    let mut g: Vec<(u32, u32)> = vec![];
    for (i, v) in d.iter().enumerate() {
        if g.last().map(|l| l.1) != Some(*v) {
            g.push((i as u32 + 1, *v));
        }
    }
    let mut h = n().u32(0).u32(g.len() as u32);
    for (a, b) in g {
        h = h.u32(a).u32(b).u32(1);
    }
    hop(b"stsc", h)
}
fn stco(d: &[u32]) -> Vec<u8> {
    let mut h = n().u32(0).u32(d.len() as u32);
    for v in d {
        h = h.u32(*v);
    }
    hop(b"stco", h)
}
fn dinf() -> Vec<u8> {
    gop(b"dinf", &[hop(b"dref", Hop([n().u32(0).u32(1).0, hop(b"url ", n().u32(1))].concat()))])
}
fn mdhd(nhip: u32, dai: u64) -> Vec<u8> {
    hop(b"mdhd", n().u32(0).u32(0).u32(0).u32(nhip).u32(dai as u32).u16(0x55c4).u16(0))
}
fn hdlr(loai: &[u8; 4], ten: &[u8]) -> Vec<u8> {
    hop(b"hdlr", n().u32(0).u32(0).b(loai).khong(12).b(ten).u8(0))
}
fn tkhd(id: u32, dai: u32, tieng: bool, w: u32, h: u32) -> Vec<u8> {
    hop(
        b"tkhd",
        n().u32(3)
            .u32(0)
            .u32(0)
            .u32(id)
            .u32(0)
            .u32(dai)
            .khong(8)
            .u16(0)
            .u16(tieng as u16)
            .u16(if tieng { 0x100 } else { 0 })
            .u16(0)
            .bang()
            .u32(w << 16)
            .u32(h << 16),
    )
}
fn elst(dai: u32, tu: i32) -> Vec<u8> {
    gop(b"edts", &[hop(b"elst", n().u32(0).u32(1).u32(dai).i32(tu).u32(0x10000))])
}
fn esds(hz: u32, kenh: u16, tb: u32) -> Vec<u8> {
    let c = crate::aac::audio_specific_config(hz, kenh);
    hop(
        b"esds",
        n().u32(0)
            .b(&[3, 25])
            .u16(2)
            .u8(0)
            .b(&[4, 17, 0x40, 0x15, 0, 0x18, 0])
            .u32(tb * 3 / 2)
            .u32(tb)
            .b(&[5, 2])
            .b(&c)
            .b(&[6, 1, 2]),
    )
}
/// Ghép tất cả thành tệp MP4
pub fn dong_goi(v: &HinhNen, a: Option<&TiengNen>) -> Vec<u8> {
    const NV: u32 = 90000;
    const NP: u32 = 1000;
    let k = v.khung;
    let doi = |us: i64| (us as f64 * NV as f64 / 1e6).round() as i64;
    let hien: Vec<i64> = k.iter().map(|f| doi(f.luc)).collect();
    let mut giai = hien.clone();
    giai.sort();
    let lui = giai.iter().zip(&hien).map(|(g, h)| g - h).max().unwrap_or(0).max(0);
    let mot = (NV as f64 / v.nhip).round() as i64;
    let dv: Vec<u32> =
        (0..k.len()).map(|i| if i + 1 < k.len() { giai[i + 1] - giai[i] } else { mot }.max(1) as u32).collect();
    let dai_v: u64 = dv.iter().map(|d| *d as u64).sum();
    let ph_v = (dai_v * NP as u64 / NV as u64) as u32;
    // xen kẽ hình và tiếng từng nửa giây để xem trực tuyến không giật
    let mut kv: Vec<Vec<usize>> = vec![];
    let mut t = 0u64;
    for (i, d) in dv.iter().enumerate() {
        let o = (t / (NV as u64 / 2)) as usize;
        while kv.len() <= o {
            kv.push(vec![]);
        }
        kv[o].push(i);
        t += *d as u64;
    }
    let mut ka: Vec<Vec<usize>> = vec![];
    if let Some(a) = a {
        for i in 0..a.goi.len() {
            let o = (i as u64 * 1024 * 2 / a.hz as u64) as usize;
            while ka.len() <= o {
                ka.push(vec![]);
            }
            ka[o].push(i);
        }
    }
    let ftyp = hop(b"ftyp", n().b(b"isom").u32(512).b(b"isomiso2avc1mp41"));
    let nh = kv.len().max(ka.len());
    let moov = |goc: u32| -> Vec<u8> {
        let (mut ov, mut oa, mut p) = (vec![], vec![], goc);
        for i in 0..nh {
            if let Some(c) = kv.get(i).filter(|c| !c.is_empty()) {
                ov.push(p);
                p += c.iter().map(|i| k[*i].du_lieu.len() as u32).sum::<u32>();
            }
            if let (Some(c), Some(a)) = (ka.get(i).filter(|c| !c.is_empty()), a) {
                oa.push(p);
                p += c.iter().map(|i| a.goi[*i].len() as u32).sum::<u32>();
            }
        }
        let avc1 = hop(
            b"avc1",
            Hop([
                n().khong(6)
                    .u16(1)
                    .khong(16)
                    .u16(v.w as u16)
                    .u16(v.h as u16)
                    .u32(0x480000)
                    .u32(0x480000)
                    .u32(0)
                    .u16(1)
                    .khong(32)
                    .u16(24)
                    .u16(0xffff)
                    .0,
                hop(b"avcC", n().b(v.cau_hinh)),
                hop(b"colr", n().b(b"nclx").u16(1).u16(1).u16(1).u8(0)),
                hop(b"pasp", n().u32(1).u32(1)),
            ]
            .concat()),
        );
        let mut bang = vec![hop(b"stsd", Hop([n().u32(0).u32(1).0, avc1].concat())), stts(&dv)];
        if lui > 0 {
            let mut h = n().u32(0).u32(k.len() as u32);
            for (g, t) in giai.iter().zip(&hien) {
                h = h.u32(1).u32((t - g + lui) as u32);
            }
            bang.push(hop(b"ctts", h));
        }
        let kh: Vec<u32> = k.iter().enumerate().filter(|f| f.1.khoa).map(|f| f.0 as u32 + 1).collect();
        if kh.len() < k.len() {
            let mut h = n().u32(0).u32(kh.len() as u32);
            for i in &kh {
                h = h.u32(*i);
            }
            bang.push(hop(b"stss", h));
        }
        bang.extend([
            stsc(&kv.iter().filter(|c| !c.is_empty()).map(|c| c.len() as u32).collect::<Vec<_>>()),
            stsz(&k.iter().map(|f| f.du_lieu.len()).collect::<Vec<_>>()),
            stco(&ov),
        ]);
        let mut o = vec![];
        let mut ph = ph_v;
        let tv = gop(
            b"trak",
            &[
                tkhd(1, ph_v, false, v.w, v.h),
                elst(ph_v, lui as i32),
                gop(
                    b"mdia",
                    &[
                        mdhd(NV, dai_v),
                        hdlr(b"vide", b"Hinh"),
                        gop(b"minf", &[hop(b"vmhd", n().u32(1).khong(8)), dinf(), gop(b"stbl", &bang)]),
                    ],
                ),
            ],
        );
        let ta = a.map(|a| {
            let d = (a.so_mau * NP as u64 / a.hz as u64) as u32;
            ph = ph.max(d);
            let tb = (a.goi.iter().map(|g| g.len() as u64 * 8).sum::<u64>() * a.hz as u64
                / (a.goi.len().max(1) as u64 * 1024)) as u32;
            let mp4a = hop(
                b"mp4a",
                Hop([
                    n().khong(6).u16(1).khong(8).u16(a.kenh).u16(16).u32(0).u32(a.hz << 16).0,
                    esds(a.hz, a.kenh, tb),
                ]
                .concat()),
            );
            let bang = [
                hop(b"stsd", Hop([n().u32(0).u32(1).0, mp4a].concat())),
                stts(&vec![1024; a.goi.len()]),
                stsc(&ka.iter().filter(|c| !c.is_empty()).map(|c| c.len() as u32).collect::<Vec<_>>()),
                stsz(&a.goi.iter().map(|g| g.len()).collect::<Vec<_>>()),
                stco(&oa),
            ];
            gop(
                b"trak",
                &[
                    tkhd(2, d, true, 0, 0),
                    elst(d, 1024),
                    gop(
                        b"mdia",
                        &[
                            mdhd(a.hz, a.goi.len() as u64 * 1024),
                            hdlr(b"soun", b"Tieng"),
                            gop(b"minf", &[hop(b"smhd", n().u32(0).u32(0)), dinf(), gop(b"stbl", &bang)]),
                        ],
                    ),
                ],
            )
        });
        o.push(hop(
            b"mvhd",
            n().u32(0).u32(0).u32(0).u32(NP).u32(ph).u32(0x10000).u16(0x100).khong(10).bang().khong(24).u32(3),
        ));
        o.push(tv);
        if let Some(t) = ta {
            o.push(t);
        }
        gop(b"moov", &o)
    };
    let dai = moov(0).len();
    let goc = (ftyp.len() + dai + 8) as u32;
    let mut o = ftyp;
    o.extend(moov(goc));
    let than: usize =
        k.iter().map(|f| f.du_lieu.len()).sum::<usize>() + a.map_or(0, |a| a.goi.iter().map(|g| g.len()).sum());
    o.reserve(than + 8);
    o.extend(((than + 8) as u32).to_be_bytes());
    o.extend(b"mdat");
    for i in 0..nh {
        if let Some(c) = kv.get(i) {
            for j in c {
                o.extend(&k[*j].du_lieu);
            }
        }
        if let (Some(c), Some(a)) = (ka.get(i), a) {
            for j in c {
                o.extend(&a.goi[*j]);
            }
        }
    }
    o
}
/// Đổi ảnh RGBA sang I420 (BT.709, dải hẹp) để nén
pub fn i420(px: &[u8], w: usize, h: usize) -> Vec<u8> {
    let (cw, ch) = (w / 2, h / 2);
    let mut o = vec![0u8; w * h + cw * ch * 2];
    let (y, c) = o.split_at_mut(w * h);
    let (u, v) = c.split_at_mut(cw * ch);
    for (d, s) in y.iter_mut().zip(px.as_chunks::<4>().0) {
        *d = ((s[0] as u32 * 11966 + s[1] as u32 * 40254 + s[2] as u32 * 4064 + (16 << 16) + 32768) >> 16) as u8;
    }
    for j in 0..ch {
        let (a, b) = (&px[j * 2 * w * 4..(j * 2 + 1) * w * 4], &px[(j * 2 + 1) * w * 4..(j * 2 + 2) * w * 4]);
        for i in 0..cw {
            let k = i * 8;
            let t = |q: usize| (a[k + q] as i32 + a[k + 4 + q] as i32 + b[k + q] as i32 + b[k + 4 + q] as i32) >> 2;
            let (r, g, l) = (t(0), t(1), t(2));
            u[j * cw + i] = ((r * -6596 + g * -22189 + l * 28784 + (128 << 16) + 32768) >> 16) as u8;
            v[j * cw + i] = ((r * 28784 + g * -26145 + l * -2639 + (128 << 16) + 32768) >> 16) as u8;
        }
    }
    o
}
