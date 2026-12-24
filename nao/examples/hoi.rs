//! Thử con AI trong máy: cargo run --release -p nao --example hoi -- <tệp mô hình> <tệp câu hỏi> [nóng] [tối đa] [số luồng]
use nao::{Cach, Nao, Vai};
use std::{io::Write, path::Path, sync::atomic::AtomicBool, time::Instant};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let so = |i: usize, d: f32| a.get(i).and_then(|x| x.parse().ok()).unwrap_or(d);
    let luong = so(4, 0.0) as usize;
    let luong = if luong == 0 { std::thread::available_parallelism().map_or(2, |x| x.get()) } else { luong };
    let t = Instant::now();
    let mut n = Nao::mo(Path::new(&a[0]), luong, || {}).expect("mở mô hình");
    eprintln!("mở {:.1}s, {luong} luồng", t.elapsed().as_secs_f64());
    let q = std::fs::read_to_string(&a[1]).expect("đọc câu hỏi");
    let c = Cach { nong: so(2, 0.0), toi_da: so(3, 300.0) as usize, ..Default::default() };
    let d = n
        .hoi(&[(Vai::Nguoi, &q)], &c, &AtomicBool::new(false), &mut |s| {
            print!("{s}");
            let _ = std::io::stdout().flush();
        })
        .expect("hỏi");
    println!();
    eprintln!(
        "{:?}; đọc {} mẩu {:.2}s ({:.0}/s); viết {} mẩu {:.2}s ({:.1}/s)",
        d.het,
        d.doc,
        d.giay_doc,
        d.doc as f64 / d.giay_doc,
        d.viet,
        d.giay_viet,
        d.viet as f64 / d.giay_viet
    );
    if let Ok(s) = std::fs::read_to_string("/proc/self/status") {
        for l in s.lines().filter(|l| l.starts_with("VmHWM") || l.starts_with("VmRSS")) {
            eprintln!("{l}");
        }
    }
}
