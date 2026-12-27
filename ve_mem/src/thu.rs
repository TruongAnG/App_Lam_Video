use super::*;
use epaint::{pos2, textures::TextureOptions, WHITE_UV};

const DEN: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
const NEN: TextureId = TextureId::Managed(0);

/// Số ngẫu nhiên lặp lại được.
struct Xx(u64);

impl Xx {
    fn n(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) as u32) % n
    }
    fn f(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.n(1 << 20) as f32 / (1 << 20) as f32
    }
    fn mau(&mut self) -> Color32 {
        let a = [255, 255, 128, 40][self.n(4) as usize];
        Color32::from_rgba_unmultiplied(self.n(256) as u8, self.n(256) as u8, self.n(256) as u8, a)
    }
}

fn bo(luong: usize) -> VeMem {
    let mut v = VeMem::moi(luong);
    // điểm góc trên trái luôn trắng, như bảng chữ của egui; phần còn lại là độ đậm nhạt
    let a = ColorImage::new(
        [16, 16],
        (0..256).map(|i| if i == 0 { Color32::WHITE } else { Color32::from_white_alpha(i as u8) }).collect(),
    );
    v.nap(NEN, &ImageDelta::full(a, TextureOptions::LINEAR));
    v
}

fn luoi(khung: [f32; 4], m: Mesh) -> ClippedPrimitive {
    let [a, b, c, d] = khung;
    ClippedPrimitive {
        clip_rect: Rect::from_min_max(pos2(a, b), pos2(c, d)),
        primitive: Primitive::Mesh(m),
    }
}

fn hinh(m: Mesh) -> ClippedPrimitive {
    luoi([0.0, 0.0, 1e4, 1e4], m)
}

fn o(a: f32, b: f32, c: f32, d: f32) -> Rect {
    Rect::from_min_max(pos2(a, b), pos2(c, d))
}

fn ve(v: &VeMem, co: (usize, usize), ppp: f32, cac: &[ClippedPrimitive]) -> Man {
    let mut m = Man::default();
    v.ve(&mut m, co, ppp, DEN, cac);
    m
}

#[test]
fn pha_mau_dung_tung_so() {
    for d in (0..=255u32).step_by(5) {
        for a in 0..=255u32 {
            for s in [0, a / 2, a] {
                let nay = phu(d * 0x0101_0101, a << 24 | s * 0x01_0101);
                let dung = s + ((d * (255 - a)) as f64 / 255.0).round() as u32;
                assert_eq!(nay & 255, dung.min(255), "nền {d}, màu {s}, độ đậm {a}");
                assert_eq!(nay >> 8 & 255, dung.min(255));
                assert_eq!(nay >> 16 & 255, dung.min(255));
            }
            assert_eq!(nhan(a << 24 | d, d << 24 | a) & 255, (a * d + 127) / 255);
            assert_eq!(nhan_deu(d * 0x0101_0101, a), (a * d + 127) / 255 * 0x0101_0101);
        }
    }
    // màu chỉ cộng thêm sáng thì dừng ở 255, không tràn sang số bên cạnh
    assert_eq!(phu(0xff80_c0ff, 0x0090_5001), 0xffff_ffff);
    assert_eq!(tron_hai(0xff00_10ff, 0x0010_ff00, 0), 0xff00_10ff);
    assert_eq!(tron_hai(0xff00_10ff, 0x0010_ff00, 256), 0x0010_ff00);
}

#[test]
fn canh_chung_khong_ho_khong_de() {
    // chia một hình nhiều cạnh thành tam giác quanh một điểm: mỗi điểm ảnh chỉ được phủ đúng một lần
    let v = bo(1);
    let mut x = Xx(7);
    for _ in 0..60 {
        let (cx, cy) = (x.f(20.0, 44.0), x.f(20.0, 44.0));
        let n = 3 + x.n(9);
        let mut m = Mesh::default();
        let c = Color32::from_rgba_premultiplied(100, 100, 100, 128);
        m.colored_vertex(pos2(cx, cy), c);
        for i in 0..n {
            let g = i as f32 / n as f32 * std::f32::consts::TAU;
            let r = x.f(6.0, 20.0);
            m.colored_vertex(pos2(cx + r * g.cos(), cy + r * g.sin()), c);
        }
        for i in 0..n {
            m.add_triangle(0, 1 + i, 1 + (i + 1) % n);
        }
        let r = ve(&v, (64, 64), 1.0, &[hinh(m)]);
        let phu = r.diem().iter().filter(|&&p| p == 0xff64_6464).count();
        let trong = r.diem().iter().filter(|&&p| p == 0xff00_0000).count();
        assert_eq!(phu + trong, 64 * 64, "có điểm bị phủ hai lần");
        assert!(phu > 40);
    }
}

