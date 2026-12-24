//! Nhóm luồng tính. Mỗi mẩu chữ cần vài trăm phép nhân nối nhau, phép nào cũng ngắn hơn một phần nghìn giây, nên các
//! luồng thức chờ sẵn trong lúc AI đang viết, và ngủ hẳn khi viết xong.
use std::{
    cell::UnsafeCell,
    hint::spin_loop,
    sync::{
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::*},
        Arc, Condvar, Mutex,
    },
    thread::{self, JoinHandle},
};

type Viec<'a> = dyn Fn(usize) + Sync + 'a;
/// Bit báo việc đang mở cho luồng khác vào giúp; các bit thấp đếm số luồng đã vào, 32 bit cao là số thứ tự của việc
const MO: u64 = 1 << 31;

struct Chung {
    viec: UnsafeCell<Option<*const Viec<'static>>>,
    so: AtomicUsize,
    ke: AtomicUsize,
    xong: AtomicUsize,
    bang: AtomicU64,
    thuc: AtomicBool,
    tat: AtomicBool,
    hong: AtomicBool,
    khoa: Mutex<()>,
    chuong: Condvar,
}
// Safety: `viec` chỉ được ghi khi không luồng nào đang ở trong việc cũ, xem `Nhom::chay`
unsafe impl Sync for Chung {}
unsafe impl Send for Chung {}

pub struct Nhom {
    c: Arc<Chung>,
    tho: Vec<JoinHandle<()>>,
}

fn lam(c: &Chung, f: &Viec, so: usize) {
    loop {
        let i = c.ke.fetch_add(1, Relaxed);
        if i >= so {
            return;
        }
        f(i);
    }
}
fn cho_mot_chut(dem: &mut u32) {
    *dem += 1;
    if *dem < 4000 {
        spin_loop();
    } else {
        // máy đang bận việc khác thì nhường
        thread::yield_now();
    }
}
fn tho(c: &Chung) {
    let mut da = 0u64;
    let mut dem = 0;
    loop {
        let b = c.bang.load(Acquire);
        if b >> 32 == da {
            if c.tat.load(Relaxed) {
                return;
            }
            if c.thuc.load(Relaxed) {
                cho_mot_chut(&mut dem);
            } else {
                let mut g = c.khoa.lock().unwrap_or_else(|e| e.into_inner());
                while !c.thuc.load(Relaxed) && !c.tat.load(Relaxed) {
                    g = c.chuong.wait(g).unwrap_or_else(|e| e.into_inner());
                }
            }
            continue;
        }
        if b & MO == 0 {
            da = b >> 32;
            continue;
        }
        if c.bang.compare_exchange_weak(b, b + 1, Acquire, Relaxed).is_err() {
            continue;
        }
        (da, dem) = (b >> 32, 0);
        // Safety: đã ghi tên vào việc này nên người giao việc phải chờ tới khi `xong` tăng rồi mới đi tiếp
        let f = unsafe { &*(*c.viec.get()).expect("có việc") };
        let so = c.so.load(Relaxed);
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| lam(c, f, so))).is_err() {
            c.hong.store(true, Relaxed);
        }
        c.xong.fetch_add(1, Release);
    }
}

