//! Thợ: phần chạy trong luồng nền. Mỗi thợ tự vẽ khung hình, đọc giọng hoặc trộn tiếng theo lệnh.
use crate::js::{chuoi, lay, so, vat};
use giong::{trung::Trung, Giong};
use js_sys::{Array, Float32Array, Uint8Array};
use loi::{canh::*, hinh, loi_van, ve::May};
use std::{collections::HashMap, sync::Arc};
use tieng::{giai_ma::Am, tron, HZ};
use wasm_bindgen::{prelude::*, JsCast};

#[wasm_bindgen]
#[derive(Default)]
pub struct Tho {
    /// bản xem nhanh và bản to để xuất phim
    may: HashMap<String, May>,
    giong: Option<Giong>,
    trung: Option<Trung>,
    phan: HashMap<String, Vec<u8>>,
    am: HashMap<String, Arc<Am>>,
    ban: Option<[Vec<f32>; 2]>,
}
fn ra(ds: &[(&str, JsValue)], chuyen: &[JsValue]) -> JsValue {
    let o = vat(ds);
    if !chuyen.is_empty() {
        let a = Array::new();
        for c in chuyen {
            a.push(c);
        }
        let _ = js_sys::Reflect::set(&o, &"chuyen".into(), &a);
    }
    o.into()
}
fn mang(d: &JsValue, k: &str) -> Vec<u8> {
    lay(d, k).dyn_into::<Uint8Array>().map(|a| a.to_vec()).unwrap_or_default()
}
fn song(d: &JsValue, k: &str) -> Vec<f32> {
    lay(d, k).dyn_into::<Float32Array>().map(|a| a.to_vec()).unwrap_or_default()
}
fn json<T: serde::de::DeserializeOwned>(d: &JsValue, k: &str) -> Result<T, String> {
    serde_json::from_str(&chuoi(d, k)).map_err(|e| format!("{k}: {e}"))
}