#[test]
fn chu_va_anh_mot_doi_mot() {
    let mut v = bo(1);
    let mut m = Mesh::default();
    // 8×8 điểm của bảng chữ, từ ô (4, 4), đặt ở (10, 20)
    m.add_rect_with_uv(o(10.0, 20.0, 18.0, 28.0), o(0.25, 0.25, 0.75, 0.75), Color32::WHITE);
    let r = ve(&v, (64, 64), 1.0, &[hinh(m)]);
    for y in 0..64 {
        for x in 0..64 {
            let trong = (10..18).contains(&x) && (20..28).contains(&y);
            let dung = if trong { (y - 20 + 4) * 16 + x - 10 + 4 } else { 0 };
            assert_eq!(r.diem()[y * 64 + x], 0xff00_0000 | dung as u32 * 0x01_0101, "{x} {y}");
        }
    }
    // ảnh màu kín, cũng một đối một
    let a = ColorImage::new([5, 3], (0..15).map(|i| Color32::from_rgb(i * 3, i * 5, i * 7)).collect());
    v.nap(TextureId::User(1), &ImageDelta::full(a, TextureOptions::LINEAR));
    let mut m = Mesh::with_texture(TextureId::User(1));
    m.add_rect_with_uv(o(1.0, 2.0, 6.0, 5.0), o(0.0, 0.0, 1.0, 1.0), Color32::WHITE);
    let r = ve(&v, (16, 8), 1.0, &[hinh(m)]).anh();
    for i in 0..15u8 {
        let p = r.pixels()[(2 + usize::from(i) / 5) * 16 + 1 + usize::from(i) % 5];
        assert_eq!(p, Color32::from_rgb(i * 3, i * 5, i * 7));
    }
}

#[test]
fn o_vuong_va_hai_tam_giac_ra_mot_hinh() {
    // cùng một ô phủ ảnh có co giãn: đường tắt cho ô vuông phải giống đường chung cho tam giác
    let mut v = bo(1);
    let mut x = Xx(3);
    let a = ColorImage::new([40, 30], (0..1200).map(|_| x.mau()).collect());
    for (loai, chech) in [(TextureOptions::LINEAR, 3), (TextureOptions::NEAREST, 0)] {
        v.nap(TextureId::User(1), &ImageDelta::full(a.clone(), loai));
        for _ in 0..40 {
            let (l, t) = (x.f(0.0, 30.0), x.f(0.0, 30.0));
            let r = o(l, t, l + x.f(4.0, 90.0), t + x.f(4.0, 90.0));
            let c = x.mau();
            let mut mot = Mesh::with_texture(TextureId::User(1));
            mot.add_rect_with_uv(r, o(0.1, 0.2, 0.9, 0.7), c);
            let mut hai = mot.clone();
            hai.indices = vec![0, 1, 2, 3, 2, 1];
            let (p, q) = (ve(&v, (120, 120), 1.0, &[hinh(mot)]), ve(&v, (120, 120), 1.0, &[hinh(hai)]));
            let mut khac = 0;
            for (a, b) in p.diem().iter().zip(q.diem()) {
                for (a, b) in a.to_be_bytes().into_iter().zip(b.to_be_bytes()) {
                    khac += usize::from(a.abs_diff(b) > chech);
                }
            }
            // lấy điểm gần nhất thì đúng ngay ranh giới có thể lệch một điểm
            assert!(khac <= if chech == 0 { 400 } else { 0 }, "lệch {khac} số");
        }
    }
}

