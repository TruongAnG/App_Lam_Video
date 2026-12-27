//! Ghi tệp MP4: hình H.264 và tiếng AAC, ghi thẳng ra đĩa nên phim dài cũng không tốn thêm bộ nhớ.
//! Trên Windows dùng bộ nén có sẵn của Windows, ưu tiên bộ nén của card màn hình.
use std::path::Path;

/// Vì sao chưa ghi được phim
#[derive(Debug, Clone, PartialEq)]
pub enum Hong {
    /// bộ nén của máy trục trặc, đổi bộ nén khác thì có thể được
    BoNen(String),
    Khac(String),
}
/// Cỡ, nhịp và độ nặng của phim
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Co {
    pub w: u32,
    pub h: u32,
    pub nhip: u32,
    pub bit: u32,
}
impl Co {
    pub fn moi(w: i32, h: i32, nhip: u32) -> Co {
        let bit = (w as f64 * h as f64 * nhip as f64 * 0.13).clamp(2_500_000.0, 12_000_000.0) as u32;
        Co { w: w as u32, h: h as u32, nhip, bit }
    }
}
/// Đổi ảnh RGBA sang NV12 (BT.709, dải hẹp), dạng mà bộ nén nào cũng nhận
pub fn nv12(px: &[u8], w: usize, h: usize) -> Vec<u8> {
    let (cw, ch) = (w / 2, h / 2);
    let mut o = vec![0u8; w * h + cw * ch * 2];
    let (y, uv) = o.split_at_mut(w * h);
    for (d, s) in y.iter_mut().zip(px.as_chunks::<4>().0) {
        *d = ((s[0] as u32 * 11966 + s[1] as u32 * 40254 + s[2] as u32 * 4064 + (16 << 16) + 32768) >> 16) as u8;
    }
    for j in 0..ch {
        let (a, b) = (&px[j * 2 * w * 4..(j * 2 + 1) * w * 4], &px[(j * 2 + 1) * w * 4..(j * 2 + 2) * w * 4]);
        let hang = &mut uv[j * cw * 2..(j + 1) * cw * 2];
        for ((c, a), b) in hang.as_chunks_mut::<2>().0.iter_mut().zip(a.as_chunks::<8>().0).zip(b.as_chunks::<8>().0) {
            let t = |q: usize| (a[q] as i32 + a[4 + q] as i32 + b[q] as i32 + b[4 + q] as i32) >> 2;
            let (r, g, l) = (t(0), t(1), t(2));
            *c = [
                ((r * -6596 + g * -22189 + l * 28784 + (128 << 16) + 32768) >> 16) as u8,
                ((r * 28784 + g * -26145 + l * -2639 + (128 << 16) + 32768) >> 16) as u8,
            ];
        }
    }
    o
}
/// Tiếng hai kênh đổi sang số nguyên 16 bit xen kẽ
pub fn pcm16(k: &[Vec<f32>]) -> Vec<i16> {
    let (a, b) = (&k[0], k.last().unwrap_or(&k[0]));
    let f = |v: f32| (v.clamp(-1.0, 1.0) * 32767.0).round() as i16;
    a.iter().zip(b).flat_map(|(x, y)| [f(*x), f(*y)]).collect()
}

