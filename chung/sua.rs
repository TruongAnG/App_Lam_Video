//! Trạng thái của app và mọi cách sửa một video: sửa, hoàn tác, hẹn dựng lại, hẹn lưu, dòng thời gian.
//! Phần này giống nhau giữa bản trên trang và bản cài trên máy; vẽ, phát tiếng và lưu tệp thì mỗi bản một kiểu.
use crate::{
    du_lieu as dl,
    may::{Clip, May},
    nen::*,
};
use loi::{canh::*, kieu, loi_van};
use std::rc::Rc;

/// Các ngăn bên trái
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum The {
    NoiDung,
    Canh,
    NhanVat,
    Tieng,
    TroLy,
}
/// Cửa sổ đang mở đè lên trang
#[derive(Clone, PartialEq, Debug, Default)]
pub enum Hop {
    #[default]
    Khong,
    KieuHinh,
    Video,
    Xuat,
    ChonHinh(usize, Option<usize>),
    Nguon,
    ThuAm,
    GiayPhep,
    /// nối AI: chỉ có ở bản cài trên máy
    NoiAi,
    /// cập nhật, dữ liệu trên máy, gỡ app: chỉ có ở bản cài trên máy
    CaiDat,
}
/// Dòng báo ngắn ở góc dưới
#[derive(Clone, PartialEq, Debug)]
pub struct Bao {
    pub so: u32,
    pub loi: bool,
    pub chu: String,
}

/// Mọi tín hiệu mà giao diện nhìn vào
#[derive(Clone, Copy)]
pub struct S {
    pub da: RwSignal<DuAn>,
    pub moc: RwSignal<Vec<Moc>>,
    pub t: RwSignal<f64>,
    pub chay: RwSignal<bool>,
    pub doi_phat: RwSignal<bool>,
    pub san: RwSignal<bool>,
    pub bao: RwSignal<Option<Bao>>,
    /// việc tải lâu: tên việc và phần đã xong 0-1
    pub tai: RwSignal<Option<(String, f64)>>,
    pub giong_ban: RwSignal<u32>,
    pub thu_ban: RwSignal<u32>,
    pub the: RwSignal<The>,
    pub hop: RwSignal<Hop>,
    pub lui: RwSignal<(usize, usize)>,
    /// tiếng đang nghe thử (mã), rỗng là không
    pub nghe: RwSignal<String>,
    pub luu: RwSignal<bool>,
    pub lam: RwSignal<Option<crate::to_ai::Lam>>,
    pub co_ai: RwSignal<crate::ai::CoAi>,
    /// đề bài đang gõ cho video tiếp theo, tách khỏi video đang mở
    pub de: RwSignal<De>,
    /// cảnh đang chọn để sửa
    pub chon: RwSignal<usize>,
    /// các video mẫu của app
    pub mau: RwSignal<Vec<crate::mau::Mau>>,
    /// cuộc trò chuyện với trợ lý
    pub tro: RwSignal<Vec<crate::tro_ly::Tin>>,
    /// video đang làm dở lần trước, để mở lại
    pub do_dang: RwSignal<Option<crate::du_an::Muc>>,
    /// mỗi lần có thêm hình riêng thì tăng một
    pub hinh_ban: RwSignal<u32>,
    /// việc tạo nhân vật đang dở
    pub nv_moi: RwSignal<crate::gd::NvMoi>,
    /// câu đang gõ cho trợ lý, ảnh sắp gửi, có tìm trên mạng không
    pub go: RwSignal<String>,
    pub anh_gui: RwSignal<Vec<String>>,
    pub tim_tl: RwSignal<bool>,
    /// tiến độ lưu video
    pub xuat: RwSignal<Option<crate::xuat::TienDo>>,
}
impl S {
    pub fn moi() -> S {
        S {
            da: RwSignal::new(DuAn::default()),
            moc: RwSignal::new(vec![]),
            t: RwSignal::new(0.0),
            chay: RwSignal::new(false),
            doi_phat: RwSignal::new(false),
            san: RwSignal::new(false),
            bao: RwSignal::new(None),
            tai: RwSignal::new(None),
            giong_ban: RwSignal::new(0),
            thu_ban: RwSignal::new(0),
            the: RwSignal::new(The::NoiDung),
            hop: RwSignal::new(Hop::Khong),
            lui: RwSignal::new((0, 0)),
            nghe: RwSignal::new(String::new()),
            luu: RwSignal::new(true),
            lam: RwSignal::new(None),
            co_ai: RwSignal::new(crate::ai::CoAi::ChuaRo),
            de: RwSignal::new(nho("de_bai").and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()),
            chon: RwSignal::new(0),
            mau: RwSignal::new(vec![]),
            tro: RwSignal::new(vec![]),
            do_dang: RwSignal::new(None),
            hinh_ban: RwSignal::new(0),
            nv_moi: RwSignal::new(Default::default()),
            go: RwSignal::new(String::new()),
            anh_gui: RwSignal::new(vec![]),
            tim_tl: RwSignal::new(false),
            xuat: RwSignal::new(None),
        }
    }
    pub fn dai(&self) -> f64 {
        self.moc.with(|m| m.last().map_or(0.0, |m| (m.dau + m.dai) as f64))
    }
    pub fn canh_luc(&self, t: f64) -> usize {
        self.moc.with(|m| m.iter().rposition(|m| t >= m.dau as f64 - 1e-3).unwrap_or(0))
    }
}