/// Một giao diện bịa: nhiều phần, có hình, chữ, ảnh, khung cắt.
fn bia(x: &mut Xx) -> Vec<ClippedPrimitive> {
    (0..4 + x.n(6))
        .map(|_| {
            let mut m = Mesh::with_texture(if x.n(3) == 0 { TextureId::User(1) } else { NEN });
            for _ in 0..x.n(12) {
                let (l, t) = (x.f(-10.0, 180.0), x.f(-10.0, 120.0));
                let r = o(l, t, l + x.f(1.0, 60.0), t + x.f(1.0, 40.0));
                match x.n(3) {
                    0 => m.add_rect_with_uv(r, [WHITE_UV, WHITE_UV].into(), x.mau()),
                    1 => m.add_rect_with_uv(r, o(0.1, 0.1, 0.8, 0.9), x.mau()),
                    _ => {
                        let i = m.vertices.len() as u32;
                        for p in [r.left_top(), r.right_center(), r.center_bottom()] {
                            m.vertices.push(Vertex { pos: p, uv: pos2(x.f(0.0, 1.0), x.f(0.0, 1.0)), color: x.mau() });
                        }
                        m.add_triangle(i, i + 1, i + 2);
                    }
                }
            }
            luoi([x.f(0.0, 60.0), x.f(0.0, 60.0), x.f(60.0, 220.0), x.f(60.0, 160.0)], m)
        })
        .collect()
}

#[test]
fn chi_ve_lai_cho_doi_ma_hinh_van_dung() {
    let co = (300, 200);
    for luong in [1, 4] {
        let mut v = bo(luong);
        let mut x = Xx(11);
        let anh = |x: &mut Xx| ColorImage::new([20, 20], (0..400).map(|_| x.mau()).collect());
        v.nap(TextureId::User(1), &ImageDelta::full(anh(&mut x), TextureOptions::LINEAR));
        let mut man = Man::default();
        let mut cac = bia(&mut x);
        let mut it = 0;
        for lan in 0..300 {
            match x.n(6) {
                0 => cac = bia(&mut x),
                1 => {
                    let i = x.n(cac.len() as u32) as usize;
                    cac.remove(i);
                    cac.push(bia(&mut x).remove(0));
                }
                2 => v.nap(TextureId::User(1), &ImageDelta::full(anh(&mut x), TextureOptions::LINEAR)),
                3 => v.nap(
                    NEN,
                    &ImageDelta::partial([3, 5], ColorImage::filled([4, 4], x.mau()), TextureOptions::LINEAR),
                ),
                _ => {
                    let i = x.n(cac.len() as u32) as usize;
                    cac[i] = bia(&mut x).remove(0);
                }
            }
            let truoc = man.diem().to_vec();
            let doi = v.ve(&mut man, co, 1.25, [0.1, 0.2, 0.3, 1.0], &cac);
            let mut moi = Man::default();
            v.ve(&mut moi, co, 1.25, [0.1, 0.2, 0.3, 1.0], &cac);
            assert!(man.diem() == moi.diem(), "lần {lan}: vẽ lại một phần khác vẽ lại hết");
            // điểm nào đổi cũng phải nằm trong những ô đã báo
            if lan > 0 {
                for (i, (a, b)) in truoc.iter().zip(man.diem()).enumerate() {
                    let (px, py) = ((i % co.0) as i32, (i / co.0) as i32);
                    let trong = doi.iter().any(|o| (o.x0..o.x1).contains(&px) && (o.y0..o.y1).contains(&py));
                    assert!(a == b || trong, "lần {lan}: ({px}, {py}) đổi mà không báo");
                }
                let dt: i64 = doi.iter().map(|o| o.dien_tich()).sum();
                it += usize::from(dt < 300 * 200 / 2);
            }
            assert!(v.ve(&mut man, co, 1.25, [0.1, 0.2, 0.3, 1.0], &cac).is_empty(), "không đổi gì thì không vẽ");
        }
        assert!(it > 60, "gần như lần nào cũng vẽ lại hết: {it}");
    }
}

#[test]
fn chiu_duoc_hinh_hong() {
    let v = bo(2);
    let mut m = Mesh::default();
    for p in [f32::NAN, f32::INFINITY, -1e30, 1e30, 0.0, 5.0] {
        for q in [f32::NAN, f32::NEG_INFINITY, 1e30, 3.0, 3.0] {
            m.vertices.push(Vertex { pos: pos2(p, q), uv: pos2(q, p), color: Color32::from_rgb(9, 99, 200) });
        }
    }
    let n = m.vertices.len() as u32;
    for i in 0..n {
        for j in 0..n {
            m.add_triangle(i, j, (i * 7 + j * 3) % n);
        }
    }
    for (co, ppp) in [((0, 0), 1.0), ((1, 1), 1.0), ((50, 40), 1.5)] {
        ve(&v, co, ppp, &[hinh(m.clone()), luoi([9.0, 9.0, 2.0, 2.0], m.clone())]);
    }
    // tấm ảnh chưa giao thì bỏ qua
    ve(&v, (20, 20), 1.0, &[hinh(Mesh::with_texture(TextureId::User(99)))]);
}
