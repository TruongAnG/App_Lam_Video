//! Vỏ của các tệp giọng: mỗi tệp là một mô-đun WebAssembly chỉ mang dữ liệu, trong một phần tự do ("custom section") tên `giong`.
//! Nơi đặt trang không phục vụ tệp nhị phân lạ, còn `.wasm` thì có, và gọn hơn viết dạng base64 một phần tư.
const DAU: &[u8] = b"\0asm\x01\0\0\0\0";
const TEN: &[u8] = b"\x05giong";

/// Bọc dữ liệu thành một tệp `.wasm` đúng chuẩn
pub fn boc(du: &[u8]) -> Vec<u8> {
    let mut o = Vec::with_capacity(du.len() + 24);
    o.extend_from_slice(DAU);
    let mut n = TEN.len() + du.len();
    loop {
        let b = (n & 127) as u8;
        n >>= 7;
        if n == 0 {
            o.push(b);
            break;
        }
        o.push(b | 128);
    }
    o.extend_from_slice(TEN);
    o.extend_from_slice(du);
    o
}

/// Lấy lại phần dữ liệu trong tệp do `boc` tạo ra
pub fn mo(tep: &[u8]) -> Option<&[u8]> {
    let s = tep.strip_prefix(DAU)?;
    let (mut n, mut i) = (0usize, 0);
    loop {
        let b = *s.get(i)?;
        if i > 4 {
            return None;
        }
        n |= ((b & 127) as usize) << (7 * i);
        i += 1;
        if b < 128 {
            break;
        }
    }
    s.get(i..)?.get(..n)?.strip_prefix(TEN)
}

#[cfg(test)]
mod thu {
    #[test]
    fn boc_roi_mo() {
        for n in [0usize, 1, 100, 121, 122, 200, 16_377, 16_378, 3_000_000] {
            let du: Vec<u8> = (0..n).map(|i| (i * 31 % 251) as u8).collect();
            let t = super::boc(&du);
            assert_eq!(super::mo(&t), Some(&du[..]), "{n}");
            assert_eq!(super::mo(&t[..t.len() - 1]), None, "thiếu một byte, {n}");
        }
        assert_eq!(super::mo(b"khong phai wasm"), None);
    }
}
