//! Loa và micro. Một luồng riêng giữ thiết bị, vì mở loa bluetooth có khi mất cả giây.
//! Máy không có loa thì đồng hồ vẫn chạy, hình vẫn phát bình thường.
use futures_channel::oneshot;
use std::{
    sync::{
        atomic::{AtomicU64, Ordering::*},
        mpsc, Arc, Mutex, MutexGuard,
    },
    time::Instant,
};
use tieng::HZ;

#[cfg(windows)]
use std::sync::atomic::AtomicBool;

/// Hai kênh trái phải, hoặc một kênh cho cả hai tai
pub type Song = Arc<Vec<Vec<f32>>>;

fn khoa<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
/// Đồng hồ của lần phát hiện tại
#[cfg_attr(not(windows), allow(dead_code))]
struct Phat {
    song: Song,
    /// vị trí đang phát, tính bằng mẫu của `song`
    vi: f64,
    /// lúc phần tiếng gần nhất được giao cho loa, vị trí của nó, và độ trễ của loa (giây)
    moc: (Instant, f64, f64),
    /// đang có loa thật; không thì đồng hồ tự chạy
    loa: bool,
}
#[derive(Default)]
struct Chung {
    phat: Mutex<Option<Phat>>,
    /// số của lần phát, để tiếng cũ không chen vào lần mới
    luot: AtomicU64,
}
enum Lenh {
    Phat(oneshot::Sender<bool>),
    Dung,
}
/// Cái loa của app
pub struct Loa {
    c: Arc<Chung>,
    g: mpsc::Sender<Lenh>,
}
impl Default for Loa {
    fn default() -> Loa {
        let c: Arc<Chung> = Default::default();
        let (g, n) = mpsc::channel();
        let c2 = c.clone();
        let _ = std::thread::Builder::new().name("loa".into()).spawn(move || luong_loa(&c2, &n));
        Loa { c, g }
    }
}
impl Loa {
    /// Phát từ giây `tu`. Trả về false nếu máy không có loa, khi đó chỉ có đồng hồ chạy.
    pub async fn phat(&self, song: Song, tu: f64) -> bool {
        self.dung();
        let vi = tu.max(0.0) * HZ as f64;
        *khoa(&self.c.phat) = Some(Phat { song, vi, moc: (Instant::now(), vi, 0.0), loa: true });
        let (g, n) = oneshot::channel();
        let co = self.g.send(Lenh::Phat(g)).is_ok() && n.await.unwrap_or(false);
        if let Some(p) = khoa(&self.c.phat).as_mut() {
            p.loa = co;
            if !co {
                p.moc = (Instant::now(), vi, 0.0);
            }
        }
        co
    }
    pub fn dung(&self) {
        self.c.luot.fetch_add(1, AcqRel);
        if khoa(&self.c.phat).take().is_some() {
            let _ = self.g.send(Lenh::Dung);
        }
    }
    /// Giây đang nghe thấy
    pub fn luc(&self) -> f64 {
        khoa(&self.c.phat).as_ref().map_or(0.0, |p| {
            let (luc, vi, tre) = p.moc;
            // loa im quá nửa giây là đã hỏng hoặc bị rút, để đồng hồ tự chạy tiếp từ đó
            let qua = luc.elapsed().as_secs_f64();
            (vi / HZ as f64 + qua - tre).max(0.0)
        })
    }
    /// Đã phát hết chưa
    pub fn het(&self) -> bool {
        let dai = khoa(&self.c.phat).as_ref().map_or(0.0, |p| p.song.first().map_or(0, Vec::len) as f64 / HZ as f64);
        self.luc() >= dai
    }
}
/// Đổ tiếng vào một khúc `ra` gồm `kenh` kênh xen kẽ, đổi tần số mẫu bằng nội suy bậc ba
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
fn do_tieng(p: &mut Phat, ra: &mut [f32], kenh: usize, hz: u32) {
    let buoc = HZ as f64 / hz.max(1) as f64;
    let (a, b) = (&p.song[0], p.song.last().unwrap_or(&p.song[0]));
    let mau = |x: &[f32], vi: f64| {
        let i = vi as usize;
        let t = (vi - i as f64) as f32;
        let l = |k: isize| usize::try_from(i as isize + k).ok().and_then(|k| x.get(k)).copied().unwrap_or(0.0);
        let (y0, y1, y2, y3) = (l(-1), l(0), l(1), l(2));
        let (c1, c2) = (0.5 * (y2 - y0), y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3);
        ((0.5 * (y3 - y0) + 1.5 * (y1 - y2)) * t + c2) * t * t + c1 * t + y1
    };
    for k in ra.chunks_mut(kenh.max(1)) {
        let (x, y) = (mau(a, p.vi), mau(b, p.vi));
        p.vi += buoc;
        match k {
            [m] => *m = (x + y) * 0.5,
            [t, f, con @ ..] => {
                (*t, *f) = (x, y);
                con.fill(0.0);
            }
            [] => {}
        }
    }
}

