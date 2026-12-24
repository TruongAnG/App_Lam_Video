//! Bảng kiểu hình: mỗi dòng là một dạng video, xếp theo repo gốc. Đổi dạng là đổi dòng, nội dung giữ nguyên.
use crate::{chu::P, mau::*, nguoi::*};
/// Chất liệu tô hình
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Chat {
    Phang,
    Muc,
    Truyen,
    Giay,
    Nuoc,
    Phan,
    Bong,
    Gach,
    Chi,
    Net,
    Mem,
    Vox,
    But,
}
/// Nền: cảnh đầy đủ, giấy trơn, tối trơn, hoặc nền riêng của dạng đó
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Nen {
    Canh,
    Giay,
    Toi,
    Rieng(R),
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum R {
    BanDo,
    Cay,
    BacThang,
    DoThi,
    ChanTroi,
    Toan,
    DangTruc,
    MoXe,
    InMuc,
    SpSang,
    SpToi,
    ChuDong,
    SoTay,
    BangTrang,
    Dai,
}
/// Máy vẽ 3D nào
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ba {
    Khoi,
    KhoiDem,
    Dochoi,
    Ps1,
    Ps2,
    Nha,
    Bong,
    ThanhPho,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Vao {
    Bat,
    Mo,
    Ve,
    Roi,
    Truot,
    Diem,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ch {
    Cat,
    Mo,
    Truot,
    Giay,
    Tron,
    Diem,
    Trang,
    Quet,
    Nhieu,
    Den,
    Phong,
    Sap,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum KC {
    Vien(f32, Mau),
    Giay,
    Tran,
    Bong(Mau),
    Phat(Mau),
    Gach,
    Hop(Mau, Mau),
    To,
}
#[derive(Clone, Copy)]
pub struct Chu {
    pub p: P,
    pub co: f32,
    pub hoa: u8,
    pub mau: Mau,
    pub nhan: Mau,
    pub k: KC,
    pub gian: f32,
    pub trai: bool,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum KP {
    Vien(f32, Mau),
    Hop(Mau),
    Tran,
    Giay(Mau),
}
#[derive(Clone, Copy)]
pub struct PhuDe {
    pub p: P,
    pub co: f32,
    pub hoa: u8,
    pub mau: Mau,
    pub nhan: Option<Mau>,
    pub k: KP,
    pub tu: u8,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Vien {
    Khong,
    Giay,
    Muc,
    Phim,
    Dai,
    Goc,
}
#[derive(Clone, Copy)]
pub struct Hau {
    pub giay: f32,
    pub hat: f32,
    pub mep: (Mau, f32),
    pub quet: f32,
    pub vien: Vien,
    pub riso: bool,
    pub cham: f32,
    pub phim: bool,
    pub am: Option<(Mau, f32)>,
    pub diem: i32,
}
#[derive(Clone, Copy)]
pub struct Kieu {
    pub ma: &'static str,
    pub repo: u8,
    pub ten: &'static str,
    pub goc: &'static str,
    pub ta: &'static str,
    pub chat: Chat,
    pub nen: Nen,
    pub ba: Option<Ba>,
    pub muc: Mau,
    pub lw: [f32; 3],
    pub giay: Mau,
    pub nhan: Mau,
    pub nhan2: Mau,
    pub troi: fn(Mau, Mau, bool) -> [Mau; 3],
    pub mau: fn(Mau, usize, bool) -> Mau,
    pub vat: fn(Mau) -> Mau,
    pub ng: KN,
    pub chu: Chu,
    pub phu: PhuDe,
    pub vao: Vao,
    pub chuyen: &'static [Ch],
    pub hau: Hau,
    pub fps: f32,
    pub run: f32,
    pub quay: f32,
    pub nhac: &'static str,
    pub giong: u8,
    pub mac: &'static [Mac],
}
/// Bộ đồ mặc định của nhân vật trong dạng này
#[derive(Clone, Copy)]
pub struct Mac {
    pub ao: u32,
    pub kieu_ao: &'static str,
    pub toc: &'static str,
    pub mau_toc: u32,
    pub mu: &'static str,
    pub mau_mu: u32,
    pub kinh: &'static str,
}
const fn mac(ao: u32, kieu_ao: &'static str, toc: &'static str, mau_toc: u32, mu: &'static str, mau_mu: u32) -> Mac {
    Mac { ao, kieu_ao, toc, mau_toc, mu, mau_mu, kinh: "" }
}
pub const MAC_CHUNG: &[Mac] = &[
    mac(0xf2b632, "hoodie", "dung", 0x3a2a26, "", 0),
    mac(0x2f9c95, "soc", "dai", 0x5a3423, "", 0),
    mac(0xe0574a, "vest", "ngan", 0x2a2226, "", 0),
    mac(0x6a5acd, "", "bui", 0x7a3f1e, "", 0),
];
const HO: Hau = Hau {
    giay: 0.0,
    hat: 0.0,
    mep: (DEN, 0.0),
    quet: 0.0,
    vien: Vien::Khong,
    riso: false,
    cham: 0.0,
    phim: false,
    am: None,
    diem: 0,
};
const T0: fn(Mau, Mau, bool) -> [Mau; 3] = |a, b, _| [a, a.tron(b, 0.55), b];
const M0: fn(Mau, usize, bool) -> Mau = |c, _, _| c;
/// Dòng gốc: người que, nét mực, màu tươi
pub const G0: Kieu = Kieu {
    ma: "",
    repo: 1,
    ten: "",
    goc: "",
    ta: "",
    chat: Chat::Muc,
    nen: Nen::Canh,
    ba: None,
    muc: h(0x221c22),
    lw: [2.6, 4.6, 6.0],
    giay: h(0xfdf8ec),
    nhan: h(0xffd23a),
    nhan2: h(0xe5374c),
    troi: T0,
    mau: M0,
    vat: NGUYEN,
    ng: NG,
    chu: Chu {
        p: P::Baloo,
        co: 112.0,
        hoa: 0,
        mau: TRANG,
        nhan: h(0xffe14d),
        k: KC::Vien(0.2, h(0x221c22)),
        gian: 1.1,
        trai: false,
    },
    phu: PhuDe {
        p: P::Baloo,
        co: 66.0,
        hoa: 0,
        mau: TRANG,
        nhan: Some(h(0xffe14d)),
        k: KP::Vien(0.23, h(0x1c1218)),
        tu: 5,
    },
    vao: Vao::Bat,
    chuyen: &[Ch::Truot, Ch::Cat, Ch::Tron, Ch::Phong],
    hau: Hau { mep: (h(0x0a051e), 0.24), ..HO },
    fps: 30.0,
    run: 0.0,
    quay: 1.0,
    nhac: "vui",
    giong: 6,
    mac: MAC_CHUNG,
};
const fn kn(muc: u32, da: u32, lw: f32, chi: f32) -> KN {
    KN { muc: h(muc), muc_mat: h(muc), da: h(da), lw, chi, ..NG }
}
const fn chu(p: P, co: f32, hoa: u8, mau: u32, nhan: u32, k: KC) -> Chu {
    Chu { p, co, hoa, mau: h(mau), nhan: h(nhan), k, gian: 1.12, trai: false }
}
const fn phu(p: P, co: f32, mau: u32, nhan: u32, k: KP, tu: u8) -> PhuDe {
    PhuDe { p, co, hoa: 0, mau: h(mau), nhan: if nhan == 0 { None } else { Some(h(nhan)) }, k, tu }
}
fn xam(c: Mau, am: Mau, sang: Mau) -> Mau {
    am.tron(sang, c.sang())
}
/// Đưa về màu gần nhất trong bảng, có trộn theo tỉ lệ
fn gan(c: Mau, bang: &[u32], t: f32) -> Mau {
    let (hh, s, l) = c.hsl();
    let mut m = (9.0f32, h(bang[0]));
    for b in bang {
        let q = h(*b);
        let (h2, s2, l2) = q.hsl();
        let dh = {
            let d = (hh - h2).abs();
            d.min(1.0 - d)
        } * 2.2
            * s.min(s2).max(0.0);
        let e = dh * dh * 4.0 + (s - s2) * (s - s2) * 0.35 + (l - l2) * (l - l2) * 1.4;
        if e < m.0 {
            m = (e, q);
        }
    }
    c.tron(m.1, t)
}
/// Dạng có cảnh phía sau: chữ và nét cần viền để nổi
pub fn tren_canh(k: &Kieu) -> bool {
    k.ba.is_none() && matches!(k.nen, Nen::Canh | Nen::Rieng(R::ChanTroi))
}
const HO_GIAY: Hau = Hau { giay: 0.8, ..HO };
pub static KIEU: &[Kieu] = &[
    // ---- 1. claude-animation-skills ----
    Kieu { ma: "nguoi_que", ten: "Người que", goc: "stick-figure", ta: "Người que áo màu, nét mực, bối cảnh tươi. Hợp kể chuyện, giải thích vui.", ..G0 },
    Kieu { ma: "vox", ten: "Cắt dán bản đồ", goc: "vox", ta: "Ảnh cắt viền trắng trên bản đồ giấy, chữ có chân tô bút vàng. Hợp giải thích thời sự, lịch sử.", chat: Chat::Vox, nen: Nen::Rieng(R::BanDo), muc: h(0x1d1b18), lw: [0.0; 3], giay: h(0xe9e0cc), nhan: h(0xffd500), nhan2: h(0xe5482d), troi: |_, _, _| [h(0xd9d0ba), h(0xe4dcc8), h(0xede6d6)], mau: |c, _, _| xam(c, h(0x3a3833), h(0xf6f1e6)), vat: |c| xam(c, h(0x1a1917), h(0xffffff)), ng: KN { da: TRANG, da_toi: Some(h(0xcfcac0)), ao: |c| xam(c, h(0x2a2825), h(0xe9e4da)), to: |c| xam(c, h(0x1f1d1b), h(0xffffff)), toc: |c| xam(c, h(0x1a1917), h(0xd8d3c9)), vien: Some((TRANG, 0.016)), ma: None, bong: Some(ha(0x281e10, 0.45)), ..kn(0x1d1b18, 0xffffff, 0.011, 0.028) }, chu: chu(P::Playfair, 104.0, 0, 0x1d1b18, 0x1d1b18, KC::Giay), phu: phu(P::Bvp8, 54.0, 0xffffff, 0, KP::Hop(h(0x1d1b18)), 5), vao: Vao::Roi, chuyen: &[Ch::Giay, Ch::Truot, Ch::Cat], hau: Hau { giay: 0.9, hat: 0.05, mep: (h(0x3a2a14), 0.35), ..HO }, fps: 15.0, quay: 1.2, nhac: "to_mo", giong: 2, ..G0 },
    Kieu { ma: "kurz", ten: "Phẳng rực màu", goc: "kurzgesagt", ta: "Hình phẳng không viền, nền tím xanh, ánh sáng rực. Hợp khoa học, vũ trụ, cơ thể người.", chat: Chat::Phang, muc: h(0x241a55), lw: [0.0; 3], nhan: h(0xffd45e), nhan2: h(0xff6f91), troi: |a, b, t| if t { [a.tron(h(0x120c3f), 0.5), a.tron(b, 0.5).tron(h(0x2a1c78), 0.4), b.tron(h(0x3a2a8a), 0.4)] } else { [h(0x3b2a9b), h(0xa14fb0), h(0xff9f7a)] }, mau: |c, l, d| { if d { return c.tron(h(0xffe08a), 0.5); } let (hh, s, li) = c.hsl(); Mau::tu_hsl(hh, s * 1.25 + 0.1, li * 0.92).tron(h([0x5a3fb8, 0x47309c, 0x38247f][l]), [0.62, 0.42, 0.4][l]) }, vat: |c| c.satu(1.15, 0.0).tron(h(0x6a3fd0), 0.1), ng: KN { muc_mat: h(0x241a55), da_toi: Some(h(0xf1c9b4)), ma: Some(ha(0xff6e78, 0.45)), bong: Some(ha(0x0a0532, 0.35)), toi: 0.22, ..kn(0x2b2164, 0xfff1dd, 0.0, 0.036) }, chu: chu(P::Nunito, 108.0, 0, 0xffffff, 0xffd45e, KC::Bong(ha(0x140546, 0.6))), phu: phu(P::Nunito, 60.0, 0xffffff, 0xffd45e, KP::Vien(0.2, h(0x1d1250)), 6), chuyen: &[Ch::Phong, Ch::Truot, Ch::Mo], hau: Hau { mep: (h(0x0a0532), 0.3), ..HO }, quay: 1.3, nhac: "vu_tru", giong: 4, ..G0 },
    Kieu { ma: "dan_koe", ten: "Nền đen nét mảnh", goc: "dan-koe", ta: "Nền đen, cây nhánh vẽ bằng nét mảnh, chữ thường nhỏ. Hợp video suy ngẫm, phát triển bản thân.", chat: Chat::Net, nen: Nen::Rieng(R::Cay), muc: h(0xdfe6ea), lw: [2.4; 3], giay: h(0x000000), nhan: h(0xffffff), nhan2: h(0x8fd0d8), vat: |_| h(0x000000), ng: KN { mat: MatK::Cham, da: DEN, da_toi: None, than: Than::Que, ma: None, bong: None, toi: 0.0, trang: DEN, ao: |_| DEN, to: |_| DEN, toc: |_| DEN, mieng: DEN, luoi: DEN, ..kn(0xdfe6ea, 0x000000, 0.007, 0.007) }, chu: chu(P::Bvp4, 62.0, 2, 0xffffff, 0x8fd0d8, KC::Tran), phu: phu(P::Bvp4, 44.0, 0xc9d0d4, 0, KP::Tran, 6), vao: Vao::Ve, chuyen: &[Ch::Den, Ch::Mo], hau: HO, quay: 0.4, nhac: "lofi", giong: 1, ..G0 },
    Kieu { ma: "toi_gian", ten: "Bậc thang tối giản", goc: "minimalistic-graphics", ta: "Nền đen, khung nét mảnh, chấm trắng nhảy từng bậc. Hợp câu nói ngắn, bài học.", chat: Chat::Net, nen: Nen::Rieng(R::BacThang), muc: h(0xb4c8d0), lw: [2.6; 3], giay: h(0x000000), nhan: h(0xffffff), nhan2: h(0x9db4bd), vat: |_| h(0x000000), ng: KN { mat: MatK::Cham, da: DEN, da_toi: None, than: Than::Que, ma: None, bong: None, toi: 0.0, trang: DEN, ao: |_| DEN, to: |_| DEN, toc: |_| DEN, mieng: DEN, luoi: DEN, ..kn(0xffffff, 0x000000, 0.008, 0.008) }, chu: chu(P::Bvp6, 60.0, 2, 0xffffff, 0xffffff, KC::Tran), phu: phu(P::Bvp4, 44.0, 0xd0d6da, 0, KP::Tran, 6), vao: Vao::Ve, chuyen: &[Ch::Truot, Ch::Den], hau: HO, quay: 0.4, nhac: "lofi", giong: 2, ..G0 },
    Kieu { ma: "do_thi", ten: "Biểu đồ lớn dần", goc: "graph", ta: "Nền trắng, con số thật to chạy lên theo đường biểu đồ. Hợp số liệu, tăng trưởng.", chat: Chat::Phang, nen: Nen::Rieng(R::DoThi), muc: h(0x0c0c0d), lw: [0.0; 3], giay: h(0xfdfffc), nhan: h(0x0c0c0d), nhan2: h(0x2f6bff), ng: KN { mat: MatK::Cham, da: h(0xfdfffc), da_toi: None, than: Than::Mot, ma: None, ..kn(0x0c0c0d, 0xfdfffc, 0.016, 0.026) }, chu: Chu { trai: true, ..chu(P::Bvp8, 92.0, 0, 0x0c0c0d, 0x2f6bff, KC::Tran) }, phu: phu(P::Bvp6, 50.0, 0x3a3d42, 0x0c0c0d, KP::Tran, 6), vao: Vao::Mo, chuyen: &[Ch::Truot, Ch::Cat], hau: HO, quay: 0.3, nhac: "hien_dai", giong: 2, ..G0 },
    Kieu { ma: "minecraft", ten: "Khối vuông", goc: "minecraft", ta: "Thế giới 3D bằng khối vuông, đồ vật cũng ghép từ khối. Hợp video cho trẻ em, game thủ.", ba: Some(Ba::Khoi), chat: Chat::Phang, muc: h(0x1c1c1c), nhan: h(0xffff55), nhan2: h(0x55ff55), chu: chu(P::Vt, 150.0, 0, 0xffffff, 0xffff55, KC::Hop(h(0x3f3f3f), h(0x3f3f3f))), phu: phu(P::Vt, 84.0, 0xffffff, 0xffff55, KP::Vien(0.12, h(0x3f3f3f)), 5), chuyen: &[Ch::Diem, Ch::Cat], hau: HO, nhac: "game_8bit", giong: 6, mac: &[mac(0x2fa8a8, "", "ngan", 0x4a3020, "", 0), mac(0x4fae4f, "", "dai", 0xc8743a, "", 0), mac(0x8a5fc8, "", "ngan", 0x2a2226, "", 0)], ..G0 },
    Kieu { ma: "roblox", ten: "Người khối vui nhộn", goc: "roblox", ta: "Nhân vật khối cười toe, màu bóng như đồ chơi, chữ trắng viền đen thật to. Hợp video hài, thử thách.", ba: Some(Ba::Dochoi), chat: Chat::Phang, muc: h(0x101014), nhan: h(0xffd23a), nhan2: h(0xff3f5f), chu: chu(P::Bvp9, 150.0, 1, 0xffffff, 0xffe04a, KC::Vien(0.2, h(0x101014))), phu: PhuDe { hoa: 1, ..phu(P::Bvp9, 104.0, 0xffffff, 0xffe04a, KP::Vien(0.22, h(0x101014)), 2) }, chuyen: &[Ch::Phong, Ch::Trang, Ch::Cat], hau: HO, quay: 1.4, nhac: "vui", giong: 6, mac: &[mac(0x2f6be0, "yem", "", 0, "len", 0xffc83a), mac(0xb35fd0, "soc", "dai", 0x3a2418, "", 0), mac(0x5fb0e0, "", "ngan", 0x2a1c18, "", 0)], ..G0 },
    Kieu { ma: "ps1", ten: "Ít khối đời đầu", goc: "low-poly", ta: "Đồ hoạ 3D ít khối, hạt lấm tấm như máy game đời đầu, chữ vàng nhỏ. Hợp chuyện cảm động, hoài niệm.", ba: Some(Ba::Ps1), chat: Chat::Phang, muc: h(0x20140c), nhan: h(0xffe04a), nhan2: h(0xe0553a), chu: chu(P::Bvp8, 76.0, 0, 0xffe04a, 0xffffff, KC::Vien(0.16, h(0x1a100a))), phu: phu(P::Bvp8, 50.0, 0xffe04a, 0, KP::Vien(0.16, h(0x1a100a)), 6), vao: Vao::Mo, chuyen: &[Ch::Den, Ch::Cat], hau: Hau { hat: 0.05, ..HO }, fps: 20.0, quay: 0.7, nhac: "buon", giong: 4, ..G0 },
    Kieu { ma: "ps2", ten: "Game đêm neon", goc: "ps2", ta: "Phố đêm tím, đèn neon, bản đồ tròn và sao truy đuổi như game nhập vai. Hợp chuyện kịch tính, tội phạm.", ba: Some(Ba::Ps2), chat: Chat::Phang, muc: h(0x0d0820), nhan: h(0xffc83a), nhan2: h(0xff4fa0), chu: chu(P::Oswald, 112.0, 1, 0xffffff, 0xffc83a, KC::Bong(ha(0x05020f, 0.8))), phu: phu(P::Bvp8, 54.0, 0xffffff, 0xffc83a, KP::Vien(0.16, h(0x0d0820)), 6), chuyen: &[Ch::Den, Ch::Truot, Ch::Nhieu], hau: Hau { hat: 0.06, mep: (h(0x05020f), 0.5), ..HO }, fps: 24.0, quay: 1.2, nhac: "hien_dai", giong: 3, ..G0 },
    Kieu { ma: "sims", ten: "Căn nhà nhìn từ trên", goc: "sims", ta: "Phòng cắt mái nhìn từ trên, thanh nhu cầu, viên pha lê xoay trên đầu. Hợp chuyện đời thường, gia đình.", ba: Some(Ba::Nha), chat: Chat::Phang, muc: h(0x1b3a5a), nhan: h(0x7be04a), nhan2: h(0x2f8fe0), chu: chu(P::Nunito, 92.0, 0, 0xffffff, 0xc8ff7a, KC::Hop(ha(0x2f7fd0, 0.92), h(0xbfe0ff))), phu: phu(P::Nunito, 56.0, 0xffffff, 0xc8ff7a, KP::Vien(0.18, h(0x17406a)), 6), chuyen: &[Ch::Truot, Ch::Tron], hau: HO, quay: 0.8, nhac: "vui", giong: 5, ..G0 },
    Kieu { ma: "zack", ten: "Hoạt hình 3D bóng", goc: "zach-d-films", ta: "Hình 3D bóng bẩy, phóng to vào bên trong, vòng sóng đỏ lan ra. Hợp chuyện cơ thể, tai nạn lạ, vì sao.", ba: Some(Ba::Bong), chat: Chat::Phang, muc: h(0x241a1a), nhan: h(0xff3b3b), nhan2: h(0xffd23a), chu: chu(P::Bvp9, 104.0, 0, 0xffffff, 0xff5a4a, KC::Vien(0.1, h(0x1c1212))), phu: phu(P::Bvp8, 64.0, 0xffffff, 0xffd23a, KP::Vien(0.14, h(0x181010)), 3), chuyen: &[Ch::Phong, Ch::Cat], hau: Hau { mep: (h(0x100808), 0.3), ..HO }, quay: 1.4, nhac: "to_mo", giong: 6, ..G0 },
    Kieu { ma: "ban_do", ten: "Đường đi trên bản đồ", goc: "map-route", ta: "Thành phố 3D trắng, đường xanh chạy qua từng chặng. Hợp du lịch, giao hàng, hành trình.", ba: Some(Ba::ThanhPho), chat: Chat::Phang, muc: h(0x1f2937), giay: h(0xeef0f3), nhan: h(0x2f7bf6), nhan2: h(0x34a853), chu: chu(P::Bvp8, 84.0, 0, 0x1f2937, 0x2f7bf6, KC::Hop(h(0xffffff), h(0xffffff))), phu: phu(P::Bvp6, 50.0, 0x1f2937, 0x2f7bf6, KP::Hop(h(0xffffff)), 6), vao: Vao::Bat, chuyen: &[Ch::Truot, Ch::Phong], hau: HO, quay: 1.0, nhac: "hien_dai", giong: 7, ..G0 },
    Kieu { ma: "mo_xe", ten: "Mổ xẻ từng lớp", goc: "breakdown", ta: "Vật được tách thành từng lớp nổi, có tên và ghi chú từng lớp. Hợp giải thích cấu tạo, sản phẩm.", chat: Chat::Phang, nen: Nen::Rieng(R::MoXe), muc: h(0xdfe3e6), lw: [0.0; 3], giay: h(0x0b0d0f), nhan: h(0xe0884a), nhan2: h(0x6fb0ff), vat: |c| c.satu(0.85, 0.0), ng: KN { muc_mat: h(0x20262c), da: h(0xe8ebee), da_toi: Some(h(0xb8c0c8)), ma: None, bong: Some(ha(0x000000, 0.5)), ..kn(0x8e9aa6, 0xe8ebee, 0.0, 0.034) }, chu: Chu { trai: true, ..chu(P::Bvp6, 70.0, 0, 0xf2f4f5, 0xe0884a, KC::Tran) }, phu: phu(P::Bvp4, 46.0, 0xc8ced3, 0xffffff, KP::Tran, 6), vao: Vao::Mo, chuyen: &[Ch::Mo, Ch::Truot], hau: Hau { mep: (DEN, 0.4), ..HO }, quay: 0.5, nhac: "hien_dai", giong: 7, ..G0 },
    Kieu { ma: "chan_troi", ten: "Người đi nơi chân trời", goc: "anthropic", ta: "Đường chân trời cong đứng yên, một người bé xíu đi mãi, chữ có chân. Hợp chuyện triết lý, mở đầu dài.", chat: Chat::Mem, nen: Nen::Rieng(R::ChanTroi), muc: h(0x2b3440), lw: [0.0; 3], giay: h(0xcfe0ea), nhan: h(0xfff2c8), nhan2: h(0xd97757), vat: |c| c.satu(0.6, 0.02).tron(h(0x9fc0d4), 0.18), ng: KN { mat: MatK::Khong, than: Than::Mot, da_toi: None, ma: None, bong: None, ..kn(0x2b3440, 0x2b3440, 0.0, 0.05) }, chu: chu(P::Cormo, 116.0, 0, 0xffffff, 0xfff2c8, KC::Bong(ha(0x1c3a55, 0.35))), phu: phu(P::Lora, 52.0, 0xffffff, 0, KP::Vien(0.1, h(0x3a5a74)), 6), vao: Vao::Mo, chuyen: &[Ch::Mo], hau: Hau { giay: 0.5, hat: 0.04, ..HO }, fps: 15.0, quay: 0.2, nhac: "am_ap", giong: 4, ..G0 },
    // ---- 2. faceless-video-skills ----
    Kieu { ma: "vi_sao", repo: 2, ten: "Vì sao… (giấy kem)", goc: "faceless-why-explainer", ta: "Giấy kem, hình vẽ tay ấm áp, thẻ chữ in hoa viết tay, bản đồ và biểu đồ. Hợp câu hỏi vì sao, khoa học thường thức.", nen: Nen::Canh, muc: h(0x3a2c22), lw: [2.0, 3.4, 4.2], giay: h(0xf6ecd6), nhan: h(0xe8a13a), nhan2: h(0xc9503a), troi: |a, b, t| if t { [a.tron(h(0x3a3a55), 0.4), a.tron(b, 0.5), b.tron(h(0xf6ecd6), 0.2)] } else { let q = h(0xf6ecd6); [a.satu(0.45, 0.02).tron(q, 0.45), q, b.satu(0.4, 0.0).tron(q, 0.6)] }, mau: |c, l, _| c.satu(0.62, 0.02).tron(h(0xf3e6c8), [0.38, 0.2, 0.14][l]), vat: |c| c.satu(0.78, 0.0).tron(h(0xf3e6c8), 0.1), ng: KN { da: h(0xfffaf0), da_toi: None, mat: MatK::Cham, ao: |c| c.satu(0.72, 0.0).tron(h(0xf3e6c8), 0.1), toi: 0.0, ma: Some(ha(0xe88a70, 0.35)), run: 0.0022, ..kn(0x3a2c22, 0xfffaf0, 0.013, 0.02) }, chu: chu(P::Patrick, 124.0, 1, 0x3a2c22, 0xc9503a, KC::Gach), phu: phu(P::Bvp8, 54.0, 0x3a2c22, 0xc9503a, KP::Hop(h(0xfdf6e6)), 6), vao: Vao::Bat, chuyen: &[Ch::Truot, Ch::Quet, Ch::Cat], hau: Hau { giay: 0.6, ..HO }, fps: 15.0, run: 1.6, nhac: "to_mo", giong: 2, ..G0 },
    Kieu { ma: "neu_nhu", repo: 2, ten: "Nếu bạn là…", goc: "faceless-what-if", ta: "Bạn là nhân vật chính, mặt trắng biểu cảm, đổ bóng truyện tranh. Hợp chuyện giả định, chuyện chọn lựa.", chat: Chat::Truyen, muc: h(0x14100f), lw: [2.6, 5.0, 7.0], nhan: h(0xffd23a), nhan2: h(0xd8261e), troi: |a, b, _| [a.satu(0.85, -0.12), a.tron(b, 0.5).satu(0.8, -0.05), b.satu(0.8, -0.02)], mau: |c, l, d| if d { c } else { c.satu(0.82, [-0.02, -0.06, -0.09][l]) }, vat: |c| c.satu(0.95, -0.02), ng: KN { da: TRANG, da_toi: Some(h(0xc9ced6)), gang: Some(TRANG), ma: None, bong: Some(ha(0x000000, 0.4)), toi: 0.3, ao: |c| c.satu(0.75, -0.06), ..kn(0x14100f, 0xffffff, 0.02, 0.03) }, chu: chu(P::Anton, 128.0, 1, 0xffffff, 0xffd23a, KC::Vien(0.16, h(0x14100f))), phu: phu(P::Bvp8, 60.0, 0xffffff, 0xffd23a, KP::Vien(0.22, h(0x14100f)), 5), chuyen: &[Ch::Cat, Ch::Truot, Ch::Phong], hau: Hau { mep: (h(0x05030a), 0.42), ..HO }, quay: 1.3, nhac: "hoi_hop", giong: 3, mac: &[mac(0x4a5240, "", "", 0, "", 0), mac(0x6a4a34, "vest", "ngan", 0x2a2226, "", 0), mac(0x7a2f34, "", "dai", 0x3a2418, "", 0)], ..G0 },
    Kieu { ma: "sinh_ton", repo: 2, ten: "Sinh tồn từng ngày", goc: "faceless-survival-story", ta: "Tông tối như phim tài liệu, góc màn hình đếm từng ngày. Hợp chuyện sống sót, thử thách có thật.", chat: Chat::Truyen, muc: h(0x0a0d10), lw: [1.6, 3.4, 4.6], nhan: h(0xe8a23a), nhan2: h(0xc8452e), troi: |a, b, _| [a.satu(0.3, -0.3).tron(h(0x0f1a24), 0.45), a.tron(b, 0.5).satu(0.35, -0.2).tron(h(0x2a3a44), 0.35), b.satu(0.45, -0.18).tron(h(0x7a6a50), 0.3)], mau: |c, l, d| if d { c.tron(h(0xffb04a), 0.4) } else { c.satu(0.42, [-0.16, -0.2, -0.24][l]).tron(h(0x16222c), [0.35, 0.3, 0.3][l]) }, vat: |c| c.satu(0.7, -0.05).tron(h(0x1c2830), 0.12), ng: KN { da: h(0xe6e2d8), da_toi: Some(h(0x9aa0a4)), ma: None, bong: Some(ha(0x000000, 0.5)), toi: 0.38, ao: |c| c.satu(0.55, -0.12), to: |c| c.satu(0.7, -0.06), ..kn(0x0a0d10, 0xe6e2d8, 0.017, 0.028) }, chu: chu(P::Oswald, 112.0, 1, 0xf2ead8, 0xe8a23a, KC::Bong(ha(0x000000, 0.85))), phu: phu(P::Bvp6, 54.0, 0xf2ead8, 0xe8a23a, KP::Vien(0.14, h(0x0a0d10)), 6), vao: Vao::Mo, chuyen: &[Ch::Den, Ch::Mo], hau: Hau { hat: 0.09, mep: (h(0x000000), 0.62), ..HO }, fps: 24.0, quay: 1.4, nhac: "hoi_hop", giong: 1, ..G0 },
    Kieu { ma: "ve_tay", repo: 2, ten: "Bút lông trên giấy", goc: "hand-drawn-visuals", ta: "Nét bút run, màu tô lệch, thẻ, đồng hồ đo, biểu đồ tay. Hợp dạy kiến thức, so sánh.", chat: Chat::But, nen: Nen::Giay, muc: h(0x2b2b33), lw: [4.0; 3], giay: h(0xfcfaf3), nhan: h(0xffd666), nhan2: h(0x3d7de0), ng: KN { da: h(0xfffdf6), da_toi: None, ma: Some(ha(0xff8f80, 0.4)), toi: 0.0, bong: None, run: 0.003, ..kn(0x2b2b33, 0xfffdf6, 0.014, 0.018) }, chu: chu(P::Mali, 100.0, 0, 0x2b2b33, 0x3d7de0, KC::Gach), phu: phu(P::Mali, 56.0, 0x2b2b33, 0x3d7de0, KP::Tran, 6), vao: Vao::Ve, chuyen: &[Ch::Quet, Ch::Truot], hau: Hau { giay: 0.35, ..HO }, fps: 12.0, run: 2.4, quay: 0.5, nhac: "vui", giong: 5, ..G0 },
    // ---- 3. stickman-video-director: nhóm A ----
    Kieu { ma: "a1", repo: 3, ten: "A1 Đen trắng kinh điển", goc: "Classic Black & White", ta: "Chỉ mực đen trên trắng, một chút đỏ. Gọn, mạnh, hợp ý lớn và ẩn dụ.", nen: Nen::Canh, muc: h(0x0c0c0c), lw: [1.6, 3.6, 5.0], giay: h(0xf4f4f2), nhan: h(0xd8201c), nhan2: h(0xd8201c), troi: |_, _, t| if t { [h(0x0a0a0a), h(0x161616), h(0x2a2a2a)] } else { [h(0xf7f7f5), h(0xf1f1ef), h(0xe6e6e4)] }, mau: |c, l, _| { let y = c.sang(); let t: f32 = if y > 0.62 { 0.95 } else if y > 0.38 { 0.78 } else { 0.08 }; h(0x0c0c0c).tron(TRANG, [t.max(0.72), t, t * 0.9][l]) }, vat: |c| { let y = c.sang(); if c.r > 0.72 && c.g < 0.42 && c.b < 0.42 { h(0xd8201c) } else { DEN.tron(TRANG, if y > 0.66 { 1.0 } else if y > 0.42 { 0.72 } else { 0.06 }) } }, ng: KN { than: Than::Que, da: TRANG, da_toi: None, ma: None, toi: 0.0, ..kn(0x0c0c0c, 0xffffff, 0.015, 0.026) }, chu: chu(P::Anton, 126.0, 1, 0x0c0c0c, 0xd8201c, KC::Vien(0.14, TRANG)), phu: phu(P::Bvp8, 56.0, 0xffffff, 0, KP::Vien(0.22, h(0x0c0c0c)), 6), chuyen: &[Ch::Cat, Ch::Trang], hau: HO, nhac: "to_mo", giong: 2, ..G0 },
    Kieu { ma: "a2", repo: 3, ten: "A2 Hiện đại sáng", goc: "Modern Pop", ta: "Không gian trắng sáng, áo vàng, mũ len đỏ. Hợp chuyện chọn hướng đi, động lực.", muc: h(0x16161a), lw: [0.0, 1.6, 2.4], giay: h(0xf4f6f8), nhan: h(0xf5c518), nhan2: h(0xd8322a), troi: |a, _, t| if t { [h(0x0b0f16), h(0x151a24), h(0x2a2418)] } else { [h(0xffffff), h(0xf4f7f9), a.satu(0.35, 0.3).tron(h(0xe9eef2), 0.75)] }, mau: |c, l, d| if d { h(0xffd98a) } else { c.satu(0.22, 0.12).tron(h(0xe6ebf0), [0.72, 0.56, 0.5][l]) }, ng: KN { da: TRANG, da_toi: None, mat: MatK::Cham, ma: None, toi: 0.1, bong: Some(ha(0x5a6a80, 0.25)), ..kn(0x16161a, 0xffffff, 0.012, 0.022) }, chu: chu(P::Bvp9, 98.0, 0, 0x16161a, 0xd8322a, KC::Tran), phu: phu(P::Bvp8, 56.0, 0xffffff, 0xf5c518, KP::Vien(0.2, h(0x16161a)), 6), chuyen: &[Ch::Trang, Ch::Truot], hau: HO, nhac: "hien_dai", giong: 6, mac: &[mac(0xf5c518, "", "", 0, "len", 0xd8322a), mac(0x3f8fd8, "hoodie", "dai", 0x2a2226, "", 0)], ..G0 },
    Kieu { ma: "a3", repo: 3, ten: "A3 Thời tiền sử", goc: "Prehistoric", ta: "Đất nung và than, lửa cam giữa đêm, viền giấy cũ. Hợp chuyện nguồn gốc, người xưa.", chat: Chat::Truyen, muc: h(0x160f10), lw: [1.4, 3.4, 4.6], giay: h(0xe9dfc6), nhan: h(0xff9a2e), nhan2: h(0xe0481c), troi: |_, _, t| if t { [h(0x34303f), h(0x5b4a55), h(0x9a6a4a)] } else { [h(0x6a5f6a), h(0xb08a68), h(0xe2b070)] }, mau: |c, l, d| if d { h(0xff9a2e) } else { gan(c, &[0xb0824a, 0x8a5a34, 0x5a4038, 0x6f6a4a, 0xd0a868], 0.72).satu(0.9, [-0.06, -0.1, -0.14][l]).tron(h(0x2c2430), [0.3, 0.2, 0.18][l]) }, vat: |c| gan(c, &[0xb0824a, 0xd06a30, 0x5a4038, 0x6f6a4a, 0xe8c888, 0xff9a2e], 0.45), ng: KN { da: h(0xf6efe0), da_toi: Some(h(0xc8b89c)), ma: None, ao: |c| gan(c, &[0x9a6a3a, 0x7a4a2c, 0xc08a4a], 0.8), to: |c| gan(c, &[0xb0824a, 0xd06a30, 0x5a4038, 0xe8c888], 0.5), ..kn(0x160f10, 0xf6efe0, 0.018, 0.03) }, chu: chu(P::Philo, 116.0, 0, 0xfff0d0, 0xff9a2e, KC::Vien(0.16, h(0x160f10))), phu: phu(P::Bvp8, 54.0, 0xffffff, 0xffb04a, KP::Vien(0.2, h(0x160f10)), 6), chuyen: &[Ch::Den, Ch::Mo, Ch::Cat], hau: Hau { giay: 0.5, vien: Vien::Giay, mep: (h(0x1a0f0a), 0.3), ..HO }, nhac: "dan_gian", giong: 4, mac: &[mac(0x9a6a3a, "", "dung", 0x2a1c14, "", 0), mac(0x7a4a2c, "vay", "dai", 0x3a2418, "", 0), mac(0xc08a4a, "", "xoan", 0x1c1410, "", 0)], ..G0 },
    Kieu { ma: "a4", repo: 3, ten: "A4 Dịu dàng", goc: "Cozy", ta: "Màu xanh lá nhạt, mắt chấm, thân trắng. Hợp chuyện nhỏ hằng ngày, chữa lành.", chat: Chat::Mem, muc: h(0x3c4258), lw: [1.2, 2.2, 3.0], giay: h(0xf4f3e8), nhan: h(0x8fb8a0), nhan2: h(0xd89a6a), troi: |a, b, t| if t { [a.satu(0.4, 0.1).tron(h(0x6a7a94), 0.4), b.satu(0.4, 0.1), h(0xc8c4c8)] } else { [a.satu(0.35, 0.05).tron(h(0xeef2e6), 0.55), h(0xf4f3e8), b.satu(0.3, 0.0).tron(h(0xf4f0e2), 0.6)] }, mau: |c, l, _| c.satu(0.46, 0.06).tron(h(0xe4ebdc), [0.52, 0.36, 0.28][l]), vat: |c| c.satu(0.7, 0.03).tron(h(0xf4f0e2), 0.14), ng: KN { da: TRANG, da_toi: Some(h(0xe8ebf0)), mat: MatK::Cham, ao: |c| TRANG.tron(c, 0.16), ma: Some(ha(0xf0a090, 0.4)), toi: 0.06, bong: Some(ha(0x5a6a70, 0.2)), ..kn(0x3c4258, 0xffffff, 0.013, 0.022) }, chu: chu(P::Itim, 104.0, 0, 0x3c4258, 0x5f8f78, KC::Vien(0.2, h(0xfdfcf4))), phu: phu(P::Itim, 60.0, 0x3c4258, 0x5f8f78, KP::Vien(0.24, h(0xfdfcf4)), 6), vao: Vao::Mo, chuyen: &[Ch::Mo, Ch::Truot], hau: Hau { giay: 0.5, ..HO }, fps: 24.0, quay: 0.6, nhac: "am_ap", giong: 5, ..G0 },
    Kieu { ma: "a5", repo: 3, ten: "A5 Hoạt hình lịch sử", goc: "Historical Cartoon", ta: "Màu đất ấm, trang phục xưa, cảnh cổ. Hợp chuyện lịch sử, truyền thuyết.", chat: Chat::Truyen, muc: h(0x2a1c18), lw: [1.8, 3.4, 4.4], nhan: h(0xe0a030), nhan2: h(0x2f8f8a), troi: |a, b, _| [a.satu(0.6, 0.0).tron(h(0xf0d8a8), 0.25), a.tron(b, 0.5).tron(h(0xf4dcb0), 0.35), b.satu(0.7, 0.0).tron(h(0xf4dcb0), 0.4)], mau: |c, l, _| c.satu(0.75, 0.0).tron(h(0xd8a868), [0.34, 0.24, 0.2][l]), vat: |c| c.satu(0.85, 0.0).tron(h(0xe0b880), 0.1), ng: KN { da: TRANG, da_toi: Some(h(0xe0d8cc)), mat: MatK::Cham, ma: None, toi: 0.18, ao: |c| c.satu(0.7, 0.0).tron(h(0xe0b880), 0.2), ..kn(0x2a1c18, 0xffffff, 0.015, 0.026) }, chu: chu(P::Philo, 118.0, 0, 0xfff4dc, 0xffc84a, KC::Vien(0.18, h(0x2a1c18))), phu: phu(P::Bvp8, 56.0, 0xffffff, 0xffc84a, KP::Vien(0.2, h(0x2a1c18)), 6), chuyen: &[Ch::Truot, Ch::Mo], hau: Hau { giay: 0.3, mep: (h(0x2a1408), 0.25), ..HO }, nhac: "dan_gian", giong: 4, mac: &[mac(0xe8d8b0, "vay", "ngan", 0x14100f, "bang_do", 0x2f8f8a), mac(0xc87a3a, "vay", "dai", 0x14100f, "", 0), mac(0x8a5a3a, "", "", 0, "vuong_mien", 0)], ..G0 },
    Kieu { ma: "a6", repo: 3, ten: "A6 Đêm hổ phách", goc: "Amber Noir", ta: "Đầu đen mắt sáng, viền cam, phố đêm. Hợp chuyện tâm lý, tiền bạc, bí mật.", chat: Chat::Bong, muc: h(0x0c0709), lw: [0.0; 3], giay: h(0x1a0c12), nhan: h(0xffb347), nhan2: h(0xe0432a), troi: |_, _, _| [h(0x2a0f1c), h(0xa5371f), h(0xffb347)], mau: |c, l, d| { if d { return h([0xffd98a, 0xffc04d, 0xff8a2b][l]); } let y = c.sang() * 0.8; h([0xa8431c, 0x4e1c18, 0x1a0b0f][l]).tron(h([0xef9a3a, 0x7a2f1c, 0x2c1216][l]), y) }, vat: |c| h(0x2a1012).tron(c.satu(1.0, 0.02).tron(h(0xff9a3a), 0.35), 0.35 + 0.5 * c.sang()), ng: KN { mat: MatK::Sang, muc_mat: h(0xffe9b8), trang: h(0xffe9b8), da: h(0x120a0c), da_toi: None, ma: None, bong: Some(ha(0x000000, 0.45)), toi: 0.3, mieng: h(0xffe9b8), luoi: h(0xffe9b8), ao: |c| h(0x3a1410).tron(c.tron(h(0xe0542a), 0.45), 0.72), to: |c| if c.sang() > 0.93 { h(0xfff0cf) } else { h(0x160c0e).tron(c.tron(h(0xff9a3a), 0.3), 0.5) }, toc: |_| h(0x0c0709), ria: Some(h(0xffb347)), ..kn(0x0c0709, 0x120a0c, 0.0, 0.036) }, chu: chu(P::Anton, 128.0, 1, 0xfff0cf, 0xffb347, KC::Phat(ha(0xff9632, 0.8))), phu: phu(P::Bvp8, 56.0, 0xfff0cf, 0xffb347, KP::Vien(0.2, h(0x120c10)), 5), chuyen: &[Ch::Den, Ch::Truot], hau: Hau { hat: 0.08, mep: (h(0x050005), 0.55), ..HO }, fps: 24.0, quay: 1.2, nhac: "hoi_hop", giong: 1, mac: &[mac(0xd8402a, "hoodie", "", 0, "", 0), mac(0x3a5a8a, "vest", "ngan", 0, "", 0), mac(0x8a3a6a, "vay", "dai", 0, "", 0)], ..G0 },
    Kieu { ma: "a7", repo: 3, ten: "A7 Phim hoạt hình 1930", goc: "Rubber Hose", ta: "Phim cũ xám xanh, tay chân dẻo như ống cao su, găng trắng. Hợp chuyện hài đen, tấu hài.", muc: h(0x161914), lw: [1.4, 3.0, 4.0], giay: h(0xd8dccb), nhan: h(0xf0eedc), nhan2: h(0x3a4036), troi: |a, b, _| [xam(a, h(0x5a6458), h(0xd4d9c8)), xam(b, h(0x6a7466), h(0xe0e4d4)), xam(b, h(0x7a8474), h(0xe8ebdc))], mau: |c, l, _| xam(c, h(0x3c443a), h(0xd8ddcc)).tron(h(0xa8b2a0), [0.42, 0.22, 0.12][l]), vat: |c| xam(c, h(0x20241e), h(0xf2f3e6)), ng: KN { mat: MatK::Banh, da: h(0xf4f4e8), da_toi: None, trang: h(0xf8f8ee), than: Than::Que, gang: Some(h(0xf8f8ee)), dep: Some(h(0x20241e)), ma: None, cao_su: true, toi: 0.0, ao: |c| xam(c, h(0x20241e), h(0xe8eadc)), to: |c| xam(c, h(0x20241e), h(0xf2f3e6)), toc: |_| h(0x20241e), mieng: h(0x161914), luoi: h(0x9aa090), ..kn(0x161914, 0xf4f4e8, 0.014, 0.024) }, chu: chu(P::Bangers, 128.0, 0, 0xf4f4e8, 0xffffff, KC::Vien(0.2, h(0x161914))), phu: phu(P::Bvp8, 54.0, 0xf4f4e8, 0, KP::Vien(0.2, h(0x161914)), 6), chuyen: &[Ch::Tron, Ch::Den], hau: Hau { hat: 0.12, phim: true, vien: Vien::Phim, mep: (h(0x0c0f0a), 0.6), ..HO }, fps: 12.0, quay: 0.6, nhac: "vui", giong: 6, mac: &[mac(0x808080, "", "mot_soi", 0x202020, "", 0), mac(0x303030, "vay", "mot_soi", 0x202020, "", 0)], ..G0 },
    Kieu { ma: "a8", repo: 3, ten: "A8 Hoạt hình màu bột", goc: "Ghibli-like", ta: "Trời xanh, mây trắng, cỏ xanh, tô mềm không viền. Hợp chuyện ấm áp, thiên nhiên, tuổi thơ.", chat: Chat::Mem, muc: h(0x4a3a30), lw: [0.0, 1.6, 2.2], nhan: h(0xf2d8a0), nhan2: h(0xe0705a), troi: |a, b, t| if t { [a.satu(1.1, 0.02), a.tron(b, 0.5), b.satu(1.0, 0.05)] } else { [h(0x2f86d0).tron(a, 0.4), h(0x7fbfe8).tron(a.tron(b, 0.5), 0.4), h(0xe8f4ee).tron(b, 0.4)] }, mau: |c, l, _| c.satu(0.94, 0.0).tron(h(0xf8f0d0), [0.24, 0.1, 0.05][l]), ng: KN { da: h(0xfff3e4), da_toi: Some(h(0xf0d4bc)), mat: MatK::Cham, ma: Some(ha(0xf08a70, 0.4)), ..kn(0x4a3a30, 0xfff3e4, 0.009, 0.024) }, chu: chu(P::Itim, 110.0, 0, 0xffffff, 0xfff0a0, KC::Vien(0.16, h(0x4a5a50))), phu: phu(P::Itim, 62.0, 0xffffff, 0xfff0a0, KP::Vien(0.2, h(0x3a4a44)), 6), vao: Vao::Mo, chuyen: &[Ch::Mo, Ch::Truot], hau: Hau { giay: 0.35, ..HO }, fps: 24.0, nhac: "am_ap", giong: 5, ..G0 },
    Kieu { ma: "a9", repo: 3, ten: "A9 Khối vuông ban đêm", goc: "Voxel Sandbox", ta: "Đầu khối trắng, rừng đêm phát sáng tím và cam. Hợp chuyện phiêu lưu, bí ẩn.", ba: Some(Ba::KhoiDem), chat: Chat::Phang, muc: h(0x120e1c), nhan: h(0xffb84a), nhan2: h(0xb45fff), chu: chu(P::Vt, 140.0, 0, 0xffffff, 0xffb84a, KC::Vien(0.12, h(0x120e1c))), phu: phu(P::Bvp8, 54.0, 0xffffff, 0xffb84a, KP::Vien(0.18, h(0x120e1c)), 6), chuyen: &[Ch::Den, Ch::Diem], hau: Hau { mep: (h(0x05030c), 0.5), ..HO }, quay: 1.0, nhac: "vu_tru", giong: 4, mac: &[mac(0x1c1a22, "", "", 0, "", 0), mac(0x2a3a4a, "", "", 0, "", 0)], ..G0 },
    Kieu { ma: "a10", repo: 3, ten: "A10 Giấy dựng từng khung", goc: "Paper Stop Motion", ta: "Mô hình giấy bìa, bóng đổ thật, chuyển động giật nhẹ như chụp từng khung. Hợp truyện thiếu nhi, mùa lễ.", chat: Chat::Giay, muc: h(0x3a2c2a), lw: [0.0; 3], giay: h(0xf4ead8), nhan: h(0xe8704a), nhan2: h(0x5a7fb0), troi: |a, b, t| if t { [h(0x4a4a78), h(0x8a7298), h(0xe0a890)] } else { [a.satu(0.5, 0.02).tron(h(0xc8b8c8), 0.2), a.tron(b, 0.5).satu(0.5, 0.0), b.satu(0.5, 0.0).tron(h(0xf4dcc0), 0.35)] }, mau: |c, l, d| if d { h(0xffc868) } else { c.satu(0.62, 0.0).tron(h(0x9a88a8), [0.24, 0.12, 0.06][l]) }, vat: |c| c.satu(0.82, 0.0), ng: KN { da: h(0xf4e8d0), da_toi: Some(h(0xdcc8a8)), mat: MatK::Cham, ma: Some(ha(0xe89070, 0.4)), bong: Some(ha(0x1c1020, 0.5)), vien: Some((h(0xf4e8d0), 0.006)), ao: |c| c.satu(0.75, 0.0), ..kn(0x3a2c2a, 0xf4e8d0, 0.0, 0.022) }, chu: chu(P::Pangolin, 112.0, 0, 0x3a2c2a, 0xd8482a, KC::Giay), phu: phu(P::Pangolin, 60.0, 0xffffff, 0xffd98a, KP::Vien(0.2, h(0x3a2c2a)), 6), vao: Vao::Roi, chuyen: &[Ch::Giay, Ch::Truot], hau: Hau { giay: 0.55, mep: (h(0x1a1024), 0.3), ..HO }, fps: 12.0, nhac: "am_ap", giong: 5, ..G0 },
    // ---- 3. stickman-video-director: nhóm B ----
    Kieu { ma: "b1", repo: 3, ten: "B1 Nét tối giản", goc: "Minimal Line", ta: "Nền trắng, nét đen gọn, một hai màu nhạt. Hợp nói ý kiến, chuyện làm việc.", chat: Chat::But, nen: Nen::Giay, muc: h(0x141414), lw: [3.4; 3], giay: h(0xfcfcfc), nhan: h(0xa8d4e8), nhan2: h(0xe8583a), vat: |c| c.satu(0.55, 0.1).tron(TRANG, 0.3), ng: KN { da: TRANG, da_toi: None, mat: MatK::Cham, than: Than::Que, ma: None, toi: 0.0, bong: None, run: 0.0016, ..kn(0x141414, 0xffffff, 0.013, 0.017) }, chu: Chu { trai: true, ..chu(P::Patrick, 112.0, 1, 0x141414, 0xe8583a, KC::Tran) }, phu: phu(P::Patrick, 60.0, 0x4a4a4a, 0x141414, KP::Tran, 7), vao: Vao::Ve, chuyen: &[Ch::Cat, Ch::Truot], hau: HO, fps: 12.0, run: 1.4, quay: 0.3, nhac: "lofi", giong: 0, mac: &[mac(0xa8d4e8, "", "mot_soi", 0x141414, "", 0), mac(0xf0c0a8, "", "dai", 0x141414, "", 0)], ..G0 },
    Kieu { ma: "b2", repo: 3, ten: "B2 Vẽ tay kem và xanh đêm", goc: "Colourful Hand-drawn", ta: "Nền kem hoặc xanh đêm, nét mảnh, màu đất nung. Hợp chuyện thời gian, thói quen.", chat: Chat::But, nen: Nen::Giay, muc: h(0x3a3230), lw: [2.4; 3], giay: h(0xf2ece2), nhan: h(0xc8704a), nhan2: h(0x27313d), vat: |c| gan(c, &[0xc8704a, 0x27313d, 0xe8d8b8, 0x7a9a90, 0xf6f0e4, 0x8a7a5a], 0.6), ng: KN { da: h(0xfbf7ee), da_toi: None, mat: MatK::Cham, ma: None, toi: 0.0, bong: None, run: 0.0014, ao: |c| gan(c, &[0xc8704a, 0x7a9a90, 0xe0c080, 0x5a7a94], 0.65), ..kn(0x3a3230, 0xfbf7ee, 0.009, 0.014) }, chu: chu(P::Pangolin, 116.0, 1, 0x3a3230, 0xc8704a, KC::Tran), phu: phu(P::Bvp8, 54.0, 0x3a3230, 0xc8704a, KP::Hop(h(0xfcf8dc)), 6), vao: Vao::Ve, chuyen: &[Ch::Mo, Ch::Truot], hau: Hau { giay: 0.35, ..HO }, fps: 12.0, run: 1.2, quay: 0.4, nhac: "lofi", giong: 4, ..G0 },
    Kieu { ma: "b3", repo: 3, ten: "B3 Tivi cũ nền đen", goc: "Retro TV", ta: "Nền đen, người trắng không mặt phát sáng, vạch quét tivi, đỏ cảnh báo. Hợp quy tắc rùng rợn, chuyện lạ.", chat: Chat::Bong, nen: Nen::Toi, muc: h(0xeef2f2), lw: [0.0; 3], giay: h(0x050607), nhan: h(0xe5202c), nhan2: h(0x8a9296), vat: |c| if c.r > 0.72 && c.g < 0.45 && c.b < 0.45 { h(0xe5202c) } else { xam(c, h(0x3a4144), h(0xf4f8f8)) }, ng: KN { mat: MatK::Khong, da: h(0xf2f6f6), da_toi: Some(h(0xc2cccc)), than: Than::Ao, ao: |_| h(0xe8eeee), to: |c| xam(c, h(0x4a5254), h(0xffffff)), toc: |_| h(0xd8e0e0), ma: None, toi: 0.12, bong: Some(ha(0xffffff, 0.1)), ..kn(0xf2f6f6, 0xf2f6f6, 0.0, 0.05) }, chu: chu(P::Bvp9, 100.0, 1, 0xf4f8f8, 0xe5202c, KC::Phat(ha(0xdfe8ff, 0.35))), phu: PhuDe { hoa: 1, ..phu(P::Bvp8, 52.0, 0xf4f8f8, 0xe5202c, KP::Tran, 6) }, vao: Vao::Mo, chuyen: &[Ch::Nhieu, Ch::Den, Ch::Cat], hau: Hau { quet: 0.3, hat: 0.1, vien: Vien::Goc, mep: (DEN, 0.6), ..HO }, fps: 24.0, quay: 0.3, nhac: "rung_ron", giong: 1, ..G0 },
    Kieu { ma: "b4", repo: 3, ten: "B4 Sinh tồn giật gân", goc: "Survival Thriller", ta: "Truyện tranh lúc chập tối, bóng xanh đậm, số đỏ đếm ngược. Hợp chuyện nghẹt thở, đếm giờ.", chat: Chat::Truyen, muc: h(0x0b0d18), lw: [2.0, 4.0, 5.4], nhan: h(0xff2f2f), nhan2: h(0xffb84a), troi: |_, _, t| if t { [h(0x141c3a), h(0x2c3a6a), h(0x5a5a8a)] } else { [h(0x2f3f7a), h(0x6a6fae), h(0xe8a890)] }, mau: |c, l, d| if d { h(0xffc868) } else { c.satu(0.6, -0.12).tron(h(0x28346a), [0.5, 0.42, 0.38][l]) }, vat: |c| c.satu(0.85, -0.04).tron(h(0x3a4680), 0.12), ng: KN { da: h(0xf4ecd8), da_toi: Some(h(0xb8b0c0)), than: Than::Que, gang: Some(TRANG), ma: None, bong: Some(ha(0x05061a, 0.5)), ..kn(0x0b0d18, 0xf4ecd8, 0.017, 0.03) }, chu: chu(P::Anton, 126.0, 1, 0xffffff, 0xff3b3b, KC::Vien(0.16, h(0x0b0d18))), phu: phu(P::Bvp8, 56.0, 0xffffff, 0xffb84a, KP::Vien(0.2, h(0x0b0d18)), 6), chuyen: &[Ch::Cat, Ch::Den, Ch::Nhieu], hau: Hau { mep: (h(0x04051a), 0.5), hat: 0.04, ..HO }, fps: 24.0, quay: 1.4, nhac: "hoi_hop", giong: 3, ..G0 },
    Kieu { ma: "b5", repo: 3, ten: "B5 Người dẫn góc màn hình", goc: "Avatar Explainer", ta: "Nền kem, người dẫn nói ở góc phải, tựa đen đỏ. Hợp nhận xét, giải thích, đánh giá.", chat: Chat::Muc, nen: Nen::Rieng(R::Dai), muc: h(0x171413), lw: [3.0; 3], giay: h(0xece8e0), nhan: h(0xd8322a), nhan2: h(0x171413), ng: KN { da: TRANG, da_toi: None, ma: None, toi: 0.0, ..kn(0x171413, 0xffffff, 0.017, 0.03) }, chu: Chu { trai: true, ..chu(P::Anton, 122.0, 1, 0x171413, 0xd8322a, KC::Gach) }, phu: phu(P::Bvp9, 58.0, 0x171413, 0xd8322a, KP::Tran, 4), chuyen: &[Ch::Truot, Ch::Cat], hau: Hau { giay: 0.3, ..HO }, quay: 0.4, nhac: "hien_dai", giong: 6, ..G0 },
    Kieu { ma: "b6", repo: 3, ten: "B6 Hài đầu to", goc: "Meme", ta: "Đầu to cận mặt, nền mờ, phụ đề viền đậm. Hợp tiểu phẩm, chuyện quê, chuyện công sở.", chat: Chat::Truyen, muc: h(0x171013), lw: [1.6, 3.0, 5.0], nhan: h(0xffe04a), nhan2: h(0xff5a4a), mau: |c, l, _| c.satu(1.08, 0.0).tron(h(0xc8dce8), [0.2, 0.08, 0.0][l]), ng: KN { da: h(0xfaf4ec), dau: 1.32, ..kn(0x171013, 0xfaf4ec, 0.016, 0.026) }, chu: chu(P::Bvp9, 116.0, 0, 0xffffff, 0xffe04a, KC::Vien(0.24, h(0x171013))), phu: phu(P::Bvp9, 70.0, 0xffffff, 0xffe04a, KP::Vien(0.26, h(0x171013)), 4), chuyen: &[Ch::Phong, Ch::Cat, Ch::Trang], hau: HO, quay: 1.8, nhac: "vui", giong: 6, ..G0 },
    Kieu { ma: "b7", repo: 3, ten: "B7 Sân khấu điểm ảnh", goc: "Pixel Theater", ta: "Người xương điểm ảnh, màu xanh đêm và cam gạch, khung như game cũ. Hợp chuyện kỳ quặc, trò chơi.", chat: Chat::Phang, muc: h(0x1a1c2c), lw: [0.0; 3], nhan: h(0x73eff7), nhan2: h(0xffcd75), troi: |_, _, _| [h(0x1a1c2c), h(0x29366f), h(0x3b3f7a)], mau: |c, l, d| if d { h(0xffcd75) } else { c.satu(0.8, -0.08).tron(h(0x29366f), [0.55, 0.35, 0.28][l]) }, ng: KN { da: h(0xf4f4f4), da_toi: Some(h(0x94b0c2)), ma: None, toi: 0.2, ..kn(0x1a1c2c, 0xf4f4f4, 0.0, 0.045) }, chu: chu(P::Vt, 140.0, 1, 0xf4f4f4, 0x73eff7, KC::Hop(h(0x1a1c2c), h(0x73eff7))), phu: PhuDe { hoa: 1, ..phu(P::Vt, 80.0, 0xf4f4f4, 0xffcd75, KP::Hop(h(0x1a1c2c)), 5) }, vao: Vao::Diem, chuyen: &[Ch::Diem, Ch::Cat], hau: Hau { diem: 1, ..HO }, fps: 12.0, quay: 0.8, nhac: "game_8bit", giong: 0, ..G0 },
    Kieu { ma: "b8", repo: 3, ten: "B8 Thần thoại Hy Lạp", goc: "Greek Mythology", ta: "Cột đá, hoàng hôn, nét nâu đậm, phụ đề có chân. Hợp thần thoại, bi kịch, cổ tích.", chat: Chat::Truyen, muc: h(0x26140e), lw: [1.8, 3.8, 5.0], nhan: h(0xe8a848), nhan2: h(0xb83a2a), troi: |_, _, t| if t { [h(0x1a2238), h(0x4a3a5a), h(0xa85a4a)] } else { [h(0x4a5a8a), h(0xc87a6a), h(0xf4b868)] }, mau: |c, l, d| if d { h(0xffc868) } else { gan(c, &[0x3a5a5a, 0x8a4a2c, 0xb8864a, 0x5a3a34, 0x6a7a6a], 0.55).satu(1.0, [-0.02, -0.08, -0.12][l]) }, vat: |c| c.satu(0.9, 0.0).tron(h(0xc87a3a), 0.12), ng: KN { da: h(0xf4d8b4), da_toi: Some(h(0xd0a47c)), ma: None, ao: |c| c.satu(0.7, 0.05).tron(h(0xf0dcb0), 0.35), ..kn(0x26140e, 0xf4d8b4, 0.017, 0.03) }, chu: chu(P::Playfair, 108.0, 0, 0xfff0d0, 0xf4b848, KC::Vien(0.14, h(0x26140e))), phu: phu(P::Lora, 54.0, 0xfff4e0, 0, KP::Vien(0.14, h(0x26140e)), 6), chuyen: &[Ch::Mo, Ch::Den, Ch::Truot], hau: Hau { mep: (h(0x1a0a06), 0.45), giay: 0.25, ..HO }, fps: 24.0, nhac: "hung_trang", giong: 1, mac: &[mac(0xf0e6cc, "vay", "xoan", 0x8a4a1c, "vuong_mien", 0), mac(0xc85a3a, "vay", "dai", 0x5a2c14, "", 0), mac(0x6a7a9a, "vay", "xoan", 0x3a2418, "", 0)], ..G0 },
    Kieu { ma: "b9", repo: 3, ten: "B9 Bảng trắng", goc: "Whiteboard", ta: "Bút lông vẽ dần trên bảng trắng, con trỏ kéo từng hình. Hợp dạy học, trình bày ý.", chat: Chat::But, nen: Nen::Rieng(R::BangTrang), muc: h(0x22262b), lw: [5.0; 3], giay: h(0xfbfcfd), nhan: h(0x2f7be0), nhan2: h(0xe0443a), vat: |c| c.satu(1.0, 0.05).tron(TRANG, 0.28), ng: KN { da: TRANG, da_toi: None, than: Than::Que, mat: MatK::Cham, ma: None, toi: 0.0, bong: None, run: 0.002, ..kn(0x22262b, 0xffffff, 0.016, 0.02) }, chu: chu(P::Patrick, 116.0, 0, 0x22262b, 0x2f7be0, KC::Gach), phu: phu(P::Bvp6, 52.0, 0x22262b, 0x2f7be0, KP::Tran, 7), vao: Vao::Ve, chuyen: &[Ch::Quet, Ch::Cat], hau: HO, fps: 24.0, run: 1.6, quay: 0.3, nhac: "lofi", giong: 7, ..G0 },
    Kieu { ma: "b10", repo: 3, ten: "B10 Lát cắt đời thường", goc: "Slice of Life", ta: "Đêm lạnh ngoài trời, ánh đèn ấm trong nhà, màu hồng gạch và xanh ngọc. Hợp chuyện tình cảm, đô thị.", chat: Chat::Mem, muc: h(0x3a2a3a), lw: [1.2, 2.6, 3.4], nhan: h(0xffb870), nhan2: h(0x5fa89a), troi: |_, _, t| if t { [h(0x2a2c52), h(0x4a4a7a), h(0x8a6a8a)] } else { [h(0x7a8ab8), h(0xd8a8a8), h(0xf8d0a0)] }, mau: |c, l, d| if d { h(0xffc880) } else { c.satu(0.72, 0.0).tron(h(0xc88a90), [0.32, 0.22, 0.16][l]) }, vat: |c| c.satu(0.88, 0.0).tron(h(0xe8a890), 0.1), ng: KN { da: h(0xfbeee2), da_toi: Some(h(0xe8c8bc)), ma: Some(ha(0xf08078, 0.45)), ..kn(0x3a2a3a, 0xfbeee2, 0.012, 0.024) }, chu: chu(P::Nunito, 104.0, 0, 0xffffff, 0xffd0a0, KC::Vien(0.18, h(0x3a2a3a))), phu: phu(P::Nunito, 60.0, 0xffffff, 0xffd0a0, KP::Vien(0.24, h(0x3a2a3a)), 6), chuyen: &[Ch::Mo, Ch::Truot], hau: Hau { giay: 0.35, am: Some((h(0xffb080), 0.06)), ..HO }, fps: 24.0, nhac: "lofi", giong: 5, ..G0 },
    // ---- 4. animate ----
    Kieu { ma: "cat_giay", repo: 4, ten: "Cắt giấy", goc: "cut-paper", ta: "Mảnh giấy xé viền trắng, có bóng, chữ trên mẩu giấy dán. Hợp mọi chủ đề, nhìn thủ công.", chat: Chat::Giay, muc: h(0x2a2522), lw: [0.0; 3], giay: h(0xfbf7ec), nhan: h(0xffd93b), nhan2: h(0xe0563f), troi: |a, b, _| [a.satu(0.5, 0.02), a.tron(b, 0.5).satu(0.5, 0.01), b.satu(0.5, 0.0)], mau: |c, _, _| c.satu(0.74, -0.02), vat: |c| c.satu(0.85, 0.0), ng: KN { da: h(0xfbf6ea), da_toi: Some(h(0xe6dcc8)), vien: Some((h(0xfdf9ef), 0.017)), ma: Some(ha(0xe65a46, 0.35)), bong: Some(ha(0x28190f, 0.45)), ao: |c| c.satu(0.82, 0.0), ..kn(0x2a2522, 0xfbf6ea, 0.012, 0.028) }, chu: chu(P::Lora, 104.0, 0, 0x241f1c, 0x241f1c, KC::Giay), phu: phu(P::Bvp8, 58.0, 0x241f1c, 0, KP::Giay(h(0xffd93b)), 5), vao: Vao::Roi, chuyen: &[Ch::Giay, Ch::Truot], hau: HO_GIAY, fps: 12.0, nhac: "vui", giong: 5, ..G0 },
    Kieu { ma: "gach_cheo", repo: 4, ten: "Gạch bút sắt", goc: "crosshatch", ta: "Nét gạch chéo như tranh in sách, màu ấm trên giấy. Hợp chuyện nghề, đồ vật, ấm cúng.", chat: Chat::Gach, muc: h(0x2c211b), lw: [1.6, 2.8, 3.4], giay: h(0xf0e2c4), nhan: h(0xe0a03a), nhan2: h(0x2f8f85), troi: |a, b, t| if t { [a.satu(0.6, 0.05).tron(h(0x5a5068), 0.3), b.tron(h(0x8a7a80), 0.4), b.tron(h(0xd8b890), 0.4)] } else { [h(0xefe0bf), h(0xf4e8cc), b.satu(0.4, 0.0).tron(h(0xf4e6c4), 0.65)] }, mau: |c, l, _| c.satu(0.66, 0.0).tron(h(0xe8d0a0), [0.4, 0.26, 0.2][l]), vat: |c| c.satu(0.75, 0.0).tron(h(0xe8d0a0), 0.18), ng: KN { da: h(0xfaf0da), da_toi: None, trang: h(0xfaf0da), ma: Some(ha(0xe08a60, 0.35)), toi: 0.0, ao: |c| c.satu(0.7, 0.0).tron(h(0xe8d0a0), 0.16), phu: Phu::Chi, ..kn(0x2c211b, 0xfaf0da, 0.013, 0.024) }, chu: chu(P::Patrick, 116.0, 0, 0x2c211b, 0xb0502a, KC::Hop(h(0xf6e9a0), h(0x2c211b))), phu: phu(P::Patrick, 62.0, 0x2c211b, 0xb0502a, KP::Hop(h(0xfaf2de)), 6), chuyen: &[Ch::Mo, Ch::Truot], hau: Hau { giay: 0.7, ..HO }, fps: 12.0, run: 1.2, nhac: "am_ap", giong: 4, ..G0 },
    Kieu { ma: "riso", repo: 4, ten: "In riso ba màu", goc: "riso", ta: "Ba màu mực xanh, hồng, vàng in chấm, lệch nhẹ. Hợp video vui, âm nhạc, mùa hè.", chat: Chat::Phang, muc: h(0x2b2a6a), lw: [0.0, 2.6, 3.6], giay: h(0xf2ece3), nhan: h(0xffd800), nhan2: h(0xff48b0), mau: |c, l, _| c.satu(1.2, [0.08, 0.02, 0.0][l]), vat: |c| c.satu(1.25, 0.0), ng: KN { da: h(0xfdf6ea), da_toi: None, ma: Some(ha(0xff48b0, 0.6)), toi: 0.24, bong: Some(ha(0x2b2a6a, 0.35)), ao: |c| c.satu(1.3, 0.0), ..kn(0x2b2a6a, 0xfdf6ea, 0.016, 0.034) }, chu: chu(P::Paytone, 104.0, 0, 0x2b2a8a, 0xe0217a, KC::Hop(h(0xffe21f), h(0xff48b0))), phu: phu(P::Paytone, 56.0, 0x2b2a8a, 0xe0217a, KP::Hop(h(0xfdf8ee)), 5), chuyen: &[Ch::Truot, Ch::Cat], hau: Hau { riso: true, giay: 0.4, ..HO }, fps: 12.0, nhac: "vui", giong: 6, ..G0 },
    Kieu { ma: "so_tay", repo: 4, ten: "Sổ tay phác thảo", goc: "sketchbook", ta: "Trang sổ lò xo, nét chì, tô màu nhẹ, có sao và mũi tên nháp. Hợp chuyện ý tưởng, học tập.", chat: Chat::Chi, nen: Nen::Rieng(R::SoTay), muc: h(0x33302c), lw: [2.6; 3], giay: h(0xe3d9c6), nhan: h(0xe8c23a), nhan2: h(0xd0503a), vat: |c| c.satu(0.85, 0.02), ng: KN { da: h(0xf0e8d6), da_toi: None, ma: Some(ha(0xe07060, 0.4)), toi: 0.0, bong: None, phu: Phu::Chi, run: 0.0024, trang: h(0xf8f2e4), ..kn(0x33302c, 0xf0e8d6, 0.012, 0.016) }, chu: chu(P::Patrick, 116.0, 0, 0x33302c, 0xd0503a, KC::To), phu: phu(P::Patrick, 64.0, 0x33302c, 0, KP::Tran, 6), vao: Vao::Ve, chuyen: &[Ch::Giay, Ch::Truot], hau: Hau { giay: 0.8, ..HO }, fps: 12.0, run: 2.0, quay: 0.4, nhac: "am_ap", giong: 5, ..G0 },
    Kieu { ma: "toan", repo: 4, ten: "Bảng toán chuyển động", goc: "math", ta: "Nền gần đen, lưới xanh, công thức và đồ thị tự vẽ. Hợp dạy toán, lý, logic.", chat: Chat::Net, nen: Nen::Rieng(R::Toan), muc: h(0xece6e2), lw: [2.6; 3], giay: h(0x0e0e10), nhan: h(0xf4d345), nhan2: h(0x58c4dd), vat: |c| c.satu(1.0, 0.08), ng: KN { da: h(0x58c4dd), da_toi: Some(h(0x3a9ab0)), muc_mat: h(0x0e0e10), ma: None, than: Than::Mot, bong: None, ..kn(0x58c4dd, 0x58c4dd, 0.0, 0.034) }, chu: chu(P::Lora, 100.0, 0, 0xffffff, 0xf4d345, KC::Tran), phu: phu(P::Lora, 54.0, 0xffffff, 0xf4d345, KP::Hop(h(0x000000)), 6), vao: Vao::Ve, chuyen: &[Ch::Mo, Ch::Den], hau: HO, quay: 0.2, nhac: "to_mo", giong: 7, ..G0 },
    Kieu { ma: "dang_truc", repo: 4, ten: "Khối nét mảnh", goc: "isometric", ta: "Vật thể dựng góc chéo bằng nét xám mảnh trên nền trắng. Hợp công nghệ, quy trình, sang và yên.", chat: Chat::Net, nen: Nen::Rieng(R::DangTruc), muc: h(0x8f8f98), lw: [1.6; 3], giay: h(0xffffff), nhan: h(0x232327), nhan2: h(0xc8c8d0), vat: |_| TRANG, ng: KN { da: TRANG, da_toi: None, mat: MatK::Cham, than: Than::Ao, ma: None, toi: 0.0, bong: None, ao: |_| TRANG, to: |_| TRANG, toc: |_| h(0xf0f0f3), mieng: h(0x8f8f98), luoi: TRANG, ..kn(0x6a6a74, 0xffffff, 0.007, 0.009) }, chu: chu(P::Bvp4, 62.0, 2, 0x232327, 0x232327, KC::Tran), phu: PhuDe { hoa: 2, ..phu(P::Bvp4, 46.0, 0x5a5a62, 0x232327, KP::Tran, 7) }, vao: Vao::Ve, chuyen: &[Ch::Mo], hau: HO, quay: 0.3, nhac: "hien_dai", giong: 0, ..G0 },
    Kieu { ma: "pixel", repo: 4, ten: "Điểm ảnh 8-bit", goc: "pixel", ta: "Cảnh điểm ảnh, điểm số, đồng xu như máy game cũ. Hợp chuyện công nghệ, trò chơi, thử thách.", chat: Chat::Phang, muc: h(0x140f28), lw: [0.0, 0.0, 4.0], nhan: h(0xffd23a), nhan2: h(0x5ad8ff), troi: |a, b, t| if t { [h(0x140f28), h(0x2a1c52), h(0x4a2c7a)] } else { [a.satu(1.0, -0.04), a.tron(b, 0.5), b] }, mau: |c, l, d| if d { h(0xffd23a) } else { c.satu(1.1, 0.0).tron(h(0x3a2c78), [0.3, 0.12, 0.04][l]) }, vat: |c| c.satu(1.15, 0.0), ng: KN { da: h(0xfff1e8), da_toi: Some(h(0xffccaa)), ma: Some(ha(0xff77a8, 0.7)), ..kn(0x140f28, 0xfff1e8, 0.03, 0.045) }, chu: chu(P::Vt, 140.0, 1, 0xffffff, 0xffd23a, KC::Hop(h(0x140f28), h(0xffffff))), phu: PhuDe { hoa: 1, ..phu(P::Vt, 80.0, 0xffffff, 0xffd23a, KP::Hop(h(0x140f28)), 5) }, vao: Vao::Diem, chuyen: &[Ch::Diem, Ch::Truot], hau: Hau { diem: 2, ..HO }, fps: 12.0, nhac: "game_8bit", giong: 6, ..G0 },
    // ---- 5. last30days ----
    Kieu { ma: "tin_30", repo: 5, ten: "30 ngày qua", goc: "last30days", ta: "AI tìm chuyện đang nóng trong 30 ngày rồi có người dẫn kể lại. Hợp xu hướng, tin nhanh, điểm tin vui.", chat: Chat::Muc, muc: h(0x1c1a2c), lw: [0.0, 3.6, 5.0], nhan: h(0xff5a3c), nhan2: h(0x2fb8a8), troi: |a, b, t| if t { [h(0x241c4a), h(0x4a2c6a), h(0xa84a6a)] } else { [h(0xffb23a).tron(a, 0.25), h(0xffd070).tron(b, 0.3), h(0xfff0c8).tron(b, 0.3)] }, mau: |c, l, _| c.satu(1.05, 0.02).tron(h(0xffc860), [0.4, 0.14, 0.06][l]), ng: KN { da: h(0xfff6e8), da_toi: Some(h(0xf0d8c0)), ..kn(0x1c1a2c, 0xfff6e8, 0.017, 0.03) }, chu: chu(P::Paytone, 104.0, 0, 0xffffff, 0xffe04a, KC::Vien(0.2, h(0x1c1a2c))), phu: phu(P::Bvp9, 62.0, 0xffffff, 0xffe04a, KP::Vien(0.22, h(0x1c1a2c)), 4), chuyen: &[Ch::Phong, Ch::Truot, Ch::Trang], hau: HO, quay: 1.2, nhac: "vui", giong: 6, ..G0 },
    // ---- 6. opus-video-skills ----
    Kieu { ma: "chu_dong", repo: 6, ten: "Chữ nhảy theo nhịp", goc: "kinetic-reel", ta: "Chữ to đậm đổi nền đen, kem, xanh chanh, xanh dương từng nhịp. Hợp giới thiệu, thông báo, quảng cáo.", chat: Chat::Phang, nen: Nen::Rieng(R::ChuDong), muc: h(0x0e0f0e), lw: [0.0; 3], giay: h(0xf1eee6), nhan: h(0xddf53d), nhan2: h(0x2f3cff), ng: KN { da: h(0xf1eee6), da_toi: None, mat: MatK::Cham, ma: None, toi: 0.0, bong: None, ..kn(0x0e0f0e, 0xf1eee6, 0.014, 0.036) }, chu: Chu { trai: true, gian: 1.06, ..chu(P::Anton, 200.0, 1, 0xf1eee6, 0xddf53d, KC::Tran) }, phu: phu(P::Mono, 42.0, 0xf1eee6, 0xddf53d, KP::Tran, 6), vao: Vao::Roi, chuyen: &[Ch::Cat, Ch::Truot, Ch::Sap, Ch::Phong], hau: Hau { hat: 0.05, vien: Vien::Goc, ..HO }, quay: 0.4, nhac: "hien_dai", giong: 7, ..G0 },
    Kieu { ma: "mau_nuoc", repo: 6, ten: "Tranh màu nước", goc: "painted-animation", ta: "Màu nước loang tím cam, nét mực rung nhẹ. Hợp chuyện kể, bài hát, thơ.", chat: Chat::Nuoc, muc: h(0x2e2230), lw: [1.8, 2.8, 3.6], giay: h(0xfbf3e4), nhan: h(0xf0a04a), nhan2: h(0x7a5fb0), troi: |a, b, t| if t { [h(0x3a4a86).tron(a, 0.3), h(0x6a6fae).tron(b, 0.35), h(0xb89ac8)] } else { [h(0x8a6ab8).tron(a, 0.34), h(0xd8a0c0).tron(a, 0.2), h(0xf8d8a8)] }, mau: |c, l, d| if d { h(0xffdf8a) } else { c.satu(0.95, 0.02).tron(h(0xfff4e0), [0.3, 0.16, 0.1][l]) }, vat: |c| c.satu(1.0, 0.0).tron(TRANG, 0.12), ng: KN { da: h(0xfffaf0), da_toi: Some(h(0xf0dccb)), ma: Some(ha(0xf06e64, 0.4)), bong: Some(ha(0x5a466e, 0.2)), toi: 0.12, phu: Phu::Nuoc, run: 0.0016, ..kn(0x2e2230, 0xfffaf0, 0.012, 0.022) }, chu: chu(P::Pangolin, 114.0, 0, 0xfffaf0, 0xffd27a, KC::Vien(0.18, h(0x3a2a4a))), phu: phu(P::Pangolin, 62.0, 0xfffaf0, 0xffd27a, KP::Vien(0.24, h(0x3a2a4a)), 6), vao: Vao::Mo, chuyen: &[Ch::Mo, Ch::Tron, Ch::Quet], hau: Hau { giay: 0.85, ..HO }, fps: 12.0, run: 1.6, nhac: "am_ap", giong: 5, ..G0 },
    // ---- 7. video-shotcraft ----
    Kieu { ma: "in_muc", repo: 7, ten: "Giấy mực buổi sáng", goc: "Ink Press", ta: "Giấy ngà, chữ có chân, nhấn màu hổ phách. Hợp giới thiệu sản phẩm, sách, dịch vụ.", chat: Chat::Phang, nen: Nen::Rieng(R::InMuc), muc: h(0x13110f), lw: [0.0; 3], giay: h(0xf2eee6), nhan: h(0xae6700), nhan2: h(0x13110f), vat: |c| c.satu(0.6, -0.02).tron(h(0xd8b888), 0.1), ng: KN { da: h(0xfaf7f2), da_toi: None, mat: MatK::Cham, ma: None, toi: 0.06, ao: |c| c.satu(0.5, 0.0).tron(h(0xae8a5a), 0.25), ..kn(0x13110f, 0xfaf7f2, 0.01, 0.02) }, chu: chu(P::Playfair, 104.0, 0, 0x13110f, 0xae6700, KC::Tran), phu: phu(P::Lora, 50.0, 0x4a443c, 0xae6700, KP::Tran, 7), vao: Vao::Mo, chuyen: &[Ch::Mo, Ch::Truot, Ch::Phong], hau: Hau { giay: 0.6, ..HO }, quay: 0.6, nhac: "am_ap", giong: 2, ..G0 },
    Kieu { ma: "sp_sang", repo: 7, ten: "Quảng cáo nền sáng", goc: "light product shots", ta: "Nền trắng xanh, thẻ nổi, số chạy, máy quay lướt. Hợp giới thiệu app, cửa hàng, dịch vụ.", chat: Chat::Phang, nen: Nen::Rieng(R::SpSang), muc: h(0x101728), lw: [0.0; 3], giay: h(0xf3f7fb), nhan: h(0x2f5bff), nhan2: h(0x12b8a6), ng: KN { da: TRANG, da_toi: Some(h(0xdfe6f2)), mat: MatK::Cham, ma: None, toi: 0.1, bong: Some(ha(0x2a4a8a, 0.18)), ..kn(0x101728, 0xffffff, 0.0, 0.03) }, chu: chu(P::Bvp9, 100.0, 0, 0x101728, 0x2f5bff, KC::Tran), phu: phu(P::Bvp6, 50.0, 0x3a4660, 0x2f5bff, KP::Tran, 7), vao: Vao::Truot, chuyen: &[Ch::Truot, Ch::Phong, Ch::Mo], hau: HO, quay: 0.8, nhac: "hien_dai", giong: 7, ..G0 },
    Kieu { ma: "sp_toi", repo: 7, ten: "Quảng cáo nền tối", goc: "dark product shots", ta: "Nền xanh đen, quầng sáng, chữ trắng gọn. Hợp ra mắt sản phẩm, công nghệ, sự kiện.", chat: Chat::Phang, nen: Nen::Rieng(R::SpToi), muc: h(0x05070f), lw: [0.0; 3], giay: h(0x070b18), nhan: h(0x5f8bff), nhan2: h(0xff7a4a), ng: KN { muc_mat: h(0x05070f), da: h(0xf2f5ff), da_toi: Some(h(0xb8c4e8)), mat: MatK::Cham, ma: None, toi: 0.2, bong: Some(ha(0x3a6aff, 0.25)), ..kn(0x8ba2e6, 0xf2f5ff, 0.0, 0.034) }, chu: chu(P::Bvp9, 100.0, 0, 0xffffff, 0x8fb0ff, KC::Phat(ha(0x3a6aff, 0.5))), phu: phu(P::Bvp6, 50.0, 0xc8d2f0, 0xffffff, KP::Tran, 7), vao: Vao::Truot, chuyen: &[Ch::Phong, Ch::Den, Ch::Truot], hau: Hau { hat: 0.04, mep: (h(0x000208), 0.5), ..HO }, quay: 0.8, nhac: "hien_dai", giong: 1, ..G0 },
];
pub fn lay(ma: &str) -> &'static Kieu {
    KIEU.iter().find(|k| k.ma == ma).unwrap_or(&KIEU[0])
}
/// Tên và lời giới thiệu các repo gốc
pub const REPO: &[(u8, &str, &str, &str, &str)] = &[
    (
        1,
        "claude-animation-skills",
        "artemnovitckii",
        "MIT",
        "15 dạng hoạt hình: người que, cắt dán, phẳng rực màu, khối 3D, bản đồ, biểu đồ…",
    ),
    (
        2,
        "faceless-video-skills",
        "kamalammouri",
        "MIT",
        "Kịch bản và hình cho video không lộ mặt: vì sao, nếu như, sinh tồn, vẽ tay",
    ),
    (
        3,
        "stickman-video-director",
        "doorlessai",
        "MIT",
        "20 kiểu người que, từ đen trắng tới thần thoại, điểm ảnh, tivi cũ",
    ),
    (4, "animate", "cth9191", "MIT", "7 chất liệu: cắt giấy, gạch bút, in riso, sổ tay, toán, khối nét mảnh, điểm ảnh"),
    (5, "last30days-skill", "mvanhorn", "MIT", "Tìm chuyện đang nóng trong 30 ngày qua rồi viết thành kịch bản"),
    (6, "opus-video-skills", "tuzhechen2005", "MIT", "Chữ nhảy theo nhịp và tranh màu nước"),
    (
        7,
        "video-shotcraft",
        "Vincentwei1021",
        "Apache-2.0",
        "Cảnh quay cho video giới thiệu sản phẩm: giấy mực, nền sáng, nền tối",
    ),
    (
        8,
        "awesome-claude-video-skills",
        "zhuyansen",
        "CC0",
        "Chỉ là danh sách link tới các skill khác, không có gì để chạy",
    ),
];