#[cfg(windows)]
pub use win::MayGhi;
#[cfg(windows)]
mod win {
    use super::*;
    use std::{ffi::c_void, mem::transmute, ptr::null_mut, sync::OnceLock};
    use tieng::HZ;
    use windows::{
        core::{Error, Interface, GUID, HRESULT, HSTRING},
        Win32::{
            Media::MediaFoundation::*,
            System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED},
        },
    };
    use windows_sys::{
        w,
        Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32},
    };

    type Ra = *mut *mut c_void;
    /// Các hàm mở đầu của phần phim ảnh. Nạp lúc cần chứ không gắn sẵn vào app: Windows bản N không có hai tệp này,
    /// gắn sẵn thì ở đó app không mở lên nổi.
    struct Ham {
        bat: unsafe extern "system" fn(u32, u32) -> HRESULT,
        tat: unsafe extern "system" fn() -> HRESULT,
        thuoc_tinh: unsafe extern "system" fn(Ra, u32) -> HRESULT,
        kieu: unsafe extern "system" fn(Ra) -> HRESULT,
        vung: unsafe extern "system" fn(u32, Ra) -> HRESULT,
        mau: unsafe extern "system" fn(Ra) -> HRESULT,
        ghi: unsafe extern "system" fn(*const u16, *mut c_void, *mut c_void, Ra) -> HRESULT,
    }
    fn ham() -> windows::core::Result<&'static Ham> {
        static H: OnceLock<Option<Ham>> = OnceLock::new();
        let h = H.get_or_init(|| {
            // SAFETY: chỉ nạp từ thư mục hệ thống, và kiểu của từng hàm đúng như tài liệu của Windows
            unsafe {
                let a = LoadLibraryExW(w!("mfplat.dll"), null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
                let b = LoadLibraryExW(w!("mfreadwrite.dll"), null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
                if a.is_null() || b.is_null() {
                    return None;
                }
                let lay = |m, ten: &std::ffi::CStr| GetProcAddress(m, ten.as_ptr().cast());
                Some(Ham {
                    bat: transmute::<unsafe extern "system" fn() -> isize, _>(lay(a, c"MFStartup")?),
                    tat: transmute::<unsafe extern "system" fn() -> isize, _>(lay(a, c"MFShutdown")?),
                    thuoc_tinh: transmute::<unsafe extern "system" fn() -> isize, _>(lay(a, c"MFCreateAttributes")?),
                    kieu: transmute::<unsafe extern "system" fn() -> isize, _>(lay(a, c"MFCreateMediaType")?),
                    vung: transmute::<unsafe extern "system" fn() -> isize, _>(lay(a, c"MFCreateMemoryBuffer")?),
                    mau: transmute::<unsafe extern "system" fn() -> isize, _>(lay(a, c"MFCreateSample")?),
                    ghi: transmute::<unsafe extern "system" fn() -> isize, _>(lay(b, c"MFCreateSinkWriterFromURL")?),
                })
            }
        });
        // không thấy tệp hay hàm nào thì báo như Windows vẫn báo: thiếu mô-đun
        h.as_ref().ok_or(Error::from_hresult(HRESULT(0x8007_007Eu32 as i32)))
    }
    /// Nhận đối tượng do một hàm ở trên tạo ra
    ///
    /// # Safety
    /// `f` phải ghi vào con trỏ một đối tượng đúng kiểu `T` khi báo thành công
    unsafe fn nhan<T: Interface>(f: impl FnOnce(Ra) -> HRESULT) -> windows::core::Result<T> {
        let mut p = null_mut();
        f(&mut p).ok()?;
        if p.is_null() {
            return Err(Error::from_hresult(HRESULT(0x8000_4003u32 as i32)));
        }
        Ok(T::from_raw(p))
    }

    fn bo_nen(e: windows::core::Error) -> Hong {
        Hong::BoNen(format!("{} 0x{:08X}", e.message().trim(), e.code().0 as u32))
    }
    /// Bật phần phim ảnh của Windows cho luồng này, tắt khi xong
    struct Mf;
    impl Mf {
        fn bat() -> Result<Mf, Hong> {
            // SAFETY: gọi cặp bật và tắt trên cùng một luồng, xem Drop
            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                if let Err(e) = ham().and_then(|h| (h.bat)(MF_VERSION, MFSTARTUP_NOSOCKET).ok()) {
                    CoUninitialize();
                    return Err(thieu(e));
                }
            }
            Ok(Mf)
        }
    }
    impl Drop for Mf {
        fn drop(&mut self) {
            // SAFETY: chỉ tạo được sau khi đã bật xong
            unsafe {
                let _ = ham().map(|h| (h.tat)());
                CoUninitialize();
            }
        }
    }
    /// Windows bản N không kèm bộ nén phim
    fn thieu(e: windows::core::Error) -> Hong {
        Hong::Khac(format!("Windows trên máy này chưa có bộ nén phim (0x{:08X}). Nếu là bản Windows N, mở Cài đặt, vào Ứng dụng, Tính năng tùy chọn, thêm Media Feature Pack rồi mở lại app", e.code().0 as u32))
    }
    fn cap(a: u32, b: u32) -> u64 {
        (a as u64) << 32 | b as u64
    }
    fn kieu(chinh: &GUID, phu: &GUID) -> windows::core::Result<IMFMediaType> {
        // SAFETY: đối tượng COM do Windows tạo, dùng đúng kiểu
        unsafe {
            let h = ham()?;
            let t: IMFMediaType = nhan(|p| (h.kieu)(p))?;
            t.SetGUID(&MF_MT_MAJOR_TYPE, chinh)?;
            t.SetGUID(&MF_MT_SUBTYPE, phu)?;
            Ok(t)
        }
    }
    fn mau(b: &[u8], luc: i64, dai: i64) -> windows::core::Result<IMFSample> {
        // SAFETY: vùng nhớ khoá được dài đúng `b.len()` byte, chép xong mới mở khoá
        unsafe {
            let h = ham()?;
            let d: IMFMediaBuffer = nhan(|p| (h.vung)(b.len() as u32, p))?;
            let mut p = std::ptr::null_mut();
            d.Lock(&mut p, None, None)?;
            std::ptr::copy_nonoverlapping(b.as_ptr(), p, b.len());
            d.Unlock()?;
            d.SetCurrentLength(b.len() as u32)?;
            let s: IMFSample = nhan(|p| (h.mau)(p))?;
            s.AddBuffer(&d)?;
            s.SetSampleTime(luc)?;
            s.SetSampleDuration(dai)?;
            Ok(s)
        }
    }
    /// Một tệp phim đang ghi. Tạo, dùng và đóng trên cùng một luồng.
    pub struct MayGhi {
        g: Option<IMFSinkWriter>,
        hinh: u32,
        am: u32,
        co: Co,
        pcm: Vec<i16>,
        /// số mẫu tiếng đã ghi
        da: usize,
        _mf: Mf,
    }
    impl MayGhi {
        /// `mem` là chỉ dùng bộ nén chạy bằng phần mềm
        pub fn mo(tep: &Path, co: Co, pcm: Vec<i16>, mem: bool) -> Result<MayGhi, Hong> {
            let mf = Mf::bat()?;
            // SAFETY: mọi đối tượng đều do Windows tạo và còn sống trong lúc gọi
            let r = unsafe {
                (|| -> windows::core::Result<_> {
                    let h = ham()?;
                    let a: IMFAttributes = nhan(|p| (h.thuoc_tinh)(p, 3))?;
                    a.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, !mem as u32)?;
                    a.SetUINT32(&MF_SINK_WRITER_DISABLE_THROTTLING, 0)?;
                    a.SetGUID(&MF_TRANSCODE_CONTAINERTYPE, &MFTranscodeContainerType_MPEG4)?;
                    let ten = HSTRING::from(tep);
                    let g: IMFSinkWriter = nhan(|p| (h.ghi)(ten.as_ptr(), null_mut(), a.as_raw(), p))?;
                    let chung = |t: &IMFMediaType| -> windows::core::Result<()> {
                        t.SetUINT64(&MF_MT_FRAME_SIZE, cap(co.w, co.h))?;
                        t.SetUINT64(&MF_MT_FRAME_RATE, cap(co.nhip, 1))?;
                        t.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, cap(1, 1))?;
                        t.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
                        t.SetUINT32(&MF_MT_VIDEO_PRIMARIES, MFVideoPrimaries_BT709.0 as u32)?;
                        t.SetUINT32(&MF_MT_TRANSFER_FUNCTION, MFVideoTransFunc_709.0 as u32)?;
                        t.SetUINT32(&MF_MT_YUV_MATRIX, MFVideoTransferMatrix_BT709.0 as u32)?;
                        t.SetUINT32(&MF_MT_VIDEO_NOMINAL_RANGE, MFNominalRange_16_235.0 as u32)
                    };
                    let ra = kieu(&MFMediaType_Video, &MFVideoFormat_H264)?;
                    chung(&ra)?;
                    ra.SetUINT32(&MF_MT_AVG_BITRATE, co.bit)?;
                    ra.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_High.0 as u32)?;
                    ra.SetUINT32(&MF_MT_MAX_KEYFRAME_SPACING, co.nhip * 2)?;
                    let hinh = g.AddStream(&ra)?;
                    let vao = kieu(&MFMediaType_Video, &MFVideoFormat_NV12)?;
                    chung(&vao)?;
                    vao.SetUINT32(&MF_MT_DEFAULT_STRIDE, co.w)?;
                    vao.SetUINT32(&MF_MT_FIXED_SIZE_SAMPLES, 1)?;
                    vao.SetUINT32(&MF_MT_SAMPLE_SIZE, co.w * co.h * 3 / 2)?;
                    g.SetInputMediaType(hinh, &vao, None)?;
                    let ra = kieu(&MFMediaType_Audio, &MFAudioFormat_AAC)?;
                    for (k, v) in [
                        (&MF_MT_AUDIO_BITS_PER_SAMPLE, 16),
                        (&MF_MT_AUDIO_SAMPLES_PER_SECOND, HZ),
                        (&MF_MT_AUDIO_NUM_CHANNELS, 2),
                        (&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, 20_000),
                    ] {
                        ra.SetUINT32(k, v)?;
                    }
                    let am = g.AddStream(&ra)?;
                    let vao = kieu(&MFMediaType_Audio, &MFAudioFormat_PCM)?;
                    for (k, v) in [
                        (&MF_MT_AUDIO_BITS_PER_SAMPLE, 16),
                        (&MF_MT_AUDIO_SAMPLES_PER_SECOND, HZ),
                        (&MF_MT_AUDIO_NUM_CHANNELS, 2),
                        (&MF_MT_AUDIO_BLOCK_ALIGNMENT, 4),
                        (&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, HZ * 4),
                        (&MF_MT_ALL_SAMPLES_INDEPENDENT, 1),
                    ] {
                        vao.SetUINT32(k, v)?;
                    }
                    g.SetInputMediaType(am, &vao, None)?;
                    g.BeginWriting()?;
                    Ok((g, hinh, am))
                })()
            };
            let (g, hinh, am) = r.map_err(|e| {
                // tạo tệp không được là lỗi của ổ đĩa, không phải của bộ nén
                match (e.code().0 as u32) & 0xffff {
                    0x70 => Hong::Khac("Ổ đĩa đầy, dọn bớt rồi thử lại".into()),
                    0x05 if e.code().0 as u32 >> 16 == 0x8007 => {
                        Hong::Khac("Windows không cho ghi vào thư mục này. Chọn chỗ khác rồi thử lại".into())
                    }
                    _ => bo_nen(e),
                }
            })?;
            Ok(MayGhi { g: Some(g), hinh, am, co, pcm, da: 0, _mf: mf })
        }
        fn g(&self) -> &IMFSinkWriter {
            self.g.as_ref().expect("tệp còn mở")
        }
        /// Tên bộ nén hình đang dùng, để ghi vào phần đo máy
        pub fn ten_bo_nen(&self) -> String {
            // SAFETY: hỏi thông tin của đối tượng đang sống, chuỗi trả về được sao chép ngay
            unsafe {
                let Ok(ex) = self.g().cast::<IMFSinkWriterEx>() else { return String::new() };
                for i in 0..8 {
                    let (mut loai, mut t) = (GUID::zeroed(), None);
                    if ex.GetTransformForStream(self.hinh, i, Some(&mut loai), &mut t).is_err() {
                        break;
                    }
                    if loai == MFT_CATEGORY_VIDEO_ENCODER {
                        let cung = t
                            .and_then(|t| t.GetAttributes().ok())
                            .is_some_and(|a| a.GetStringLength(&MFT_ENUM_HARDWARE_URL_Attribute).is_ok());
                        return if cung { "card màn hình" } else { "phần mềm" }.into();
                    }
                }
                String::new()
            }
        }
        /// Ghi tiếng cho tới giây `toi`
        fn tieng_toi(&mut self, toi: f64) -> Result<(), Hong> {
            let het = ((toi * HZ as f64) as usize).min(self.pcm.len() / 2);
            while self.da < het {
                let n = (het - self.da).min(HZ as usize / 5);
                let b = &self.pcm[self.da * 2..(self.da + n) * 2];
                let giay = |x: usize| (x as i64 * 10_000_000) / HZ as i64;
                // SAFETY: i16 không có byte đệm, xem như dãy byte dài gấp đôi
                let b = unsafe { std::slice::from_raw_parts(b.as_ptr().cast::<u8>(), b.len() * 2) };
                let s = mau(b, giay(self.da), giay(self.da + n) - giay(self.da)).map_err(bo_nen)?;
                // SAFETY: luồng tiếng đã thêm lúc mở
                unsafe { self.g().WriteSample(self.am, &s) }.map_err(bo_nen)?;
                self.da += n;
            }
            Ok(())
        }
        /// Khung thứ `so` của phim, dạng NV12
        pub fn khung(&mut self, b: &[u8], so: u64) -> Result<(), Hong> {
            let n = self.co.nhip as u64;
            self.tieng_toi((so as f64 + 1.0) / n as f64 + 0.4)?;
            let luc = |i: u64| (i * 10_000_000 / n) as i64;
            let s = mau(b, luc(so), luc(so + 1) - luc(so)).map_err(bo_nen)?;
            // SAFETY: luồng hình đã thêm lúc mở
            unsafe { self.g().WriteSample(self.hinh, &s) }.map_err(bo_nen)
        }
        pub fn xong(mut self) -> Result<(), Hong> {
            self.tieng_toi(f64::MAX)?;
            // SAFETY: mọi mẫu đã ghi xong, chỉ gọi một lần
            let r = unsafe { self.g().Finalize() };
            self.g = None;
            r.map_err(bo_nen)
        }
    }
    impl Drop for MayGhi {
        fn drop(&mut self) {
            // thả tệp trước khi tắt phần phim ảnh
            self.g = None;
        }
    }
}

