//! Nhịp chuyển động và số ngẫu nhiên lặp lại được (cùng hạt giống thì cùng kết quả).
//! Các đường nhịp lấy từ bộ vẽ stick-figure (claude-animation-skills, MIT).
pub const TAU: f32 = std::f32::consts::TAU;
pub const PI: f32 = std::f32::consts::PI;
pub fn kep(v: f32) -> f32 {
    v.clamp(0.0, 1.0)
}
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
/// Phần đã đi được từ a tới b, kẹp 0..1
pub fn inv(a: f32, b: f32, v: f32) -> f32 {
    if (b - a).abs() < 1e-6 {
        if v >= b {
            1.0
        } else {
            0.0
        }
    } else {
        kep((v - a) / (b - a))
    }
}
pub fn em(t: f32) -> f32 {
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}
pub fn ra(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}
pub fn vao(t: f32) -> f32 {
    t * t * t
}
pub fn bat(t: f32) -> f32 {
    let c = 1.9;
    let x = t - 1.0;
    1.0 + (c + 1.0) * x * x * x + c * x * x
}
pub fn chun(t: f32) -> f32 {
    if t <= 0.0 {
        0.0
    } else if t >= 1.0 {
        1.0
    } else {
        2f32.powf(-10.0 * t) * ((t * 10.0 - 0.75) * TAU / 3.0).sin() + 1.0
    }
}
pub fn nay(t: f32) -> f32 {
    let (n, d) = (7.5625, 2.75);
    if t < 1.0 / d {
        n * t * t
    } else if t < 2.0 / d {
        let t = t - 1.5 / d;
        n * t * t + 0.75
    } else if t < 2.5 / d {
        let t = t - 2.25 / d;
        n * t * t + 0.9375
    } else {
        let t = t - 2.625 / d;
        n * t * t + 0.984375
    }
}
pub fn bam(i: i32, s: i32) -> f32 {
    let mut h = i.wrapping_mul(374761393) ^ s.wrapping_mul(1442695041);
    h = (h ^ ((h as u32) >> 13) as i32).wrapping_mul(1274126177);
    h ^= ((h as u32) >> 16) as i32;
    h as u32 as f32 / 4294967296.0
}
pub fn bam_chu(s: &str) -> u32 {
    s.chars().fold(7u32, |h, c| h.wrapping_mul(31).wrapping_add(c as u32))
}
#[derive(Clone)]
pub struct Hat(u32);
impl Hat {
    pub fn moi(s: u32) -> Hat {
        let mut h = Hat(if s == 0 { 1 } else { s.wrapping_mul(2654435761) | 1 });
        h.so();
        h.so();
        h
    }
    pub fn so(&mut self) -> f32 {
        let mut s = self.0;
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        self.0 = s;
        (s >> 8) as f32 / 16777216.0
    }
    pub fn khoang(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.so()
    }
    pub fn chon<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        &v[((self.so() * v.len() as f32) as usize).min(v.len() - 1)]
    }
}