impl May {
    pub fn bao(&self, chu: impl Into<String>) {
        self.bao_(chu.into(), false)
    }
    pub fn loi(&self, chu: impl Into<String>) {
        self.bao_(chu.into(), true)
    }
    fn bao_(&self, chu: String, loi: bool) {
        let so = self.so_bao.get() + 1;
        self.so_bao.set(so);
        self.s.bao.set(Some(Bao { so, loi, chu }));
        let b = self.s.bao;
        spawn_local(async move {
            cho(if loi { 9000 } else { 4500 }).await;
            if b.with_untracked(|x| x.as_ref().is_some_and(|x| x.so == so)) {
                b.set(None);
            }
        });
    }

    // ---------- sửa dự án ----------
    /// Sửa nội dung rồi hẹn cập nhật hình, tiếng và lưu. Sửa lên video mẫu thì thành bản riêng của người dùng.
    pub fn sua(self: &Rc<Self>, f: impl FnOnce(&mut DuAn)) {
        self.s.da.update(|d| {
            f(d);
            if !crate::du_an::cua_toi(&d.ma) {
                d.ma = crate::du_an::ma_moi();
            }
        });
        self.hen_dong_bo(220);
        self.hen_luu();
    }
    /// Đổi vẻ ngoài (kiểu hình, giọng, nhạc, khung): thử trên video mẫu cũng không tạo bản riêng
    pub fn sua_vo(self: &Rc<Self>, f: impl FnOnce(&mut DuAn)) {
        self.s.da.update(f);
        self.hen_dong_bo(120);
        self.hen_luu();
    }
    /// Hẹn lưu và hẹn đọc lại câu vừa sửa
    fn hen_luu(self: &Rc<Self>) {
        self.s.luu.set(false);
        let h = self.hen2.get().wrapping_add(1);
        self.hen2.set(h);
        let me = self.clone();
        spawn_local(async move {
            cho(1400).await;
            if me.hen2.get() != h {
                return;
            }
            let da = me.s.da.get_untracked();
            if me.giong_san(&da.ngu) || da.canh.iter().any(|c| !c.am.is_empty()) {
                let ds = me.chua_doc(&da);
                let ds: Vec<usize> = if me.giong_san(&da.ngu) {
                    ds
                } else {
                    ds.into_iter().filter(|i| !da.canh[*i].am.is_empty()).collect()
                };
                if !ds.is_empty() {
                    let me = me.clone();
                    spawn_local(async move {
                        if let Err(e) = me.doc_canh(ds).await {
                            me.loi(e);
                        }
                    });
                }
            }
            cho(1200).await;
            if me.hen2.get() == h {
                me.luu_du_an().await;
            }
        });
    }
    /// Ghi lại trạng thái hiện tại để có thể hoàn tác
    pub fn nho(&self) {
        let d = self.s.da.get_untracked();
        let mut l = self.lui.borrow_mut();
        if l.0.last() == Some(&d) {
            return;
        }
        l.0.push(d);
        if l.0.len() > 40 {
            l.0.remove(0);
        }
        l.1.clear();
        self.s.lui.set((l.0.len(), 0));
    }
    pub fn hoan_tac(self: &Rc<Self>) {
        self.lui_toi(true)
    }
    pub fn lam_lai(self: &Rc<Self>) {
        self.lui_toi(false)
    }
    fn lui_toi(self: &Rc<Self>, lui: bool) {
        let nay = self.s.da.get_untracked();
        let mut l = self.lui.borrow_mut();
        let (a, b) = &mut *l;
        let (tu, sang) = if lui { (a, b) } else { (b, a) };
        while let Some(d) = tu.pop() {
            if d == nay {
                continue;
            }
            sang.push(nay);
            drop(l);
            let l = self.lui.borrow();
            self.s.lui.set((l.0.len(), l.1.len()));
            drop(l);
            self.s.da.set(d);
            self.s.luu.set(false);
            self.hen_dong_bo(0);
            return;
        }
        self.s.lui.set((l.0.len(), l.1.len()));
    }
    /// Thay cả dự án
    pub fn dat(self: &Rc<Self>, d: DuAn) {
        self.dung();
        self.thu.borrow_mut().clear();
        self.s.thu_ban.update(|x| *x += 1);
        self.s.t.set(0.0);
        self.s.chon.set(0);
        self.s.da.set(d);
        self.hen_dong_bo(0);
    }
    /// Mở một dự án khác: quên các bước hoàn tác của dự án cũ
    pub fn mo_du_an(self: &Rc<Self>, d: DuAn) {
        *self.lui.borrow_mut() = Default::default();
        self.s.lui.set((0, 0));
        self.s.lam.set(None);
        if crate::du_an::cua_toi(&d.ma) {
            ghi_nho("mo_cuoi", &d.ma);
            if !d.de.y.is_empty() || !d.de.tu_lieu.is_empty() {
                self.s.de.set(d.de.clone());
            }
        }
        self.s.luu.set(true);
        // lời thu sẵn và giọng người dùng đưa vào thì mở luôn, không cần bộ giọng
        let san: Vec<usize> = (0..d.canh.len()).filter(|i| !d.canh[*i].am.is_empty()).collect();
        self.dat(d);
        if !san.is_empty() {
            let me = self.clone();
            spawn_local(async move {
                if let Err(e) = me.doc_canh(san).await {
                    me.loi(e);
                }
            });
        }
    }
    /// Sửa đề bài, nhớ lại cho lần mở sau
    pub fn sua_de(&self, f: impl FnOnce(&mut De)) {
        self.s.de.update(f);
        self.s.de.with_untracked(|d| ghi_nho("de_bai", &serde_json::to_string(d).unwrap_or_default()));
    }
    pub fn hen_dong_bo(self: &Rc<Self>, ms: i32) {
        let h = self.hen.get().wrapping_add(1);
        self.hen.set(h);
        let me = self.clone();
        spawn_local(async move {
            if ms > 0 {
                cho(ms).await;
            }
            if me.hen.get() == h {
                me.dong_bo().await;
            }
        });
    }

