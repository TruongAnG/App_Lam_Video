//! In ra để so với chương trình khác: mỗi dòng của tệp thành dãy số, rồi các mẩu viết ra khi luôn chọn chữ chắc nhất.
//! cargo run --release -p nao --example so_khop -- <tệp mô hình> <tệp chữ> <tệp câu hỏi> [số mẩu]
use nao::{Cach, Nao, Vai};
use std::{path::Path, sync::atomic::AtomicBool};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut n = Nao::mo(Path::new(&a[0]), 4, || {}).expect("mở mô hình");
    let chu = std::fs::read_to_string(&a[1]).expect("đọc tệp chữ");
    let tach: Vec<_> = chu.split("\n====\n").map(|s| n.tach().tach(s)).collect();
    let mut ra = vec![];
    for q in std::fs::read_to_string(&a[2]).expect("đọc câu hỏi").split("\n====\n") {
        let toi_da = a.get(3).and_then(|x| x.parse().ok()).unwrap_or(80);
        let loi = [(Vai::Nguoi, q)];
        let d = n
            .hoi(&loi, &Cach { nong: 0.0, toi_da, ..Default::default() }, &AtomicBool::new(false), &mut |_| {})
            .expect("hỏi");
        ra.push((n.xep(&loi), d.chu));
    }
    println!("{{\"tach\":{tach:?},\"hoi\":[");
    for (i, (v, s)) in ra.iter().enumerate() {
        let t = n.tach().tach(s);
        println!("{}{{\"vao\":{v:?},\"ra\":{t:?}}}", if i > 0 { "," } else { "" });
    }
    println!("]}}");
}