#[cfg(windows)]
mod that {
    use super::*;
    use cpal::{
        traits::{DeviceTrait, HostTrait, StreamTrait},
        FromSample, SampleFormat, SizedSample, Stream, StreamConfig,
    };
    use std::time::Duration;

    fn mo<T: SizedSample + FromSample<f32>>(
        d: &cpal::Device,
        c: StreamConfig,
        ch: Arc<Chung>,
        luot: u64,
        hong: Arc<AtomicBool>,
    ) -> Option<Stream> {
        let (hz, kenh) = (c.sample_rate, c.channels as usize);
        let mut tam: Vec<f32> = vec![];
        let s = d.build_output_stream(
            c,
            move |ra: &mut [T], tin: &cpal::OutputCallbackInfo| {
                tam.clear();
                tam.resize(ra.len(), 0.0);
                if ch.luot.load(Acquire) == luot {
                    if let Some(p) = khoa(&ch.phat).as_mut() {
                        let moc = tin.timestamp();
                        let tre = moc.playback.checked_duration_since(moc.callback).unwrap_or_default();
                        p.moc = (Instant::now(), p.vi, tre.as_secs_f64().min(0.4));
                        do_tieng(p, &mut tam, kenh, hz);
                    }
                }
                for (r, t) in ra.iter_mut().zip(&tam) {
                    *r = T::from_sample(*t);
                }
            },
            move |e| {
                if !matches!(e.kind(), cpal::ErrorKind::Xrun | cpal::ErrorKind::RealtimeDenied) {
                    hong.store(true, Release)
                }
            },
            Some(Duration::from_secs(2)),
        );
        s.ok()
    }
    /// Mở loa mặc định của máy
    pub fn mo_loa(ch: &Arc<Chung>, hong: &Arc<AtomicBool>) -> Option<Stream> {
        let d = cpal::default_host().default_output_device()?;
        let c = d.default_output_config().ok()?;
        let luot = ch.luot.load(Acquire);
        let cau: StreamConfig = c.clone().into();
        let (a, b) = (ch.clone(), hong.clone());
        let s = match c.sample_format() {
            SampleFormat::F32 => mo::<f32>(&d, cau, a, luot, b),
            SampleFormat::I16 => mo::<i16>(&d, cau, a, luot, b),
            SampleFormat::I32 => mo::<i32>(&d, cau, a, luot, b),
            SampleFormat::U8 => mo::<u8>(&d, cau, a, luot, b),
            _ => None,
        }?;
        s.play().ok()?;
        Some(s)
    }
    /// Mở micro mặc định; tiếng thu được gộp thành một kênh
    pub fn mo_mic(thu: &Arc<Mutex<Thu>>) -> Result<Stream, String> {
        let d = cpal::default_host().default_input_device().ok_or("Máy này không có micro nào đang cắm")?;
        let khong = |e: cpal::Error| match e.kind() {
            cpal::ErrorKind::PermissionDenied => "Windows đang chặn micro. Mở Cài đặt của Windows, vào Quyền riêng tư và bảo mật, chọn Micrô, bật «Cho phép ứng dụng trên máy tính truy cập micrô» rồi thử lại".to_string(),
            cpal::ErrorKind::DeviceNotAvailable => "Micro vừa bị rút hoặc app khác đang giữ. Cắm lại rồi thử lần nữa".to_string(),
            _ => format!("Không bật được micro: {e}"),
        };
        let c = d.default_input_config().map_err(khong)?;
        khoa(thu).hz = c.sample_rate();
        let cau: StreamConfig = c.clone().into();
        fn nghe<T: SizedSample>(
            d: &cpal::Device,
            c: StreamConfig,
            thu: &Arc<Mutex<Thu>>,
        ) -> Result<Stream, cpal::Error>
        where
            f32: FromSample<T>,
        {
            let (t, l, kenh) = (thu.clone(), thu.clone(), c.channels.max(1) as usize);
            d.build_input_stream(
                c,
                move |x: &[T], _: &cpal::InputCallbackInfo| {
                    let mut t = khoa(&t);
                    let mut dinh = 0f32;
                    for k in x.chunks(kenh) {
                        let v = k.iter().map(|v| <f32 as FromSample<T>>::from_sample_(*v)).sum::<f32>() / kenh as f32;
                        dinh = dinh.max(v.abs());
                        t.song.push(v);
                    }
                    t.muc = dinh;
                },
                move |e| {
                    if !matches!(e.kind(), cpal::ErrorKind::Xrun | cpal::ErrorKind::RealtimeDenied) {
                        khoa(&l).hong = true
                    }
                },
                Some(Duration::from_secs(3)),
            )
        }
        let s = match c.sample_format() {
            SampleFormat::F32 => nghe::<f32>(&d, cau, thu),
            SampleFormat::I16 => nghe::<i16>(&d, cau, thu),
            SampleFormat::I32 => nghe::<i32>(&d, cau, thu),
            _ => return Err("Micro này dùng kiểu âm thanh lạ, app chưa thu được".into()),
        }
        .map_err(khong)?;
        s.play().map_err(khong)?;
        Ok(s)
    }
}
#[cfg(windows)]
fn luong_loa(c: &Arc<Chung>, n: &mpsc::Receiver<Lenh>) {
    use std::time::Duration;
    let hong = Arc::new(AtomicBool::new(false));
    let mut loa = None;
    loop {
        let l = if loa.is_some() {
            match n.recv_timeout(Duration::from_millis(300)) {
                Ok(l) => Some(l),
                Err(mpsc::RecvTimeoutError::Timeout) => None,
                Err(_) => return,
            }
        } else {
            match n.recv() {
                Ok(l) => Some(l),
                Err(_) => return,
            }
        };
        match l {
            Some(Lenh::Phat(g)) => {
                drop(loa.take());
                hong.store(false, Release);
                loa = that::mo_loa(c, &hong);
                let _ = g.send(loa.is_some());
            }
            Some(Lenh::Dung) => loa = None,
            // tai nghe vừa bị rút hoặc đổi loa: mở lại loa mặc định và phát tiếp từ chỗ đang nghe
            None if hong.swap(false, AcqRel) => {
                drop(loa.take());
                if let Some(p) = khoa(&c.phat).as_mut() {
                    let (luc, vi, tre) = p.moc;
                    p.vi = (vi + (luc.elapsed().as_secs_f64() - tre) * HZ as f64).max(0.0);
                }
                loa = that::mo_loa(c, &hong);
            }
            None => {}
        }
    }
}
/// Nơi không có loa (máy dựng app): chỉ có đồng hồ
#[cfg(not(windows))]
fn luong_loa(_: &Arc<Chung>, n: &mpsc::Receiver<Lenh>) {
    while let Ok(l) = n.recv() {
        if let Lenh::Phat(g) = l {
            let _ = g.send(false);
        }
    }
}