    // ---------- giọng của từng cảnh ----------
    /// Giọng dùng cho một cảnh: giọng riêng của người nói, rồi giọng chung, rồi giọng hợp kiểu hình
    pub fn giong_canh(&self, da: &DuAn, i: usize) -> &'static dl::GiongDoc {
        let vai = &da.canh[i].vai;
        let rieng = da
            .nhan_vat
            .iter()
            .find(|n| !vai.is_empty() && n.ma == *vai)
            .map(|n| n.giong.as_str())
            .filter(|g| !g.is_empty());
        let ma = rieng.unwrap_or(if da.giong.is_empty() { dl::giong_cua_kieu(&da.kieu, &da.ngu) } else { &da.giong });
        dl::giong(ma, &da.ngu)
    }
    pub fn khoa_giong(&self, da: &DuAn, i: usize) -> Option<String> {
        let c = &da.canh[i];
        if !c.am.is_empty() {
            return Some(format!("am|{}|{}", c.am, c.loi));
        }
        if c.loi.trim().is_empty() {
            return None;
        }
        let g = self.giong_canh(da, i);
        Some(format!("{}|{}|{:.2}|{:.1}|{}", da.ngu, g.ma, da.toc_do, da.cao_do, c.loi.trim()))
    }
    pub fn clip_canh(&self, da: &DuAn, i: usize) -> Option<Rc<Clip>> {
        self.khoa_giong(da, i).and_then(|k| self.clip.borrow().get(&k).cloned())
    }
    /// Dòng thời gian: cảnh đã đọc dùng độ dài thật, chưa đọc thì đoán
    pub fn tinh_moc(&self, da: &DuAn) -> Vec<Moc> {
        let dai: Vec<_> = (0..da.canh.len())
            .map(|i| match self.clip_canh(da, i) {
                Some(c) => (c.dai, c.tu.clone(), c.mieng.clone()),
                None => {
                    let l = da.canh[i].loi.trim();
                    if l.is_empty() {
                        (0.0, vec![], vec![])
                    } else {
                        let d = loi_van::doan_dai(l, &da.ngu, 1.12 * da.toc_do);
                        (d, loi_van::moc_tu(l, &da.ngu, None, d), vec![])
                    }
                }
            })
            .collect();
        dong(da, &dai)
    }
    /// Độ dài các cảnh vừa đổi mà video đang đứng yên: dời kim theo để vẫn ở đúng cảnh đang sửa
    pub fn giu_canh(&self, moi: &[Moc]) {
        if self.s.chay.get_untracked() {
            return;
        }
        let (i, t) = (self.s.chon.get_untracked(), self.s.t.get_untracked() as f32);
        let Some(m) = moi.get(i) else { return };
        let phan = self
            .s
            .moc
            .with_untracked(|cu| cu.get(i).map(|c| (t - c.dau) / c.dai.max(0.01)))
            .filter(|p| (0.0..=1.0).contains(p))
            .unwrap_or(0.7);
        self.s.t.set((m.dau + m.dai * phan.min(0.99)) as f64);
    }
    /// Nhảy tới một thời điểm
    pub fn toi(self: &Rc<Self>, t: f64) {
        let t = t.clamp(0.0, self.s.dai());
        self.s.t.set(t);
        if self.s.chay.get_untracked() {
            let me = self.clone();
            spawn_local(async move { me.phat().await });
        } else {
            self.ve_ngay();
        }
    }
    /// Nhảy tới lúc cảnh đã hiện đủ hình
    pub fn toi_canh(self: &Rc<Self>, i: usize) {
        if let Some(t) =
            self.s.moc.with_untracked(|m| m.get(i).map(|m| (m.dau + (m.dai * 0.7).min(m.dai - 0.1)) as f64))
        {
            self.toi(t);
        }
    }
    /// Đọc giọng cho mọi câu chưa có
    pub fn doc_het(self: &Rc<Self>) {
        let me = self.clone();
        spawn_local(async move {
            let n = me.s.da.with_untracked(|d| d.canh.len());
            if let Err(e) = me.doc_canh((0..n).collect()).await {
                me.loi(e);
            }
        });
    }
    /// Dựng ngay từ lời có sẵn: tách câu, tự khớp hình theo từ, không cần AI
    pub fn dung_nhanh(self: &Rc<Self>) {
        let de = self.s.de.get_untracked();
        let bai = if de.tu_lieu.trim().is_empty() { de.y.clone() } else { de.tu_lieu.clone() };
        let mut canh = loi_van::dung_san(&bai, &loi_van::Tra::moi());
        if canh.is_empty() {
            return;
        }
        canh.truncate(120);
        let mut d = crate::muc::moi_tu(&self.s.da.get_untracked(), &de, true);
        d.ten = if de.y.trim().is_empty() {
            loi_van::ten_video(&bai)
        } else {
            de.y.trim().chars().take(60).collect()
        };
        d.canh = canh;
        d.nhac = kieu::lay(&d.kieu).nhac.into();
        d.dinh_dang = de.dinh_dang.clone();
        ghi_nho("mo_cuoi", &d.ma);
        self.nho();
        self.dat(d);
        self.sua(|_| {});
        self.s.the.set(The::Canh);
        self.bao("Đã dựng xong bản đầu. Xem từng cảnh, đổi hình hoặc lời nếu chưa ưng");
        self.doc_het();
    }
}
/// Video có chữ Hán thì phải nạp thêm phông
pub fn co_han(da: &DuAn) -> bool {
    let h = |s: &str| s.chars().any(|c| ('\u{3000}'..='\u{9fff}').contains(&c));
    da.canh.iter().any(|c| h(&c.loi) || h(&c.chu) || h(&c.nhan) || c.hinh.iter().any(|x| h(&x.chu))) || h(&da.ten)
}