#[wasm_bindgen]
impl Tho {
    #[wasm_bindgen(constructor)]
    pub fn moi() -> Tho {
        crate::bao_loi();
        Tho::default()
    }
    pub fn nhan(&mut self, d: JsValue) -> Result<JsValue, JsValue> {
        self.lam(&d).map_err(|e| JsValue::from_str(&e))
    }
}
impl Tho {
    fn lam(&mut self, d: &JsValue) -> Result<JsValue, String> {
        match chuoi(d, "viec").as_str() {
            "muc" => {
                hinh::nap_muc(&chuoi(d, "du"));
            }
            "hinh" => {
                hinh::nap_goi(&chuoi(d, "goi"), &chuoi(d, "du"));
            }
            "hinh_rieng" => nap_hinh_rieng(d),
            "phong" => {
                loi::chu::them_phong(mang(d, "du"));
            }
            "du_an" => {
                let da: DuAn = json(d, "du")?;
                let moc: Vec<Moc> = json(d, "moc")?;
                let (w, h) = (so(d, "w") as i32, so(d, "h") as i32);
                let o = chuoi(d, "o");
                self.may.insert(o, May::moi(da, moc, w, h));
            }
            "bo" => {
                self.may.remove(&chuoi(d, "o"));
            }
            "khung" => {
                let may = self.may.get_mut(&chuoi(d, "o")).ok_or("chưa có dự án")?;
                let g = may.ve(so(d, "t") as f32);
                let (w, h) = (g.w as usize, g.h as usize);
                let du = if lay(d, "yuv").is_truthy() {
                    Uint8Array::from(&tieng::mp4::i420(g.pm.data(), w, h)[..])
                } else {
                    Uint8Array::from(g.pm.data())
                };
                let b: JsValue = du.buffer().into();
                return Ok(ra(&[("w", (w as f64).into()), ("h", (h as f64).into()), ("du", b.clone())], &[b]));
            }
            // từng phần của bộ giọng, gửi dần cho đỡ tốn bộ nhớ
            "phan_giong" => {
                self.phan.insert(chuoi(d, "ten"), mang(d, "du"));
            }
            // tệp tải về: từng khúc của dữ liệu nén gzip. Giải ra, giữ lại và trả một bản để cất trong máy
            "giai_goi" => {
                let ds: Array = lay(d, "ds").unchecked_into();
                let mut g = flate2::write::GzDecoder::new(Vec::with_capacity(so(d, "co").max(0.0) as usize));
                for b in ds.iter() {
                    let t = Uint8Array::new(&b).to_vec();
                    std::io::Write::write_all(&mut g, giong::goi::mo(&t).ok_or("tệp giọng hỏng")?)
                        .map_err(|e| format!("tệp giọng hỏng: {e}"))?;
                }
                let ra_ = g.finish().map_err(|e| format!("tệp giọng hỏng: {e}"))?;
                let b: JsValue = Uint8Array::from(&ra_[..]).buffer().into();
                self.phan.insert(chuoi(d, "ten"), ra_);
                return Ok(ra(&[("du", b.clone())], &[b]));
            }
            "nap_giong" => {
                let mut l = |k: &str| self.phan.remove(k).ok_or(format!("thiếu {k}"));
                let (a, b, c, e, f, g) = (
                    l("duration_predictor")?,
                    l("text_encoder")?,
                    l("vector_estimator")?,
                    l("vocoder")?,
                    l("idx")?,
                    l("voice")?,
                );
                self.giong = Some(Giong::nap(a, b, c, e, &f, &g)?);
            }
            "nap_trung" => {
                let mut l = |k: &str| self.phan.remove(k).ok_or(format!("thiếu {k}"));
                let (m, t, l2, g) = (l("model")?, l("tokens")?, l("lexicon")?, l("voices")?);
                self.trung = Some(Trung::nap(m, &String::from_utf8_lossy(&t), &String::from_utf8_lossy(&l2), &g)?);
            }
            "doc" => return self.doc(d),
            "giai_ma" => {
                let a = tieng::giai_ma::giai_ma(mang(d, "du"))?.ve_hz(HZ);
                let x = Float32Array::from(&a.mono()[..]);
                let b: JsValue = x.buffer().into();
                return Ok(ra(&[("du", b.clone())], &[b]));
            }
            // một tệp giọng dài: chia cho từng cảnh
            "chia" => {
                let x = song(d, "du");
                let nang: Vec<f32> = json(d, "nang")?;
                let r = tieng::khop::chia(&x, HZ, &nang);
                return Ok(ra(&[("du", serde_json::to_string(&r).unwrap_or_default().into())], &[]));
            }
            "moc" => {
                let x = song(d, "du");
                return Ok(self.goi_giong(x, &chuoi(d, "loi"), &chuoi(d, "ngu")));
            }
            "am" => {
                let a = tieng::giai_ma::giai_ma(mang(d, "du"))?.ve_hz(HZ);
                self.am.insert(chuoi(d, "ten"), Arc::new(a));
            }
            "tron" => {
                let da: DuAn = json(d, "du")?;
                let moc: Vec<Moc> = json(d, "moc")?;
                let g: Array = lay(d, "giong").unchecked_into();
                let giong: Vec<Vec<f32>> =
                    g.iter().map(|v| v.dyn_into::<Float32Array>().map(|a| a.to_vec()).unwrap_or_default()).collect();
                let giong: Vec<&[f32]> = giong.iter().map(Vec::as_slice).collect();
                let nhac = self.am.get(&format!("nhac/{}", da.nhac)).cloned();
                let am = &self.am;
                let k = tron::tron(
                    &da,
                    &moc,
                    &tron::Lieu { giong: &giong, nhac: nhac.as_deref(), vong: so(d, "vong") as f32 },
                    &mut |s| am.get(&format!("tieng/{s}")).cloned(),
                );
                let (a, b) = (Float32Array::from(&k[0][..]), Float32Array::from(&k[1][..]));
                self.ban = Some(k);
                let (a, b): (JsValue, JsValue) = (a.buffer().into(), b.buffer().into());
                return Ok(ra(&[("trai", a.clone()), ("phai", b.clone())], &[a, b]));
            }
            "aac" => {
                let k = self.ban.as_ref().ok_or("chưa trộn tiếng")?;
                let g = tron::nen_aac(k, 160_000);
                let mut du = vec![];
                let mut co: Vec<u32> = vec![];
                for x in &g {
                    co.push(x.len() as u32);
                    du.extend_from_slice(x);
                }
                let (a, b): (JsValue, JsValue) =
                    (Uint8Array::from(&du[..]).buffer().into(), js_sys::Uint32Array::from(&co[..]).buffer().into());
                return Ok(ra(
                    &[("du", a.clone()), ("co", b.clone()), ("so_mau", (k[0].len() as f64).into())],
                    &[a, b],
                ));
            }
            v => return Err(format!("không hiểu lệnh {v}")),
        }
        Ok(ra(&[], &[]))
    }
    /// Đọc lời của một cảnh, trả về sóng âm và mốc từng từ
    fn doc(&mut self, d: &JsValue) -> Result<JsValue, String> {
        let (loi, ngu) = (chuoi(d, "loi"), chuoi(d, "ngu"));
        let (nhanh, cao) = (so(d, "nhanh").clamp(0.5, 2.5) as f32, so(d, "cao").clamp(0.6, 1.6));
        let buoc = so(d, "buoc").clamp(3.0, 12.0) as usize;
        let so_giong = so(d, "giong") as usize;
        let tron_voi = lay(d, "tron").as_f64().map(|v| v as usize);
        let hat = loi::nhip::bam_chu(&loi) as u64;
        let nhanh = nhanh / cao as f32;
        let mut x: Vec<f32> = vec![];
        for (i, c) in loi_van::tach_cau(&loi).iter().enumerate() {
            if i > 0 {
                x.extend(vec![0.0; (HZ as f32 * 0.16) as usize]);
            }
            let y = if ngu == "zh" {
                let t = self.trung.as_mut().ok_or("chưa nạp giọng Trung")?;
                tieng::giai_ma::doi_hz(&t.doc(c, so_giong, nhanh)?, giong::trung::HZ as u32, HZ)
            } else {
                let g = self.giong.as_ref().ok_or("chưa nạp giọng")?;
                let c = loi_van::chuan_doc(c, &ngu);
                let a = &g.chat[so_giong % g.chat.len()];
                let chat = match tron_voi {
                    Some(b) => a.tron(&g.chat[b % g.chat.len()], 0.5),
                    None => a.clone(),
                };
                g.doc(&c, &ngu, &chat, buoc, nhanh, hat)?
            };
            x.extend(tieng::giai_ma::cat_im(&y, HZ, 0.05));
        }
        if (cao - 1.0).abs() > 0.005 {
            x = tieng::giai_ma::doi_nhip(&x, cao);
        }
        Ok(self.goi_giong(x, &loi, &ngu))
    }
    fn goi_giong(&self, x: Vec<f32>, loi: &str, ngu: &str) -> JsValue {
        let dai = x.len() as f32 / HZ as f32;
        let tu = loi_van::moc_tu(loi, ngu, Some((&x, HZ as f32)), dai);
        let m = loi_van::mieng(&x, HZ as f32);
        let a = Float32Array::from(&x[..]);
        let b: JsValue = a.buffer().into();
        ra(
            &[
                ("du", b.clone()),
                ("dai", (dai as f64).into()),
                ("tu", serde_json::to_string(&tu).unwrap_or_default().into()),
                ("mieng", serde_json::to_string(&m).unwrap_or_default().into()),
            ],
            &[b],
        )
    }
}
/// Hình do AI vẽ (SVG) hoặc ảnh người dùng tải lên (điểm ảnh RGBA)
pub fn nap_hinh_rieng(d: &JsValue) {
    let (ma, ten) = (chuoi(d, "ma"), chuoi(d, "ten"));
    if let Ok(px) = lay(d, "anh").dyn_into::<Uint8Array>() {
        let (w, h) = (so(d, "w") as i32, so(d, "h") as i32);
        let mut t = loi::tam::Tam::moi(w, h);
        if px.length() as i32 != w * h * 4 {
            return;
        }
        px.copy_to(t.pm.data_mut());
        for p in t.px() {
            let c = p.to_le_bytes();
            let a = c[3] as u32;
            let f = |v: u8| (v as u32 * a + 127) / 255;
            *p = f(c[0]) | f(c[1]) << 8 | f(c[2]) << 16 | a << 24;
        }
        hinh::dat(hinh::Hinh { ma, ten, w: 32.0, h: 32.0 * h as f32 / w.max(1) as f32, manh: vec![], anh: Some(t) });
    } else if let Some(h) = hinh::doc_svg(&ma, &ten, &chuoi(d, "svg")) {
        hinh::dat(h);
    }
}