// ---------- thu âm ----------
#[derive(Default)]
pub struct Thu {
    pub song: Vec<f32>,
    pub hz: u32,
    /// độ to lúc này, 0 tới 1
    pub muc: f32,
    pub hong: bool,
}
/// Một lần thu âm đang chạy
pub struct Mic {
    pub thu: Arc<Mutex<Thu>>,
    tat: Option<mpsc::Sender<()>>,
}
impl Mic {
    /// Bật micro. Xong khi micro đã chạy thật.
    pub async fn bat() -> Result<Mic, String> {
        let thu: Arc<Mutex<Thu>> = Default::default();
        let (tat, cho_tat) = mpsc::channel::<()>();
        let (g, n) = oneshot::channel::<Result<(), String>>();
        let t = thu.clone();
        std::thread::Builder::new()
            .name("mic".into())
            .spawn(move || luong_mic(&t, g, &cho_tat))
            .map_err(|e| e.to_string())?;
        n.await.unwrap_or_else(|_| Err("Không bật được micro".into()))?;
        Ok(Mic { thu, tat: Some(tat) })
    }
    /// Tắt micro và lấy bản thu ở tần số mẫu chung của app
    pub fn xong(mut self) -> Vec<f32> {
        drop(self.tat.take());
        let mut t = khoa(&self.thu);
        let (x, hz) = (std::mem::take(&mut t.song), t.hz.max(1));
        tieng::giai_ma::doi_hz(&x, hz, HZ)
    }
}
#[cfg(windows)]
fn luong_mic(thu: &Arc<Mutex<Thu>>, g: oneshot::Sender<Result<(), String>>, tat: &mpsc::Receiver<()>) {
    match that::mo_mic(thu) {
        Ok(s) => {
            let _ = g.send(Ok(()));
            let _ = tat.recv();
            drop(s);
        }
        Err(e) => drop(g.send(Err(e))),
    }
}
/// Nơi không có micro: khi chạy thử thì giả một tiếng đều đều, để thử được cả luồng thu
#[cfg(not(windows))]
fn luong_mic(thu: &Arc<Mutex<Thu>>, g: oneshot::Sender<Result<(), String>>, tat: &mpsc::Receiver<()>) {
    if std::env::var_os("XUONG_VIDEO_MIC_GIA").is_none() {
        let _ = g.send(Err("Máy này không có micro nào đang cắm".into()));
        return;
    }
    khoa(thu).hz = 16_000;
    let _ = g.send(Ok(()));
    let dau = Instant::now();
    while let Err(mpsc::RecvTimeoutError::Timeout) = tat.recv_timeout(std::time::Duration::from_millis(50)) {
        let mut t = khoa(thu);
        while t.song.len() < (dau.elapsed().as_secs_f64() * 16_000.0) as usize {
            let i = t.song.len() as f32 / 16_000.0;
            t.song.push((i * 1400.0).sin() * 0.3 * (i * 9.0).sin().abs());
        }
        t.muc = 0.3;
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    fn phat(song: Vec<Vec<f32>>) -> Phat {
        Phat { song: Arc::new(song), vi: 0.0, moc: (Instant::now(), 0.0, 0.0), loa: true }
    }
    #[test]
    fn dung_nhip_va_kenh() {
        let x: Vec<f32> = (0..44_100).map(|i| (i as f32 / 44_100.0 * 440.0 * std::f32::consts::TAU).sin()).collect();
        let mut p = phat(vec![x.clone(), vec![0.25; 44_100]]);
        let mut ra = vec![0.0; 9_600 * 2];
        do_tieng(&mut p, &mut ra, 2, 48_000);
        // sau 0,2 giây ở loa 48 kHz thì đã đọc đúng 0,2 giây của bản 44,1 kHz
        assert!((p.vi - 8_820.0).abs() < 0.01, "{}", p.vi);
        let sai = (100..9_500)
            .map(|i| (ra[i * 2] - (i as f32 / 48_000.0 * 440.0 * std::f32::consts::TAU).sin()).abs())
            .fold(0.0, f32::max);
        assert!(sai < 0.003, "lệch {sai}");
        assert!((ra[501] - 0.25).abs() < 1e-4);
        // một kênh thì ra cả hai tai, hết bài thì im
        let mut p = phat(vec![vec![0.5; 10]]);
        let mut ra = vec![9.0; 64];
        do_tieng(&mut p, &mut ra, 2, 44_100);
        assert_eq!((ra[4], ra[5], ra[62], ra[63]), (0.5, 0.5, 0.0, 0.0));
    }
}
