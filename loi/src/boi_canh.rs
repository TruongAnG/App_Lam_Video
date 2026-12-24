//! Bối cảnh: mỗi nơi là vài lớp hình (0 xa, 1 giữa, 2 gần). Kiểu hình nào cũng dùng chung các hình này rồi tô theo cách của nó.
use crate::{duong::*, mau::*, nhip::*};
#[derive(Clone, Copy, Default)]
pub struct O {
    pub khong_vien: bool,
    pub mong: bool,
    pub gop: bool,
    pub khoi: bool,
    pub den: bool,
    pub mo: f32,
    pub duong: f32,
}
pub const O0: O = O { khong_vien: false, mong: false, gop: false, khoi: false, den: false, mo: 0.0, duong: 0.0 };
const KV: O = O { khong_vien: true, ..O0 };
const MO: O = O { mong: true, ..O0 };
const KH: O = O { khoi: true, ..O0 };
const GO: O = O { gop: true, ..O0 };
const DM: O = O { den: true, mong: true, ..O0 };
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hu {
    May,
    Sao,
    La,
    BongBong,
    Bui,
    Tuyet,
    Khoi,
    TanLua,
    Mua,
    Tia,
    Den,
}
/// Nơi nhận các hình của bối cảnh
pub trait Nen {
    fn kho(&self) -> (f32, f32, f32, f32); // rộng, cao, u, mặt đất
    fn troi(&mut self, a: Mau, b: Mau, toi: bool);
    fn v(&mut self, lop: usize, d: D, m: Mau, o: O);
    fn sang(&mut self, x: f32, y: f32, r: f32, m: Mau);
    fn hu(&mut self, h: Hu);
}
pub const DS: &[(&str, &str)] = &[
    ("troi", "Bầu trời"),
    ("thanh_pho", "Thành phố"),
    ("pho_viet", "Phố Việt"),
    ("dem", "Thành phố đêm"),
    ("phong_khach", "Phòng khách"),
    ("phong_ngu", "Phòng ngủ"),
    ("bep", "Nhà bếp"),
    ("lop_hoc", "Lớp học"),
    ("van_phong", "Văn phòng"),
    ("benh_vien", "Bệnh viện"),
    ("phong_lab", "Phòng thí nghiệm"),
    ("rung", "Rừng"),
    ("nui", "Núi"),
    ("bien", "Bãi biển"),
    ("duoi_nuoc", "Dưới nước"),
    ("sa_mac", "Sa mạc"),
    ("bang_tuyet", "Băng tuyết"),
    ("dong_que", "Đồng quê"),
    ("duong", "Con đường"),
    ("vu_tru", "Vũ trụ"),
    ("trong_nguoi", "Trong cơ thể"),
    ("hang_dong", "Hang động"),
    ("san_khau", "Sân khấu"),
    ("cho", "Chợ"),
    ("nha_may", "Nhà máy"),
    ("co_dai", "Thời cổ đại"),
    ("nui_lua", "Núi lửa"),
    ("mua", "Trời mưa"),
    ("the_thao", "Sân vận động"),
    ("tron", "Nền trơn"),
];
pub fn ten(m: &str) -> &'static str {
    DS.iter().find(|d| d.0 == m).map(|d| d.1).unwrap_or("Bầu trời")
}
struct L<'a> {
    n: &'a mut dyn Nen,
    h: f32,
    u: f32,
    g: f32,
    x0: f32,
    x1: f32,
    r: Hat,
}
impl L<'_> {
    fn v(&mut self, l: usize, d: D, m: u32, o: O) {
        self.n.v(l, d, h(m), o)
    }
    fn vm(&mut self, l: usize, d: D, m: Mau, o: O) {
        self.n.v(l, d, m, o)
    }
    fn dai(&mut self, l: usize, y: f32, cao: f32, m: u32, o: O) {
        let d = pcn(self.x0, y, self.x1 - self.x0, cao, 0.0);
        self.v(l, d, m, o)
    }
    fn dat(&mut self, l: usize, y: f32, m: u32, o: O) {
        let c = self.h * 1.25 - y;
        self.dai(l, y, c, m, o)
    }
    fn may(&mut self, x: f32, y: f32, s: f32, l: usize, c: u32) {
        self.v(
            l,
            gop(&[
                pbau(x - s * 0.55, y, s * 0.42, s * 0.3),
                pbau(x, y - s * 0.16, s * 0.55, s * 0.42),
                pbau(x + s * 0.55, y, s * 0.45, s * 0.3),
                pcn(x - s * 0.9, y, s * 1.8, s * 0.28, s * 0.14),
            ]),
            c,
            O { gop: true, khong_vien: true, ..O0 },
        )
    }
    fn doi(&mut self, l: usize, y: f32, bd: f32, n: usize, c: u32) {
        self.doi_o(l, y, bd, n, c, O0)
    }
    fn doi_o(&mut self, l: usize, y: f32, bd: f32, n: usize, c: u32, o: O) {
        let p: Vec<_> = (0..=n).map(|i| (lerp(self.x0, self.x1, i as f32 / n as f32), y - bd * self.r.so())).collect();
        let d = pmem_b(&p, false).l(self.x1, self.h * 1.25).l(self.x0, self.h * 1.25).z().xong();
        self.v(l, d, c, o)
    }
    fn nui(&mut self, l: usize, x: f32, y: f32, w: f32, c: f32, m: u32, tuyet: bool) {
        self.v(
            l,
            pdg(&[
                (x - w / 2.0, y),
                (x - w * 0.1, y - c * 0.82),
                (x, y - c),
                (x + w * 0.13, y - c * 0.78),
                (x + w / 2.0, y),
            ]),
            m,
            KH,
        );
        if tuyet {
            self.v(
                l,
                pdg(&[
                    (x - w * 0.1, y - c * 0.82),
                    (x, y - c),
                    (x + w * 0.13, y - c * 0.78),
                    (x + w * 0.05, y - c * 0.7),
                    (x, y - c * 0.78),
                    (x - w * 0.06, y - c * 0.68),
                ]),
                0xffffff,
                KV,
            );
        }
    }
    fn cay(&mut self, l: usize, x: f32, y: f32, s: f32, m: u32, thong: bool) {
        self.v(l, pcn(x - s * 0.06, y - s * 0.55, s * 0.12, s * 0.56, s * 0.03), 0x8a5a3a, O0);
        if thong {
            for i in 0..3 {
                let i = i as f32;
                self.vm(
                    l,
                    pdg(&[
                        (x - s * (0.36 - i * 0.07), y - s * (0.3 + i * 0.25)),
                        (x, y - s * (0.78 + i * 0.22)),
                        (x + s * (0.36 - i * 0.07), y - s * (0.3 + i * 0.25)),
                    ]),
                    h(m).nhat(i * 0.08),
                    O0,
                );
            }
        } else {
            self.v(
                l,
                gop(&[
                    pbau(x, y - s * 0.85, s * 0.36, s * 0.34),
                    pbau(x - s * 0.24, y - s * 0.66, s * 0.26, s * 0.24),
                    pbau(x + s * 0.25, y - s * 0.64, s * 0.27, s * 0.25),
                ]),
                m,
                O { gop: true, khoi: true, ..O0 },
            );
        }
    }
    fn dua(&mut self, l: usize, x: f32, y: f32, s: f32) {
        self.v(
            l,
            pdg(&[
                (x - s * 0.05, y),
                (x + s * 0.02, y - s * 0.5),
                (x + s * 0.12, y - s * 0.95),
                (x + s * 0.17, y - s * 0.94),
                (x + s * 0.1, y - s * 0.5),
                (x + s * 0.06, y),
            ]),
            0x9a6b43,
            O0,
        );
        for (a, b) in [(-0.62, -0.1), (-0.5, 0.16), (0.6, -0.08), (0.52, 0.2), (-0.12, -0.34), (0.3, -0.3)] {
            self.v(
                l,
                pmem(
                    &[
                        (x + s * 0.14, y - s * 0.97),
                        (x + s * (0.14 + a * 0.55), y - s * (1.08 - b * 0.3)),
                        (x + s * (0.14 + a), y - s * (0.95 - b)),
                        (x + s * (0.14 + a * 0.5), y - s * (0.99 - b * 0.3)),
                    ],
                    true,
                ),
                0x3f9a55,
                O0,
            );
        }
    }
    fn nha(&mut self, l: usize, x: f32, y: f32, w: f32, c: f32, m: u32, mai: Option<u32>, kinh: u32) {
        self.v(l, pcn(x, y - c, w, c, 0.0), m, KH);
        let nc = ((w / (62.0 * self.u)).round() as i32).max(2);
        let nh = ((c / (88.0 * self.u)).round() as i32).max(2);
        let (gw, gh) = (w / nc as f32, c / nh as f32);
        let mut p = vec![];
        for i in 0..nc {
            for j in 0..nh {
                if self.r.so() > 0.12 {
                    p.push(pcn(
                        x + gw * (i as f32 + 0.24),
                        y - c + gh * (j as f32 + 0.24),
                        gw * 0.52,
                        gh * 0.52,
                        2.0 * self.u,
                    ));
                }
            }
        }
        self.v(l, gop(&p), kinh, O { khong_vien: true, den: true, ..O0 });
        if let Some(k) = mai {
            let u = self.u;
            self.v(l, pcn(x - 6.0 * u, y - c - 14.0 * u, w + 12.0 * u, 18.0 * u, 3.0 * u), k, O0);
        }
    }
    fn co(&mut self, l: usize, y: f32, m: u32, n: usize) {
        let u = self.u;
        let p: Vec<D> = (0..n)
            .map(|i| {
                let x = lerp(self.x0, self.x1, (i as f32 + self.r.so() * 0.8) / n as f32);
                let c = (26.0 + self.r.so() * 34.0) * u;
                let b = 9.0 * u;
                let q = (self.r.so() - 0.5) * 26.0 * u;
                pdg(&[(x - b, y + 6.0 * u), (x + q, y - c), (x + b, y + 6.0 * u)])
            })
            .collect();
        self.v(l, gop(&p), m, KV)
    }
    fn ban(&mut self, l: usize, x: f32, y: f32, w: f32, c: f32, m: u32) {
        let u = self.u;
        for a in [0.07, 0.93] {
            self.vm(l, pcn(x + w * a - 10.0 * u, y - c + 10.0 * u, 20.0 * u, c - 10.0 * u, 0.0), h(m).toi(0.2), O0);
        }
        self.v(l, pcn(x, y - c, w, 28.0 * u, 6.0 * u), m, O0)
    }
    fn phong(&mut self, tuong: u32, san: u32, chan: u32) {
        let (g, u) = (self.g, self.u);
        self.n.troi(h(tuong), h(tuong).nhat(0.22), false);
        self.dat(0, g, san, KV);
        self.van_san(0, g, san);
        self.dai(0, g - 22.0 * u, 22.0 * u, chan, MO)
    }
    /// Ván sàn: vài đường ngang thưa dần về phía người xem và mối nối so le
    fn van_san(&mut self, l: usize, g: f32, san: u32) {
        let u = self.u;
        let (x0, x1) = (self.x0, self.x1);
        let c = h(san).toi(0.1);
        let mut p = vec![];
        let mut y = g;
        let mut k = 46.0 * u;
        let mut i = 0;
        while y + k < self.h * 1.2 {
            let y2 = y + k;
            p.push(pcn(x0, y2, x1 - x0, 3.4 * u, 0.0));
            let b = k * 5.2;
            let mut x = x0 + b * self.r.so();
            while x < x1 {
                p.push(pcn(x, y, 3.4 * u, k, 0.0));
                x += b * (0.75 + self.r.so() * 0.5);
            }
            y = y2;
            k *= 1.32;
            i += 1;
            if i > 9 {
                break;
            }
        }
        self.vm(l, gop(&p), c, KV)
    }
    fn cua_so(&mut self, x: f32, y: f32, w: f32, c: f32, ngoai: u32) {
        let u = self.u;
        self.v(0, pcn(x - 14.0 * u, y - 14.0 * u, w + 28.0 * u, c + 28.0 * u, 6.0 * u), 0xffffff, O0);
        self.v(0, pcn(x, y, w, c, 0.0), ngoai, DM);
        self.may(x + w * 0.4, y + c * 0.4, w * 0.2, 0, 0xffffff);
        self.v(0, pcn(x + w / 2.0 - 6.0 * u, y, 12.0 * u, c, 0.0), 0xffffff, MO);
        self.v(0, pcn(x, y + c / 2.0 - 6.0 * u, w, 12.0 * u, 0.0), 0xffffff, MO)
    }
    fn tranh(&mut self, x: f32, y: f32, w: f32, c: f32, m: u32) {
        self.v(0, pcn(x, y, w, c, 4.0 * self.u), 0xfdf9ee, O0);
        self.v(0, pcn(x + w * 0.12, y + c * 0.12, w * 0.76, c * 0.76, 0.0), m, MO)
    }
    fn chau(&mut self, l: usize, x: f32, y: f32, s: f32) {
        for a in [-0.5f32, -0.22, 0.06, 0.34, 0.55] {
            self.v(
                l,
                pmem(
                    &[
                        (x, y - s * 0.4),
                        (x + a * s * 0.7, y - s * (1.02 - a.abs() * 0.3)),
                        (x + a * s, y - s * (1.08 - a.abs() * 0.5)),
                        (x + a * s * 0.35, y - s * 0.62),
                    ],
                    true,
                ),
                0x4a9d5b,
                O0,
            );
        }
        self.v(
            l,
            pdg(&[(x - s * 0.26, y - s * 0.44), (x + s * 0.26, y - s * 0.44), (x + s * 0.19, y), (x - s * 0.19, y)]),
            0xd9764a,
            O0,
        )
    }
    fn vach(&mut self, y: f32, cao: f32, rong: f32, cach: f32, m: u32) {
        let u = self.u;
        let n = ((self.x1 - self.x0) / (cach * u)).ceil() as i32;
        let p: Vec<D> = (0..n).map(|i| pcn(self.x0 + i as f32 * cach * u, y, rong * u, cao * u, 4.0 * u)).collect();
        self.v(2, gop(&p), m, KV)
    }
}
/// Vẽ bối cảnh `ma` vào `n`; `hat` đổi thì cách sắp đặt đổi
pub fn ve(ma: &str, n: &mut dyn Nen, hat: u32) {
    let (w, hh, u, g) = n.kho();
    let mut l = L { n, h: hh, u, g, x0: -w * 0.1, x1: w * 1.1, r: Hat::moi(hat) };
    let l = &mut l;
    let (x0, x1) = (l.x0, l.x1);
    let rg = x1 - x0;
    match ma {
        "thanh_pho" => {
            l.n.troi(h(0x6fc0ef), h(0xe4f5fc), false);
            l.n.sang(0.2, 0.14, 70.0, h(0xfff6c9));
            l.may(w * 0.75, hh * 0.12, 130.0 * u, 0, 0xffffff);
            l.may(w * 0.4, hh * 0.2, 90.0 * u, 0, 0xffffff);
            let mut x = x0;
            while x < x1 {
                let b = (100.0 + l.r.so() * 90.0) * u;
                let c = (330.0 + l.r.so() * 380.0) * u;
                let m = *l.r.chon(&[0xb6d3e6, 0xa7c6de, 0xc4dceb]);
                l.nha(0, x, g, b, c, m, None, 0xdcecf6);
                x += b + 6.0 * u;
            }
            x = x0;
            while x < x1 {
                let b = (150.0 + l.r.so() * 100.0) * u;
                let c = (200.0 + l.r.so() * 230.0) * u;
                let m = *l.r.chon(&[0xe8a06b, 0xe57f63, 0x6fa8c9, 0xf0c465, 0x8fbf8a, 0xc98bb0]);
                l.nha(1, x, g, b, c, m, Some(0x5b4a4a), 0xfff4cf);
                x += b + 14.0 * u;
            }
            l.dai(2, g, 60.0 * u, 0xd9d3c8, O0);
            l.dat(2, g + 60.0 * u, 0x6a6f7a, O0);
            l.vach(g + 170.0 * u, 14.0, 90.0, 170.0, 0xf4e7a8);
        }
        "pho_viet" => {
            l.n.troi(h(0x7cc7ee), h(0xfdeccb), false);
            l.may(w * 0.3, hh * 0.1, 110.0 * u, 0, 0xffffff);
            let m = [0xf2c14e, 0xe98b6d, 0x8ec6b8, 0xf4e2b0, 0x9bb7e0, 0xe6a5a1, 0xb8d08c];
            let mut i = 0;
            let mut x = x0;
            while x < x1 {
                let b = (120.0 + l.r.so() * 40.0) * u;
                let t = 3 + (l.r.so() * 3.0) as i32;
                let c = t as f32 * 135.0 * u;
                let mc = m[i % 7];
                i += 1;
                l.v(1, pcn(x, g - c, b, c, 0.0), mc, KH);
                for k in 1..t {
                    let y = g - k as f32 * 135.0 * u;
                    l.v(1, pcn(x + b * 0.2, y - 100.0 * u, b * 0.6, 76.0 * u, 3.0 * u), 0x7fb4c9, DM);
                    l.v(1, pcn(x + b * 0.08, y - 26.0 * u, b * 0.84, 12.0 * u, 0.0), 0xffffff, MO);
                }
                l.v(1, pcn(x + b * 0.12, g - 110.0 * u, b * 0.76, 110.0 * u, 0.0), 0x8a6f5c, MO);
                l.v(
                    1,
                    pcn(x - 2.0 * u, g - 142.0 * u, b + 4.0 * u, 34.0 * u, 3.0 * u),
                    [0xd8412f, 0x2f7d5b, 0x2b5fae, 0xf6f1e4][i % 4],
                    O0,
                );
                l.vm(1, pcn(x - 3.0 * u, g - c - 16.0 * u, b + 6.0 * u, 20.0 * u, 0.0), h(mc).toi(0.25), O0);
                x += b + 3.0 * u;
            }
            l.v(1, pcn(w * 0.16, g - 560.0 * u, 18.0 * u, 560.0 * u, 0.0), 0x7b7670, O0);
            l.v(1, pcn(w * 0.16 - 60.0 * u, g - 540.0 * u, 140.0 * u, 12.0 * u, 0.0), 0x7b7670, O0);
            for k in 0..4 {
                let k = k as f32;
                let y = g - (545.0 - k * 10.0) * u;
                l.v(
                    1,
                    But::moi()
                        .m(x0, y - 30.0 * u)
                        .q(w * 0.08, y + 50.0 * u, w * 0.17, y)
                        .q(w * 0.6, y + (120.0 + k * 18.0) * u, x1, y - 20.0 * u)
                        .xong(),
                    0x3d3a3a,
                    O { duong: 3.4 * u, ..O0 },
                );
            }
            l.dai(2, g, 46.0 * u, 0xcfc4b4, O0);
            l.dat(2, g + 46.0 * u, 0x77777e, O0);
        }
        "dem" => {
            l.n.troi(h(0x141b45), h(0x4a4a8c), true);
            l.n.sang(0.76, 0.15, 74.0, h(0xfdf3cf));
            l.n.hu(Hu::Sao);
            let mut x = x0;
            while x < x1 {
                let b = (90.0 + l.r.so() * 90.0) * u;
                let c = (300.0 + l.r.so() * 420.0) * u;
                l.nha(0, x, g, b, c, 0x2b3168, None, 0x6a6fb0);
                x += b + 4.0 * u;
            }
            x = x0;
            while x < x1 {
                let b = (140.0 + l.r.so() * 110.0) * u;
                let c = (180.0 + l.r.so() * 240.0) * u;
                let m = *l.r.chon(&[0x1d2350, 0x232a5e, 0x2a2c63]);
                l.nha(1, x, g, b, c, m, None, 0xffd774);
                x += b + 8.0 * u;
            }
            l.dat(2, g, 0x262a4e, O0);
            l.vach(g + 130.0 * u, 12.0, 90.0, 170.0, 0xa9a37a);
        }
        "phong_khach" => {
            l.phong(0xf3d9b1, 0xc58f62, 0xffffff);
            l.cua_so(w * 0.58, g - 720.0 * u, 300.0 * u, 330.0 * u, 0xaee0f7);
            l.tranh(w * 0.14, g - 690.0 * u, 210.0 * u, 170.0 * u, 0xe98b6d);
            l.tranh(w * 0.14 + 240.0 * u, g - 640.0 * u, 120.0 * u, 150.0 * u, 0x6fa8c9);
            let c = h(0x4f8f8b);
            let b = (620.0 * u).min(w * 0.62);
            let x = w * 0.5 - b / 2.0;
            l.vm(1, pcn(x, g - 280.0 * u, b, 230.0 * u, 40.0 * u), c, KH);
            l.vm(1, pcn(x - 40.0 * u, g - 190.0 * u, 100.0 * u, 180.0 * u, 34.0 * u), c.nhat(0.12), O0);
            l.vm(1, pcn(x + b - 60.0 * u, g - 190.0 * u, 100.0 * u, 180.0 * u, 34.0 * u), c.nhat(0.12), O0);
            l.vm(1, pcn(x + 50.0 * u, g - 130.0 * u, b - 100.0 * u, 90.0 * u, 20.0 * u), c.nhat(0.2), O0);
            l.chau(1, w * 0.5 + b * 0.5 + 130.0 * u, g + 10.0 * u, 270.0 * u);
            l.v(2, pbau(w * 0.5, g + 180.0 * u, w * 0.42, 74.0 * u), 0xe9b7a0, MO);
        }
        "phong_ngu" => {
            l.phong(0x5a6bb0, 0x7c6a8f, 0x8e9ad0);
            l.cua_so(w * 0.12, g - 740.0 * u, 290.0 * u, 320.0 * u, 0x26336f);
            l.n.sang(0.12 + 170.0 * u / w, (g - 650.0 * u) / hh, 34.0, h(0xfdf3cf));
            let (x, b) = (w * 0.3, w * 0.8);
            l.v(1, pcn(x, g - 400.0 * u, b, 400.0 * u, 26.0 * u), 0x8a5b47, KH);
            l.v(1, pcn(x + 30.0 * u, g - 220.0 * u, b, 200.0 * u, 24.0 * u), 0xf2ead9, O0);
            l.v(1, pcn(x + 60.0 * u, g - 290.0 * u, 240.0 * u, 100.0 * u, 40.0 * u), 0xffffff, O0);
            l.v(1, pcn(x + 200.0 * u, g - 210.0 * u, b, 200.0 * u, 26.0 * u), 0xe0785f, KH);
            l.n.hu(Hu::Den);
        }
        "bep" => {
            l.phong(0xf7e3c0, 0xb9b2a6, 0xffffff);
            l.dai(0, g - 560.0 * u, 200.0 * u, 0xdff0ea, KV);
            let n = (rg / (120.0 * u)) as i32 + 1;
            let p: Vec<D> =
                (0..n).map(|i| pcn(x0 + i as f32 * 120.0 * u, g - 560.0 * u, 4.0 * u, 200.0 * u, 0.0)).collect();
            l.v(0, gop(&p), 0xbcd8cf, KV);
            l.dai(0, g - 462.0 * u, 4.0 * u, 0xbcd8cf, KV);
            let n = (rg / (270.0 * u)) as i32 + 1;
            for i in 0..n {
                let x = x0 + (60.0 + i as f32 * 270.0) * u;
                l.v(0, pcn(x, g - 860.0 * u, 250.0 * u, 230.0 * u, 8.0 * u), 0xe98b6d, KH);
                l.v(0, pvong(x + 218.0 * u, g - 690.0 * u, 9.0 * u), 0xfff3d6, O0);
            }
            l.dai(1, g - 322.0 * u, 322.0 * u, 0xd97a5f, O0);
            l.dai(1, g - 360.0 * u, 40.0 * u, 0xf6f2ea, O0);
            let n = (rg / (230.0 * u)) as i32 + 1;
            for i in 0..n {
                let x = x0 + (30.0 + i as f32 * 230.0) * u;
                l.v(1, pcn(x, g - 296.0 * u, 210.0 * u, 260.0 * u, 8.0 * u), 0xe98b6d, MO);
                l.v(1, pcn(x + 84.0 * u, g - 276.0 * u, 42.0 * u, 10.0 * u, 5.0 * u), 0xfff3d6, MO);
            }
            l.v(1, pcn(w * 0.1, g - 450.0 * u, 150.0 * u, 92.0 * u, 12.0 * u), 0x5f6b78, O0);
            l.v(1, pcn(w * 0.1 - 16.0 * u, g - 466.0 * u, 182.0 * u, 18.0 * u, 8.0 * u), 0x7c8996, O0);
            l.chau(1, w * 0.9, g - 358.0 * u, 130.0 * u);
        }
        "lop_hoc" => {
            l.phong(0xf6e6b4, 0xc9a06c, 0xffffff);
            let b = (w * 0.8).min(1100.0 * u);
            let x = (w - b) / 2.0;
            l.v(0, pcn(x - 20.0 * u, g - 760.0 * u, b + 40.0 * u, 440.0 * u, 8.0 * u), 0xa9713f, KH);
            l.v(0, pcn(x, g - 740.0 * u, b, 400.0 * u, 0.0), 0x2f6b52, MO);
            l.v(0, pcn(x + b * 0.3, g - 326.0 * u, b * 0.4, 14.0 * u, 4.0 * u), 0xe6c79a, O0);
            l.v(
                0,
                gop(&[
                    pcn(x + 50.0 * u, g - 690.0 * u, 190.0 * u, 7.0 * u, 0.0),
                    pcn(x + 50.0 * u, g - 650.0 * u, 130.0 * u, 7.0 * u, 0.0),
                    pcn(x + b - 230.0 * u, g - 430.0 * u, 170.0 * u, 7.0 * u, 0.0),
                ]),
                0xd9ebe0,
                KV,
            );
            l.ban(1, w * -0.04, g + 30.0 * u, 330.0 * u, 170.0 * u, 0xc98a52);
            let x = w * 1.12 - 330.0 * u;
            l.ban(1, x, g + 30.0 * u, 330.0 * u, 170.0 * u, 0xc98a52);
            l.v(1, pcn(x + 50.0 * u, g - 168.0 * u, 110.0 * u, 28.0 * u, 3.0 * u), 0xd8412f, O0);
            l.v(1, pcn(x + 60.0 * u, g - 194.0 * u, 96.0 * u, 26.0 * u, 3.0 * u), 0x3f6fb5, O0);
        }
        "van_phong" => {
            l.phong(0xdbe6ee, 0x8d98a6, 0xffffff);
            l.v(0, pcn(w * 0.06, g - 780.0 * u, w * 0.88, 420.0 * u, 0.0), 0xa9d5ee, O { den: true, ..O0 });
            let mut x = w * 0.08;
            while x < w * 0.88 {
                let b = (60.0 + l.r.so() * 50.0) * u;
                let c = (120.0 + l.r.so() * 220.0) * u;
                l.v(0, pcn(x, g - 364.0 * u - c, b.min(w * 0.94 - x), c, 0.0), 0x8bb4d0, KV);
                x += b + 12.0 * u;
            }
            for i in 0..4 {
                l.v(
                    0,
                    pcn(w * (0.06 + 0.88 * i as f32 / 3.0) - 7.0 * u, g - 780.0 * u, 14.0 * u, 420.0 * u, 0.0),
                    0xffffff,
                    MO,
                );
            }
            l.ban(1, w * -0.06, g + 20.0 * u, 420.0 * u, 230.0 * u, 0xb98a5e);
            let x = w * 0.03;
            l.v(1, pcn(x + 90.0 * u, g - 246.0 * u, 30.0 * u, 36.0 * u, 0.0), 0x2c3440, MO);
            l.v(1, pcn(x, g - 380.0 * u, 210.0 * u, 140.0 * u, 8.0 * u), 0x2c3440, O0);
            l.v(1, pcn(x + 10.0 * u, g - 370.0 * u, 190.0 * u, 112.0 * u, 4.0 * u), 0x7fd0ea, DM);
            l.chau(1, w * 0.92, g + 14.0 * u, 290.0 * u);
        }
        "benh_vien" => {
            l.phong(0xd6efec, 0xb7cfd0, 0xffffff);
            l.dai(0, g - 330.0 * u, 20.0 * u, 0x7fc4bd, KV);
            l.cua_so(w * 0.62, g - 780.0 * u, 270.0 * u, 300.0 * u, 0xaee0f7);
            let x = w * 0.16;
            l.v(0, pcn(x, g - 760.0 * u, 170.0 * u, 170.0 * u, 16.0 * u), 0xffffff, O0);
            l.v(
                0,
                gop(&[
                    pcn(x + 65.0 * u, g - 730.0 * u, 40.0 * u, 110.0 * u, 0.0),
                    pcn(x + 30.0 * u, g - 695.0 * u, 110.0 * u, 40.0 * u, 0.0),
                ]),
                0xe5374c,
                O { gop: true, khong_vien: true, ..O0 },
            );
            let x = w * 0.6;
            l.v(1, pcn(x + 30.0 * u, g - 90.0 * u, 16.0 * u, 90.0 * u, 0.0), 0x8fa3ad, O0);
            l.v(1, pcn(x, g - 180.0 * u, w * 0.6, 90.0 * u, 16.0 * u), 0xffffff, O0);
            l.v(1, pcn(x + 20.0 * u, g - 240.0 * u, 190.0 * u, 70.0 * u, 26.0 * u), 0xeaf6f5, O0);
            l.v(1, pcn(x + 150.0 * u, g - 200.0 * u, w * 0.5, 100.0 * u, 14.0 * u), 0x7fc4dc, O0);
            l.v(1, pcn(w * 0.06, g - 640.0 * u, 12.0 * u, 640.0 * u, 0.0), 0x8fa3ad, O0);
            l.v(1, pcn(w * 0.06 - 26.0 * u, g - 620.0 * u, 64.0 * u, 110.0 * u, 16.0 * u), 0xbfe6f2, O0);
        }
        "phong_lab" => {
            l.phong(0xcfe0ee, 0x93a5b8, 0xffffff);
            for j in 0..2 {
                let y = g - (400.0 + j as f32 * 210.0) * u;
                l.v(0, pcn(w * 0.08, y, w * 0.84, 18.0 * u, 4.0 * u), 0x8ba0b5, O0);
                let mut x = w * 0.1;
                while x < w * 0.86 {
                    let b = (46.0 + l.r.so() * 40.0) * u;
                    let c = (70.0 + l.r.so() * 80.0) * u;
                    let m = *l.r.chon(&[0x7fd0c4, 0xf0a45a, 0xb48be0, 0x8fd07f, 0xe5788c]);
                    l.v(
                        0,
                        pdg(&[
                            (x + b * 0.36, y - c),
                            (x + b * 0.64, y - c),
                            (x + b * 0.64, y - c * 0.6),
                            (x + b, y),
                            (x, y),
                            (x + b * 0.36, y - c * 0.6),
                        ]),
                        0xeaf4fa,
                        MO,
                    );
                    l.v(
                        0,
                        pdg(&[
                            (x + b * 0.82, y - c * 0.27),
                            (x + b * 0.97, y - 4.0 * u),
                            (x + b * 0.03, y - 4.0 * u),
                            (x + b * 0.18, y - c * 0.27),
                        ]),
                        m,
                        KV,
                    );
                    x += b + 30.0 * u;
                }
            }
            l.dai(1, g - 178.0 * u, 178.0 * u, 0x7e93aa, O0);
            l.dai(1, g - 210.0 * u, 34.0 * u, 0xf3f6f9, O0);
        }
        "rung" => {
            l.n.troi(h(0x8fd3c8), h(0xeef8d8), false);
            for i in 0..9 {
                let x = lerp(x0, x1, (i as f32 + l.r.so() * 0.7) / 9.0);
                let s = (520.0 + l.r.so() * 220.0) * u;
                l.cay(0, x, g + 10.0 * u, s, 0x9ccfa0, i % 2 == 1);
            }
            l.doi(1, g + 14.0 * u, 40.0 * u, 5, 0x7cc06f);
            for (x, s, k) in [(0.02, 640.0, false), (0.2, 430.0, true), (0.84, 520.0, false), (1.0, 700.0, true)] {
                l.cay(1, w * x, g + 26.0 * u, s * u, 0x4a9d5b, k);
            }
            l.dat(2, g + 40.0 * u, 0x5fae58, KV);
            l.co(2, g + 48.0 * u, 0x5fae58, 26);
            for i in 0..4 {
                let x = w * (0.12 + i as f32 * 0.26 + l.r.so() * 0.05);
                let y = g + (110.0 + l.r.so() * 80.0) * u;
                l.v(2, pcn(x - 8.0 * u, y - 30.0 * u, 16.0 * u, 34.0 * u, 5.0 * u), 0xfbf3e2, MO);
                l.v(
                    2,
                    But::moi()
                        .m(x - 34.0 * u, y - 26.0 * u)
                        .q(x - 30.0 * u, y - 60.0 * u, x, y - 60.0 * u)
                        .q(x + 30.0 * u, y - 60.0 * u, x + 34.0 * u, y - 26.0 * u)
                        .z()
                        .xong(),
                    0xe5523f,
                    MO,
                );
            }
            l.n.hu(Hu::La);
        }
        "nui" => {
            l.n.troi(h(0x79c0ea), h(0xfbe7cf), false);
            l.n.sang(0.24, 0.17, 72.0, h(0xfff3c4));
            l.nui(0, w * 0.2, g, w * 0.9, 560.0 * u, 0x9fb4d6, true);
            l.nui(0, w * 0.78, g, w, 700.0 * u, 0x8aa3cb, true);
            l.nui(1, w * 0.45, g + 20.0 * u, w * 0.9, 420.0 * u, 0x7391b5, true);
            l.may(w * 0.62, g - 420.0 * u, 120.0 * u, 1, 0xffffff);
            l.doi(1, g + 10.0 * u, 60.0 * u, 5, 0x7fbf77);
            l.doi(2, g + 60.0 * u, 30.0 * u, 4, 0x5fae58);
            l.cay(2, w * 0.06, g + 70.0 * u, 330.0 * u, 0x3f8a5a, true);
            l.cay(2, w * 0.94, g + 80.0 * u, 280.0 * u, 0x3f8a5a, true);
        }
        "bien" => {
            let y = g - 160.0 * u;
            l.n.troi(h(0x4fb8ee), h(0xe2f6fb), false);
            l.n.sang(0.78, 0.16, 84.0, h(0xfff3b8));
            l.may(w * 0.3, hh * 0.13, 130.0 * u, 0, 0xffffff);
            l.may(w * 0.55, hh * 0.24, 90.0 * u, 0, 0xffffff);
            l.dat(0, y, 0x2fa3cf, MO);
            let p: Vec<D> = (0..18)
                .map(|_| {
                    pcn(
                        lerp(x0, x1, l.r.so()),
                        y + (20.0 + l.r.so() * 120.0) * u,
                        (40.0 + l.r.so() * 70.0) * u,
                        6.0 * u,
                        3.0 * u,
                    )
                })
                .collect();
            l.v(0, gop(&p), 0xa5e2f2, KV);
            l.doi(1, g + 6.0 * u, 26.0 * u, 6, 0xf5dca0);
            l.v(
                1,
                pmem(
                    &[
                        (x0, g - 26.0 * u),
                        (w * 0.3, g - 40.0 * u),
                        (w * 0.6, g - 16.0 * u),
                        (x1, g - 36.0 * u),
                        (x1, g - 10.0 * u),
                        (w * 0.6, g + 6.0 * u),
                        (w * 0.3, g - 14.0 * u),
                        (x0, g),
                    ],
                    true,
                ),
                0xffffff,
                KV,
            );
            l.dua(1, w * 0.02, g + 40.0 * u, 640.0 * u);
            l.dua(1, w * 0.9, g + 30.0 * u, 480.0 * u);
            l.v(2, pbau(w * 0.82, g + 170.0 * u, 40.0 * u, 26.0 * u), 0xf0a48a, MO);
        }
        "duoi_nuoc" => {
            l.n.troi(h(0x2fb4d8), h(0x0b4a86), true);
            for i in 0..4 {
                let i = i as f32;
                l.v(
                    0,
                    pdg(&[
                        (w * (0.1 + i * 0.26), -60.0),
                        (w * (0.2 + i * 0.26), -60.0),
                        (w * (0.34 + i * 0.3), hh),
                        (w * (0.02 + i * 0.3), hh),
                    ]),
                    0x8fe3f2,
                    O { khong_vien: true, mo: 0.16, ..O0 },
                );
            }
            l.doi(0, g - 70.0 * u, 170.0 * u, 5, 0x1f7fae);
            l.doi(1, g + 10.0 * u, 50.0 * u, 5, 0xe2cf9a);
            for (x, c, k) in
                [(0.04, 0xe5647a, 300.0f32), (0.14, 0xf0a45a, 200.0), (0.86, 0xb46be0, 260.0), (0.96, 0xe5647a, 340.0)]
            {
                let x = w * x;
                for i in 0..4 {
                    let a = (i as f32 - 1.5) * 0.28;
                    l.v(
                        1,
                        pmem(
                            &[
                                (x - 16.0 * u, g + 30.0 * u),
                                (x + a * k * 0.7 * u - 14.0 * u, g - k * 0.6 * u),
                                (x + a * k * u, g - k * (1.0 - a.abs() * 0.5) * u),
                                (x + a * k * 0.7 * u + 18.0 * u, g - k * 0.55 * u),
                                (x + 16.0 * u, g + 30.0 * u),
                            ],
                            true,
                        ),
                        c,
                        O0,
                    );
                }
            }
            for i in 0..5 {
                let x = w * (0.22 + i as f32 * 0.14);
                l.v(
                    1,
                    pmem(
                        &[
                            (x - 10.0 * u, g + 20.0 * u),
                            (x + 16.0 * u, g - 90.0 * u),
                            (x - 8.0 * u, g - (170.0 + 60.0 * (i % 2) as f32) * u),
                            (x + 26.0 * u, g - 80.0 * u),
                            (x + 10.0 * u, g + 20.0 * u),
                        ],
                        true,
                    ),
                    0x3fae7a,
                    O0,
                );
            }
            l.n.hu(Hu::BongBong);
        }
        "sa_mac" => {
            l.n.troi(h(0xf6b45c), h(0xfdeac2), false);
            l.n.sang(0.7, 0.2, 100.0, h(0xfff4c9));
            l.doi(0, g - 40.0 * u, 160.0 * u, 4, 0xecc07a);
            l.doi(1, g + 10.0 * u, 90.0 * u, 3, 0xe2a95c);
            for (x, k) in [(0.08, 420.0), (0.9, 330.0)] {
                let (x, k) = (w * x, k * u);
                let c = 0x4f9a5b;
                l.v(
                    1,
                    gop(&[
                        pcn(x - k * 0.34, g - k * 0.74, k * 0.13, k * 0.34, k * 0.065),
                        pcn(x - k * 0.34, g - k * 0.5, k * 0.3, k * 0.12, k * 0.06),
                    ]),
                    c,
                    GO,
                );
                l.v(
                    1,
                    gop(&[
                        pcn(x + k * 0.21, g - k * 0.86, k * 0.13, k * 0.36, k * 0.065),
                        pcn(x + k * 0.04, g - k * 0.6, k * 0.3, k * 0.12, k * 0.06),
                    ]),
                    c,
                    GO,
                );
                l.v(1, pcn(x - k * 0.09, g - k, k * 0.18, k + 30.0 * u, k * 0.09), c, KH);
            }
            l.doi(2, g + 70.0 * u, 30.0 * u, 4, 0xf0bf72);
            l.n.hu(Hu::Bui);
        }
        "bang_tuyet" => {
            l.n.troi(h(0x7db9e4), h(0xe9f5fc), false);
            l.nui(0, w * 0.2, g, w * 0.9, 460.0 * u, 0xb4d3ea, true);
            l.nui(0, w * 0.8, g, w * 0.8, 560.0 * u, 0xa3c6e3, true);
            l.v(
                1,
                pdg(&[
                    (x0, g + 20.0 * u),
                    (x0, g - 200.0 * u),
                    (w * 0.1, g - 260.0 * u),
                    (w * 0.22, g - 60.0 * u),
                    (w * 0.3, g + 20.0 * u),
                ]),
                0xcfe8f6,
                KH,
            );
            l.v(
                1,
                pdg(&[
                    (w * 0.74, g + 20.0 * u),
                    (w * 0.84, g - 210.0 * u),
                    (w * 0.95, g - 300.0 * u),
                    (x1, g - 160.0 * u),
                    (x1, g + 20.0 * u),
                ]),
                0xcfe8f6,
                KH,
            );
            l.doi(2, g + 20.0 * u, 40.0 * u, 5, 0xffffff);
            l.n.hu(Hu::Tuyet);
        }
        "dong_que" => {
            l.n.troi(h(0x7fcaf0), h(0xfdf3d2), false);
            l.n.sang(0.22, 0.16, 76.0, h(0xfff3b8));
            l.may(w * 0.7, hh * 0.14, 120.0 * u, 0, 0xffffff);
            l.nui(0, w * 0.3, g - 120.0 * u, w * 0.8, 300.0 * u, 0xa9c9d6, false);
            l.nui(0, w * 0.85, g - 120.0 * u, w * 0.7, 220.0 * u, 0xb9d5da, false);
            l.dai(1, g - 130.0 * u, 140.0 * u, 0xb8d66a, MO);
            for i in 0..4 {
                l.dai(1, g - (104.0 - i as f32 * 32.0) * u, 7.0 * u, 0x8fb84a, KV);
            }
            let x = w * 0.72;
            l.v(1, pcn(x, g - 250.0 * u, 190.0 * u, 130.0 * u, 0.0), 0xf0d9a8, O0);
            l.v(
                1,
                pdg(&[(x - 34.0 * u, g - 240.0 * u), (x + 95.0 * u, g - 350.0 * u), (x + 224.0 * u, g - 240.0 * u)]),
                0xc9713f,
                O0,
            );
            l.v(1, pcn(x + 70.0 * u, g - 196.0 * u, 52.0 * u, 76.0 * u, 0.0), 0x8a5a3a, MO);
            l.dua(1, w * 0.06, g + 10.0 * u, 560.0 * u);
            l.dat(2, g + 8.0 * u, 0x93bf4d, KV);
            l.co(2, g + 16.0 * u, 0x93bf4d, 40);
            for i in 0..4 {
                l.dai(2, g + (90.0 + i as f32 * 90.0) * u, 12.0 * u, 0x7aa63c, KV);
            }
        }
        "duong" => {
            l.n.troi(h(0x7cc7f0), h(0xeaf7fb), false);
            l.may(w * 0.22, hh * 0.14, 120.0 * u, 0, 0xffffff);
            l.may(w * 0.7, hh * 0.2, 90.0 * u, 0, 0xffffff);
            l.doi(0, g - 110.0 * u, 110.0 * u, 5, 0xa8d8a0);
            l.doi(1, g - 40.0 * u, 50.0 * u, 5, 0x79c06c);
            l.cay(1, w * 0.08, g - 20.0 * u, 300.0 * u, 0x4fa35a, false);
            l.cay(1, w * 0.9, g - 20.0 * u, 260.0 * u, 0x4fa35a, false);
            l.dat(2, g + 230.0 * u, 0x79c06c, O0);
            l.dai(2, g, 230.0 * u, 0x5d626d, O0);
            l.dai(2, g - 24.0 * u, 30.0 * u, 0xcfc8ba, O0);
            l.vach(g + 104.0 * u, 14.0, 100.0, 180.0, 0xfbf3d0);
        }
        "vu_tru" => {
            l.n.troi(h(0x0d1036), h(0x3a1f63), true);
            l.n.hu(Hu::Sao);
            let (x, y, r) = (w * 0.17, hh * 0.15, 90.0 * u);
            l.v(0, pvong(x, y, r), 0xe2814f, KH);
            l.v(0, pbauq(x, y, r * 1.7, r * 0.36, -0.25), 0xe9c98a, O { duong: r * 0.13, ..O0 });
            let (x, y, r) = (w * 0.87, hh * 0.3, 60.0 * u);
            l.v(0, pvong(x, y, r), 0x5ab0d6, KH);
            for _ in 0..3 {
                let (a, b, c) = (l.r.so() - 0.5, l.r.so() - 0.5, l.r.so());
                l.vm(0, pvong(x + a * r, y + b * r, r * (0.1 + c * 0.12)), h(0x5ab0d6).toi(0.15), KV);
            }
            l.doi(1, g + 10.0 * u, 40.0 * u, 4, 0x8f86b8);
            for i in 0..6 {
                let (a, b, c, d) = (l.r.so(), l.r.so(), l.r.so(), l.r.so());
                l.v(
                    1,
                    pbau(
                        w * (0.05 + i as f32 * 0.18 + a * 0.06),
                        g + (50.0 + b * 60.0) * u,
                        (34.0 + c * 40.0) * u,
                        (11.0 + d * 8.0) * u,
                    ),
                    0x766da3,
                    MO,
                );
            }
            l.dat(2, g + 170.0 * u, 0x7a70a8, KV);
        }
        "trong_nguoi" => {
            l.n.troi(h(0x7d1f3f), h(0xd65a5f), true);
            for i in 0..5 {
                let y = hh * (0.1 + i as f32 * 0.2);
                let a = (60.0 + l.r.so() * 50.0) * u;
                l.v(
                    0,
                    pmem(
                        &[
                            (x0, y),
                            (w * 0.3, y + a),
                            (w * 0.7, y - a),
                            (x1, y + a * 0.4),
                            (x1, y + a * 0.4 + 60.0 * u),
                            (w * 0.7, y - a + 70.0 * u),
                            (w * 0.3, y + a + 64.0 * u),
                            (x0, y + 60.0 * u),
                        ],
                        true,
                    ),
                    if i % 2 == 1 { 0xa8324c } else { 0xc2475a },
                    MO,
                );
            }
            for _ in 0..8 {
                let (x, y, s) = (w * l.r.so(), hh * (0.08 + l.r.so() * 0.8), (40.0 + l.r.so() * 30.0) * u);
                l.v(1, pbau(x, y, s, s * 0.72), 0xe8606a, KH);
                l.v(1, pbau(x, y, s * 0.45, s * 0.3), 0xb83a4c, KV);
            }
            l.doi(2, g + 50.0 * u, 40.0 * u, 5, 0x8f2743);
            l.n.hu(Hu::BongBong);
        }
        "hang_dong" => {
            l.n.troi(h(0x2c2440), h(0x5b4a63), true);
            l.v(0, pbau(w * 0.5, g - 300.0 * u, w * 0.4, 420.0 * u), 0x8a7390, KV);
            for (y, d, n, c) in [(hh * 0.1, 1.0f32, 13, 0x4a3b55), (g + 30.0 * u, -0.5, 11, 0x544562)] {
                let bien = if d > 0.0 { -60.0 } else { hh * 1.25 };
                let mut q = vec![(x0, bien)];
                for i in 0..=n {
                    let k = if i % 2 == 1 { 60.0 + l.r.so() * 190.0 } else { l.r.so() * 40.0 };
                    q.push((lerp(x0, x1, i as f32 / n as f32), y + d * k * u));
                }
                q.push((x1, bien));
                l.v(1, pdg(&q), c, KH);
            }
            l.dat(2, g + 20.0 * u, 0x3d3049, O0);
            for (x, c) in [(0.1, 0x6fe0d0), (0.84, 0xb98bf0), (0.95, 0x6fc0f0)] {
                let x = w * x;
                l.v(
                    2,
                    pdg(&[
                        (x - 26.0 * u, g + 34.0 * u),
                        (x - 8.0 * u, g - 90.0 * u),
                        (x + 14.0 * u, g - 130.0 * u),
                        (x + 30.0 * u, g + 34.0 * u),
                    ]),
                    c,
                    O { khoi: true, den: true, ..O0 },
                );
            }
            l.n.hu(Hu::Bui);
        }
        "san_khau" => {
            l.n.troi(h(0x3b1023), h(0x7d2138), true);
            for i in 0..11 {
                let x = lerp(x0, x1, i as f32 / 11.0);
                l.v(0, pcn(x, -60.0, rg / 22.0, g + 60.0, 0.0), if i % 2 == 1 { 0xa42a42 } else { 0x8c2239 }, KV);
            }
            l.v(
                0,
                pdg(&[(w * 0.38, -60.0), (w * 0.62, -60.0), (w * 0.92, g + 60.0 * u), (w * 0.08, g + 60.0 * u)]),
                0xffe9b0,
                O { khong_vien: true, mo: 0.25, ..O0 },
            );
            for d in [false, true] {
                let (x, k) = if d { (x1, -1.0) } else { (x0, 1.0) };
                l.v(
                    1,
                    pmem(
                        &[
                            (x, -60.0),
                            (x + k * w * 0.3, -60.0),
                            (x + k * w * 0.24, hh * 0.3),
                            (x + k * w * 0.15, hh * 0.5),
                            (x + k * w * 0.2, g + 30.0 * u),
                            (x, g + 30.0 * u),
                        ],
                        true,
                    ),
                    0xc8344d,
                    KH,
                );
            }
            let mut q = But::moi().m(x0, -60.0).l(x1, -60.0).l(x1, 90.0 * u);
            for i in (0..8).rev() {
                let (a, b) = (lerp(x0, x1, (i + 1) as f32 / 8.0), lerp(x0, x1, i as f32 / 8.0));
                q = q.q((a + b) / 2.0, 190.0 * u, b, 90.0 * u);
            }
            l.v(1, q.z().xong(), 0xd8415a, O0);
            l.dat(2, g + 20.0 * u, 0xb9763f, O0);
            l.dai(2, g + 20.0 * u, 26.0 * u, 0x8a5330, O0);
            for i in 0..8 {
                l.dai(2, g + (100.0 + i as f32 * 70.0) * u, 5.0 * u, 0x9a602f, KV);
            }
        }
        "cho" => {
            l.n.troi(h(0x8accee), h(0xfdf0d0), false);
            l.may(w * 0.5, hh * 0.1, 120.0 * u, 0, 0xffffff);
            let mut x = x0;
            while x < x1 {
                let b = (150.0 + l.r.so() * 90.0) * u;
                let c = (380.0 + l.r.so() * 220.0) * u;
                let m = *l.r.chon(&[0xe9cfa6, 0xd9b48e, 0xc9d3c0]);
                l.nha(0, x, g, b, c, m, None, 0xf7ecd2);
                x += b;
            }
            for (x, b, c) in [
                (w * -0.08, (w * 0.4).min(520.0 * u), 0xd8412f),
                (w * 1.12 - (w * 0.42).min(520.0 * u), (w * 0.42).min(520.0 * u), 0x2f8d6b),
            ] {
                let y = g + 14.0 * u;
                l.v(1, pcn(x + 12.0 * u, y - 460.0 * u, 12.0 * u, 460.0 * u, 0.0), 0x7d5a3f, O0);
                l.v(1, pcn(x + b - 24.0 * u, y - 460.0 * u, 12.0 * u, 460.0 * u, 0.0), 0x7d5a3f, O0);
                let n = (b / (46.0 * u)) as i32;
                for i in 0..n {
                    l.v(
                        1,
                        pbau(x + (28.0 + i as f32 * 46.0) * u, y - 190.0 * u, 24.0 * u, 22.0 * u),
                        [0xe5523f, 0xf0a43a, 0x7ab648, 0xf5d04a][(i % 4) as usize],
                        MO,
                    );
                }
                l.v(1, pcn(x, y - 180.0 * u, b, 180.0 * u, 6.0 * u), 0xb67c4d, KH);
                for i in 0..6 {
                    let k = (b + 40.0 * u) / 6.0;
                    let a = x - 20.0 * u + k * i as f32;
                    l.v(
                        1,
                        But::moi()
                            .m(a, y - 540.0 * u)
                            .l(a + k, y - 540.0 * u)
                            .l(a + k, y - 440.0 * u)
                            .cung(a + k / 2.0, y - 440.0 * u, k / 2.0, k / 2.0, 0.0, PI, 0.0)
                            .z()
                            .xong(),
                        if i % 2 == 1 { 0xfdf6e6 } else { c },
                        MO,
                    );
                }
            }
            l.dat(2, g + 12.0 * u, 0xcdb48d, MO);
        }
        "nha_may" => {
            l.n.troi(h(0x9fb2bd), h(0xe8d9bf), false);
            for (x, c) in [(0.12, 620.0), (0.24, 520.0), (0.82, 680.0)] {
                let x = w * x;
                l.v(
                    0,
                    pdg(&[(x - 40.0 * u, g), (x - 28.0 * u, g - c * u), (x + 28.0 * u, g - c * u), (x + 40.0 * u, g)]),
                    0xb2716a,
                    KH,
                );
                l.v(0, pcn(x - 30.0 * u, g - c * u + 40.0 * u, 60.0 * u, 26.0 * u, 0.0), 0xf4ece0, MO);
                l.may(x + 60.0 * u, g - (c + 90.0) * u, 90.0 * u, 0, 0xcfd6d9);
            }
            let b = 230.0 * u;
            let n = (rg / b) as i32 + 1;
            for i in 0..n {
                let x = x0 + i as f32 * b;
                l.v(
                    1,
                    pdg(&[(x, g), (x, g - 330.0 * u), (x + b, g - 230.0 * u), (x + b, g)]),
                    if i % 2 == 1 { 0x7d8f9d } else { 0x8b9dab },
                    KH,
                );
                l.v(1, pcn(x + 70.0 * u, g - 170.0 * u, 90.0 * u, 70.0 * u, 4.0 * u), 0xf5d98a, DM);
            }
            l.dat(2, g, 0x8f8a83, O0);
            l.dai(2, g, 16.0 * u, 0xf0c23a, KV);
            l.n.hu(Hu::Khoi);
        }
        "co_dai" => {
            l.n.troi(h(0xf2a65e), h(0xfde9bf), false);
            l.n.sang(0.74, 0.2, 90.0, h(0xfff3c4));
            for (x, b, c, m) in [(w * 0.24, w * 0.62, 400.0 * u, 0xe2b36c), (w * 0.72, w * 0.86, 560.0 * u, 0xdba65c)] {
                l.v(0, pdg(&[(x - b / 2.0, g + 10.0 * u), (x, g - c), (x + b / 2.0, g + 10.0 * u)]), m, O0);
                l.vm(
                    0,
                    pdg(&[(x, g - c), (x + b / 2.0, g + 10.0 * u), (x + b * 0.12, g + 10.0 * u)]),
                    h(m).toi(0.16),
                    KV,
                );
            }
            l.doi(1, g + 14.0 * u, 40.0 * u, 5, 0xe9bd76);
            for x in [0.03, 0.16] {
                let x = w * x;
                l.v(1, pcn(x, g - 330.0 * u, 70.0 * u, 350.0 * u, 0.0), 0xefd6a4, KH);
                l.v(1, pcn(x - 14.0 * u, g - 360.0 * u, 98.0 * u, 34.0 * u, 4.0 * u), 0xf6e3ba, O0);
                l.v(1, pcn(x - 14.0 * u, g + 6.0 * u, 98.0 * u, 26.0 * u, 4.0 * u), 0xf6e3ba, O0);
            }
            l.doi(2, g + 70.0 * u, 26.0 * u, 4, 0xf1cc8b);
            l.n.hu(Hu::Bui);
        }
        "nui_lua" => {
            l.n.troi(h(0x3a1a2c), h(0xb8442f), true);
            let x = w * 0.55;
            l.may(x - 60.0 * u, g - 720.0 * u, 170.0 * u, 0, 0x6b4a56);
            l.may(x + 130.0 * u, g - 860.0 * u, 210.0 * u, 0, 0x7d5862);
            l.v(
                0,
                pdg(&[
                    (x - w * 0.62, g + 10.0 * u),
                    (x - 110.0 * u, g - 560.0 * u),
                    (x + 110.0 * u, g - 560.0 * u),
                    (x + w * 0.62, g + 10.0 * u),
                ]),
                0x4c3340,
                KH,
            );
            l.v(
                0,
                pmem(
                    &[
                        (x - 100.0 * u, g - 560.0 * u),
                        (x + 100.0 * u, g - 560.0 * u),
                        (x + 70.0 * u, g - 420.0 * u),
                        (x + 110.0 * u, g - 250.0 * u),
                        (x + 30.0 * u, g - 330.0 * u),
                        (x - 10.0 * u, g - 130.0 * u),
                        (x - 50.0 * u, g - 390.0 * u),
                    ],
                    true,
                ),
                0xff8a2b,
                O { den: true, ..O0 },
            );
            l.doi(1, g + 10.0 * u, 60.0 * u, 6, 0x38242f);
            l.dat(2, g + 40.0 * u, 0x2c1c26, O0);
            for i in 0..5 {
                let (a, b) = (l.r.so(), l.r.so());
                l.v(
                    2,
                    pbau(w * (0.08 + i as f32 * 0.22), g + (110.0 + a * 90.0) * u, (60.0 + b * 60.0) * u, 13.0 * u),
                    0xff7a2b,
                    DM,
                );
            }
            l.n.hu(Hu::TanLua);
        }
        "mua" => {
            l.n.troi(h(0x5d7690), h(0xa9bccb), true);
            for i in 0..5 {
                l.may(w * (0.05 + i as f32 * 0.24), hh * (0.07 + (i % 2) as f32 * 0.05), 190.0 * u, 0, 0x8297aa);
            }
            let mut x = x0;
            while x < x1 {
                let b = (110.0 + l.r.so() * 110.0) * u;
                let c = (220.0 + l.r.so() * 330.0) * u;
                let m = *l.r.chon(&[0x7f96ab, 0x74899e, 0x8ba1b4]);
                l.nha(0, x, g, b, c, m, None, 0xf6e2a0);
                x += b + 6.0 * u;
            }
            l.dat(1, g, 0x5f7081, O0);
            for i in 0..6 {
                let (a, b) = (l.r.so(), l.r.so());
                l.v(
                    1,
                    pbau(w * (0.04 + i as f32 * 0.19), g + (90.0 + a * 120.0) * u, (70.0 + b * 60.0) * u, 13.0 * u),
                    0x8fb0c6,
                    MO,
                );
            }
            l.n.hu(Hu::Mua);
        }
        "the_thao" => {
            l.n.troi(h(0x7cc7f0), h(0xe6f6fb), false);
            l.dai(0, g - 400.0 * u, 320.0 * u, 0x8fa3bf, O0);
            let n = (rg / (7.6 * u)) as usize;
            let mut p: [Vec<D>; 3] = Default::default();
            for i in 0..n.min(420) {
                let (a, b) = (l.r.so(), l.r.so());
                p[i % 3].push(pvong(lerp(x0, x1, a), g - (120.0 + b * 260.0) * u, 13.0 * u));
            }
            for (i, c) in [0xf4d6b8, 0xe5785f, 0xf5d04a].iter().enumerate() {
                l.v(0, gop(&p[i]), *c, KV);
            }
            l.dai(0, g - 96.0 * u, 60.0 * u, 0x2f63c9, MO);
            let n = (rg / (170.0 * u)) as i32 + 1;
            for i in 0..n {
                let c = hh * 1.25 - g;
                l.v(
                    1,
                    pcn(x0 + i as f32 * 170.0 * u, g - 36.0 * u, 170.0 * u, c, 0.0),
                    if i % 2 == 1 { 0x5fb457 } else { 0x6fc265 },
                    KV,
                );
            }
            l.dai(1, g + 60.0 * u, 10.0 * u, 0xffffff, KV);
        }
        "tron" => {
            l.n.troi(h(0xf7cf57), h(0xf2b632), false);
            l.n.hu(Hu::Tia);
        }
        _ => {
            l.n.troi(h(0x58b4ee), h(0xd9f1fb), false);
            l.n.sang(0.78, 0.16, 80.0, h(0xfff6c9));
            for i in 0..5 {
                let (a, b, c) = (l.r.so(), l.r.so(), l.r.so());
                l.may(
                    w * (0.1 + i as f32 * 0.22 + a * 0.06),
                    hh * (0.12 + (i % 3) as f32 * 0.13 + b * 0.05),
                    (110.0 + c * 90.0) * u,
                    0,
                    0xffffff,
                );
            }
            l.doi(1, g + 20.0 * u, 90.0 * u, 5, 0x8fd07f);
            l.doi(2, g + 70.0 * u, 40.0 * u, 4, 0x6fbf63);
        }
    }
}