/// Bản dựng để thử trên Linux: nhờ ffmpeg nén, tiếng tự nén bằng Rust
#[cfg(not(windows))]
pub struct MayGhi {
    con: std::process::Child,
    vao: Option<std::process::ChildStdin>,
    am: std::path::PathBuf,
}
#[cfg(not(windows))]
impl MayGhi {
    pub fn mo(tep: &Path, co: Co, pcm: Vec<i16>, _mem: bool) -> Result<MayGhi, Hong> {
        let am = tep.with_extension("tieng.wav");
        let k: Vec<Vec<f32>> =
            (0..2).map(|i| pcm.iter().skip(i).step_by(2).map(|v| *v as f32 / 32767.0).collect()).collect();
        let loi = |e: std::io::Error| Hong::Khac(crate::kho::loi_dia(&e));
        std::fs::write(&am, tieng::tron::wav(&k, tieng::HZ)).map_err(loi)?;
        let mut con = std::process::Command::new("ffmpeg")
            .args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "nv12"])
            .args(["-s", &format!("{}x{}", co.w, co.h), "-r", &co.nhip.to_string(), "-i", "-", "-i"])
            .arg(&am)
            .args(["-c:v", "libx264", "-preset", "veryfast", "-pix_fmt", "yuv420p", "-b:v", &co.bit.to_string()])
            .args(["-colorspace", "bt709", "-color_range", "tv", "-c:a", "aac", "-b:a", "160k", "-f", "mp4"])
            .arg(tep)
            .stdin(std::process::Stdio::piped())
            .spawn()
            .map_err(|_| Hong::Khac("Máy này chưa có ffmpeg để nén phim".into()))?;
        let vao = con.stdin.take();
        Ok(MayGhi { con, vao, am })
    }
    pub fn ten_bo_nen(&self) -> String {
        "ffmpeg".into()
    }
    pub fn khung(&mut self, b: &[u8], _so: u64) -> Result<(), Hong> {
        use std::io::Write;
        let v = self.vao.as_mut().ok_or_else(|| Hong::BoNen("đã đóng".into()))?;
        v.write_all(b).map_err(|e| Hong::BoNen(e.to_string()))
    }
    pub fn xong(mut self) -> Result<(), Hong> {
        drop(self.vao.take());
        let r = self.con.wait();
        match r {
            Ok(s) if s.success() => Ok(()),
            _ => Err(Hong::BoNen("ffmpeg dừng giữa chừng".into())),
        }
    }
}
#[cfg(not(windows))]
impl Drop for MayGhi {
    fn drop(&mut self) {
        if self.vao.take().is_some() {
            let _ = self.con.kill();
            let _ = self.con.wait();
        }
        let _ = std::fs::remove_file(&self.am);
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn nv12_giong_i420() {
        let (w, h) = (34usize, 18usize);
        let px: Vec<u8> = (0..w * h).flat_map(|i| [(i * 7) as u8, (i * 13) as u8, (i * 29) as u8, 255]).collect();
        let (a, b) = (nv12(&px, w, h), tieng::mp4::i420(&px, w, h));
        let n = w * h;
        assert_eq!(a[..n], b[..n]);
        let c = n / 4;
        for i in 0..c {
            assert_eq!((a[n + i * 2], a[n + i * 2 + 1]), (b[n + i], b[n + c + i]));
        }
    }
    #[test]
    fn tieng_so_nguyen() {
        assert_eq!(pcm16(&[vec![0.0, 1.0, -2.0], vec![0.5, -1.0, 0.0]]), [0, 16384, 32767, -32767, -32767, 0]);
    }
}