impl Nhom {
    /// `n` luồng kể cả luồng gọi. `dau` chạy một lần ở đầu mỗi luồng phụ.
    pub fn moi(n: usize, dau: impl Fn() + Send + Sync + 'static) -> std::io::Result<Nhom> {
        let c = Arc::new(Chung {
            viec: UnsafeCell::new(None),
            so: AtomicUsize::new(0),
            ke: AtomicUsize::new(0),
            xong: AtomicUsize::new(0),
            bang: AtomicU64::new(0),
            thuc: AtomicBool::new(false),
            tat: AtomicBool::new(false),
            hong: AtomicBool::new(false),
            khoa: Mutex::new(()),
            chuong: Condvar::new(),
        });
        let dau = Arc::new(dau);
        let mut nhom = Nhom { c: c.clone(), tho: vec![] };
        for i in 1..n {
            let (c, dau) = (c.clone(), dau.clone());
            nhom.tho.push(thread::Builder::new().name(format!("ai-{i}")).spawn(move || {
                dau();
                tho(&c)
            })?);
        }
        Ok(nhom)
    }
    pub fn so(&self) -> usize {
        self.tho.len() + 1
    }
    fn danh_thuc(&self, x: bool) {
        let _g = self.c.khoa.lock().unwrap_or_else(|e| e.into_inner());
        self.c.thuc.store(x, Relaxed);
        self.c.chuong.notify_all();
    }
    /// Các luồng thức chờ sẵn; nhớ gọi `ngu` khi xong
    pub fn thuc(&self) {
        self.danh_thuc(true);
    }
    pub fn ngu(&self) {
        self.danh_thuc(false);
    }
    /// Làm `f(0)` tới `f(so - 1)`, chia cho các luồng. Chỉ một luồng được giao việc tại một lúc.
    pub fn chay(&mut self, so: usize, f: &Viec) {
        if so <= 1 || self.tho.is_empty() {
            return (0..so).for_each(f);
        }
        let c = &*self.c;
        // Safety: tới khi hàm này trả về thì mọi luồng đã vào việc đều đã ra, nên `f` luôn còn sống khi được dùng
        unsafe { *c.viec.get() = Some(std::mem::transmute::<*const Viec, *const Viec<'static>>(f)) };
        c.so.store(so, Relaxed);
        c.ke.store(0, Relaxed);
        c.xong.store(0, Relaxed);
        let thu = ((c.bang.load(Relaxed) >> 32) + 1) & 0xFFFF_FFFF;
        c.bang.store(thu << 32 | MO, Release);
        struct Cho<'a>(&'a Chung);
        impl Drop for Cho<'_> {
            fn drop(&mut self) {
                // đóng cửa, chỉ chờ những luồng đã kịp vào
                let vao = self.0.bang.fetch_and(!MO, AcqRel) & (MO - 1);
                let mut dem = 0;
                while self.0.xong.load(Acquire) as u64 != vao {
                    cho_mot_chut(&mut dem);
                }
            }
        }
        let cho = Cho(c);
        lam(c, f, so);
        drop(cho);
        assert!(!c.hong.load(Relaxed), "một luồng tính bị lỗi");
    }
}
impl Drop for Nhom {
    fn drop(&mut self) {
        self.c.tat.store(true, Relaxed);
        self.danh_thuc(false);
        for t in self.tho.drain(..) {
            let _ = t.join();
        }
    }
}

/// Một vùng nhớ mà nhiều luồng cùng ghi, mỗi luồng ghi vào ô riêng
pub struct Ghi<T>(*mut T, usize);
unsafe impl<T: Send> Sync for Ghi<T> {}
impl<T> Ghi<T> {
    pub fn moi(x: &mut [T]) -> Ghi<T> {
        Ghi(x.as_mut_ptr(), x.len())
    }
    /// # Safety
    /// Không có hai luồng nào cùng lúc mượn hai đoạn chồng lên nhau, và vùng gốc còn sống.
    #[allow(clippy::mut_from_ref)]
    pub unsafe fn doan(&self, a: usize, n: usize) -> &mut [T] {
        assert!(a + n <= self.1);
        unsafe { std::slice::from_raw_parts_mut(self.0.add(a), n) }
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn du_viec() {
        for n in [1, 2, 4, 7] {
            let mut p = Nhom::moi(n, || {}).unwrap();
            assert_eq!(p.so(), n);
            let mut v = vec![0u32; 1000];
            for lan in 1..300u32 {
                let so = (lan as usize * 37) % 1000;
                let g = Ghi::moi(&mut v[..]);
                p.chay(so, &|i| unsafe { g.doan(i, 1)[0] += 1 });
            }
            let dung: Vec<u32> = (0..1000).map(|i| (1..300).filter(|l| (l * 37) % 1000 > i).count() as u32).collect();
            assert_eq!(v, dung, "{n} luồng");
        }
    }
    #[test]
    #[should_panic]
    fn loi_thi_bao() {
        let mut p = Nhom::moi(3, || {}).unwrap();
        p.chay(100, &|i| assert!(i != 50));
    }
}
