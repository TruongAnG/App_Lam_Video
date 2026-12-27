//! Cho cửa sổ vừa với màn hình. Máy xách tay nhỏ, hay máy để chữ to, thì app tự thu gọn thay vì tràn xuống dưới thanh tác vụ.
use eframe::egui::{Pos2, Rect, Vec2, pos2, vec2};

/// Nhỏ hơn cỡ này thì giao diện bị chật
pub const IT_NHAT: Vec2 = vec2(980.0, 620.0);
/// Cỡ của lần mở đầu tiên
const MUON: Vec2 = vec2(1440.0, 900.0);
/// Viền và thanh tên mà Windows vẽ quanh cửa sổ
const VIEN: Vec2 = vec2(16.0, 39.0);
const THANH_TEN: f32 = 31.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cho {
    /// thu nhỏ cả giao diện bấy nhiêu lần
    pub phong: f32,
    pub co: Vec2,
    pub it_nhat: Vec2,
    pub goc: Option<Pos2>,
    pub mo_to: bool,
}
fn giua(lam: Rect, co: Vec2) -> Pos2 {
    let du = (lam.size() - co - VIEN).max(Vec2::ZERO) / 2.0;
    lam.min + du
}
/// Cửa sổ chính. `lam` là phần màn hình dùng được, đã trừ thanh tác vụ. `cu` là cỡ của lần mở trước.
pub fn chinh(lam: Option<Rect>, cu: Option<(Vec2, bool)>) -> Cho {
    let (muon, to) = cu.unwrap_or((MUON, false));
    let Some(lam) = lam else {
        return Cho { phong: 1.0, co: muon.max(IT_NHAT), it_nhat: IT_NHAT, goc: None, mo_to: to };
    };
    // mở to hết cỡ thì chỉ mất thanh tên
    let phong = (lam.width() / IT_NHAT.x).min((lam.height() - THANH_TEN) / IT_NHAT.y).clamp(0.6, 1.0);
    let it_nhat = IT_NHAT * phong;
    let co = muon.min(lam.size() - VIEN).max(it_nhat);
    let chat = cu.is_none() && co != muon;
    Cho { phong, co, it_nhat, goc: Some(giua(lam, co)), mo_to: to || chat }
}
/// Cửa sổ của bộ cài và phần gỡ app: cỡ cố định, màn hình thấp quá thì thu nhỏ
pub fn nho(lam: Option<Rect>, co: Vec2) -> Cho {
    let Some(lam) = lam else { return Cho { phong: 1.0, co, it_nhat: co, goc: None, mo_to: false } };
    let cho = lam.size() - VIEN;
    let phong = (cho.x / co.x).min(cho.y / co.y).clamp(0.6, 1.0);
    let co = co * phong;
    Cho { phong, co, it_nhat: co, goc: Some(giua(lam, co)), mo_to: false }
}
/// Đọc cỡ đã nhớ, dạng «rộng,cao,mở to»
pub fn doc(t: &str) -> Option<(Vec2, bool)> {
    let v: Vec<f32> = t.split(',').filter_map(|x| x.parse().ok()).filter(|x: &f32| x.is_finite()).collect();
    let [w, h, to] = v[..] else { return None };
    (w >= 300.0 && h >= 300.0).then_some((vec2(w, h), to > 0.0))
}
pub fn viet(co: Vec2, mo_to: bool) -> String {
    format!("{:.0},{:.0},{}", co.x, co.y, mo_to as u8)
}
pub fn khung(k: [f32; 4]) -> Rect {
    Rect::from_min_size(pos2(k[0], k[1]), vec2(k[2], k[3]))
}

#[cfg(test)]
mod thu {
    use super::*;
    fn may(w: f32, h: f32) -> Option<Rect> {
        Some(khung([0.0, 0.0, w, h]))
    }
    /// Cửa sổ và thanh tên nằm gọn trong phần màn hình dùng được
    fn gon(c: Cho, w: f32, h: f32) {
        let g = c.goc.unwrap();
        assert!(g.x >= 0.0 && g.y >= 0.0, "{c:?}");
        assert!(g.x + c.co.x + VIEN.x <= w + 0.5 && g.y + c.co.y + VIEN.y <= h + 0.5, "{c:?}");
    }
    #[test]
    fn man_hinh_thuong() {
        let c = chinh(may(1920.0, 1032.0), None);
        assert_eq!((c.phong, c.co, c.mo_to), (1.0, MUON, false));
        gon(c, 1920.0, 1032.0);
    }
    #[test]
    fn may_xach_tay() {
        // 1920x1080 phóng 125%, 1366x768 để nguyên: mở to hết cỡ, chữ giữ nguyên
        for (w, h) in [(1536.0, 816.0), (1366.0, 728.0)] {
            let c = chinh(may(w, h), None);
            assert_eq!((c.phong, c.mo_to), (1.0, true), "{w}x{h}");
            gon(c, w, h);
        }
    }
    #[test]
    fn man_nho_chu_to() {
        // 1366x768 phóng 125%: thu giao diện lại cho đủ chỗ
        let c = chinh(may(1093.0, 566.0), None);
        assert!(c.phong < 0.9 && c.phong > 0.8 && c.mo_to, "{c:?}");
        let trong = vec2(1093.0, 566.0 - THANH_TEN) / c.phong;
        assert!(trong.x >= IT_NHAT.x - 0.5 && trong.y >= IT_NHAT.y - 0.5, "{trong:?}");
    }
    #[test]
    fn nho_co_cu() {
        let cu = doc("1200,700,0");
        let c = chinh(may(1920.0, 1032.0), cu);
        assert_eq!((c.co, c.mo_to), (vec2(1200.0, 700.0), false));
        // rút màn hình lớn ra, chỉ còn màn máy xách tay
        let c = chinh(may(1366.0, 728.0), doc("1800,1000,0"));
        assert!(!c.mo_to);
        gon(c, 1366.0, 728.0);
        assert!(chinh(may(1366.0, 728.0), doc("1200,680,1")).mo_to);
        assert_eq!(doc(&viet(vec2(1200.4, 699.6), true)), Some((vec2(1200.0, 700.0), true)));
        for hong in ["", "a,b,c", "1200,700", "5,5,0", "NaN,700,0"] {
            assert_eq!(doc(hong), None, "{hong}");
        }
    }
    #[test]
    fn bo_cai() {
        assert_eq!(nho(may(1366.0, 728.0), vec2(620.0, 520.0)).phong, 1.0);
        let c = nho(may(911.0, 464.0), vec2(620.0, 520.0));
        assert!(c.phong < 0.85, "{c:?}");
        gon(c, 911.0, 464.0);
    }
}
