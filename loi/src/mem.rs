//! Đọc JSON "mềm". AI hay trả null thay cho rỗng, 42 thay cho "42", một món thay cho cả danh sách,
//! tên tiếng Việt thay cho mã. Các hàm ở đây nắn về đúng kiểu, để một chỗ lệch không làm hỏng cả câu trả lời.
use crate::canh::So;
use serde::{de::DeserializeOwned, Deserialize, Deserializer};
use serde_json::{json, Value};

/// Thứ gì cũng thành chữ
pub fn thanh_chu(v: &Value) -> String {
    match v {
        Value::Null | Value::Bool(false) => String::new(),
        Value::Bool(true) => "1".into(),
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Array(a) => a.iter().map(thanh_chu).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", "),
        Value::Object(o) => ["loi", "cau", "noi", "chu", "ten", "ma", "e", "gt", "text"]
            .iter()
            .find_map(|k| o.get(*k))
            .or_else(|| o.values().find(|v| v.is_string()))
            .map(thanh_chu)
            .unwrap_or_default(),
    }
}
pub fn thanh_so(v: &Value) -> f64 {
    match v {
        Value::Number(n) => n.as_f64().unwrap_or(0.0),
        Value::String(s) => crate::loi_van::doc_so(s).unwrap_or(0.0) as f64,
        Value::Bool(true) => 1.0,
        _ => 0.0,
    }
}
pub fn thanh_co(v: &Value) -> bool {
    match v {
        Value::Bool(b) => *b,
        Value::String(s) => matches!(crate::chu::bo_dau(s.trim()).as_str(), "true" | "1" | "co" | "yes" | "dung"),
        v => thanh_so(v) != 0.0,
    }
}

pub fn chu<'a, D: Deserializer<'a>>(d: D) -> Result<String, D::Error> {
    Ok(thanh_chu(&Value::deserialize(d)?))
}
/// Mã ngắn hoặc màu: chữ "rỗng", "không", "none" cũng là để trống
pub fn ma<'a, D: Deserializer<'a>>(d: D) -> Result<String, D::Error> {
    let s = thanh_chu(&Value::deserialize(d)?).trim().to_string();
    let trong = matches!(crate::chu::bo_dau(&s).as_str(), "rong" | "trong" | "khong" | "none" | "null" | "-");
    Ok(if trong { String::new() } else { s })
}
pub fn so<'a, D: Deserializer<'a>>(d: D) -> Result<f32, D::Error> {
    Ok(thanh_so(&Value::deserialize(d)?) as f32)
}
pub fn nguyen<'a, D: Deserializer<'a>>(d: D) -> Result<usize, D::Error> {
    Ok(thanh_so(&Value::deserialize(d)?).max(0.0) as usize)
}
pub fn co<'a, D: Deserializer<'a>>(d: D) -> Result<bool, D::Error> {
    Ok(thanh_co(&Value::deserialize(d)?))
}
/// Danh sách: món nào hỏng thì bỏ món đó
pub fn ds<'a, D: Deserializer<'a>, T: DeserializeOwned>(d: D) -> Result<Vec<T>, D::Error> {
    let v = Value::deserialize(d)?;
    let doc = |x: Value| if x.is_null() { None } else { serde_json::from_value(x).ok() };
    Ok(match v {
        Value::Array(a) => a.into_iter().filter_map(doc).collect(),
        x => doc(x).into_iter().collect(),
    })
}
/// Danh sách chữ, giữ cả chữ rỗng để không lệch thứ tự. Một đoạn nhiều dòng thì mỗi dòng là một món
pub fn ds_chu<'a, D: Deserializer<'a>>(d: D) -> Result<Vec<String>, D::Error> {
    Ok(match Value::deserialize(d)? {
        Value::Null => vec![],
        Value::Array(a) => a.iter().map(thanh_chu).collect(),
        Value::String(s) => s.lines().map(String::from).collect(),
        v => vec![thanh_chu(&v)],
    })
}
fn boc_ds<T: DeserializeOwned>(v: Value, khoa: &str) -> Vec<T> {
    let v = match v {
        Value::Array(a) => a,
        Value::Null => vec![],
        v => vec![v],
    };
    v.into_iter()
        .map(|x| if x.is_string() || x.is_number() { json!({ khoa: x }) } else { x })
        .filter_map(|x| serde_json::from_value(x).ok())
        .collect()
}
/// Danh sách hình: chỉ ghi "🐈" cũng hiểu là {"e": "🐈"}
pub fn ds_hinh<'a, D: Deserializer<'a>, T: DeserializeOwned>(d: D) -> Result<Vec<T>, D::Error> {
    Ok(boc_ds(Value::deserialize(d)?, "e"))
}
/// Danh sách người: chỉ ghi "chay" cũng hiểu là {"dang": "chay"}
pub fn ds_nguoi<'a, D: Deserializer<'a>, T: DeserializeOwned>(d: D) -> Result<Vec<T>, D::Error> {
    Ok(boc_ds(Value::deserialize(d)?, "dang"))
}
/// Con số to: chỉ ghi "8.848" cũng được
pub fn so_dat<'a, D: Deserializer<'a>>(d: D) -> Result<So, D::Error> {
    Ok(match Value::deserialize(d)? {
        v @ Value::Object(_) => serde_json::from_value(v).unwrap_or_default(),
        v => So { gt: thanh_chu(&v), dv: String::new() },
    })
}

/// Bỏ mọi null, để chỗ đó lấy giá trị mặc định
pub fn bo_null(v: &mut Value) {
    match v {
        Value::Object(o) => {
            o.retain(|_, x| !x.is_null());
            o.values_mut().for_each(bo_null);
        }
        Value::Array(a) => a.iter_mut().for_each(bo_null),
        _ => {}
    }
}
fn ren(s: &str) -> String {
    let t: String = crate::chu::bo_dau(s).chars().map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect();
    t.split_whitespace().collect::<Vec<_>>().join("_")
}
/// Tìm mã trong bảng (mã, tên): chịu được "Phóng to", "phong-to", "phong_to (soi gần)"
pub fn khop<'a>(s: &str, bang: impl Iterator<Item = (&'a str, &'a str)>) -> Option<&'a str> {
    let t = s.trim();
    let bang: Vec<_> = bang.collect();
    if let Some(x) = bang.iter().find(|x| x.0 == t) {
        return Some(x.0);
    }
    let (ca, dau) = (ren(t), ren(t.split(['(', ':', ',', '–', '—']).next().unwrap_or("")));
    if ca.is_empty() {
        return None;
    }
    let tim = |r: &str| bang.iter().find(|x| ren(x.0) == r || ren(x.1) == r).map(|x| x.0);
    tim(&ca).or_else(|| tim(&dau))
}

#[cfg(test)]
mod thu {
    use crate::{canh::*, nguoi::NhanVat};
    use serde_json::json;

    #[test]
    fn canh_lech_mau() {
        let c: Canh = serde_json::from_value(json!({
            "bo_cuc": "so_lon", "chu": null, "hinh": ["🐈", {"e": "🐕", "gt": "1.200"}, null, 7.5], "nguoi": {"dang": "chay", "noi": true, "ai": "rỗng"},
            "so": 8848, "tieng": ["kinh_vo@rơi", "gio"], "nghi": "2,5"
        }))
        .unwrap();
        assert_eq!((c.hinh.len(), c.hinh[0].e.as_str(), c.hinh[1].gt), (3, "🐈", 1200.0));
        assert_eq!((c.nguoi[0].dang.as_str(), c.nguoi[0].noi.as_str(), c.nguoi[0].ai.as_str()), ("chay", "1", ""));
        assert_eq!((c.so.gt.as_str(), c.tieng.as_str(), c.nghi), ("8848", "kinh_vo@rơi, gio", 2.5));
        let c: Canh =
            serde_json::from_value(json!({"hinh": null, "nguoi": "vay", "so": {"gt": 12, "dv": null}})).unwrap();
        assert_eq!((c.nguoi[0].dang.as_str(), c.so.gt.as_str(), c.so.dv.as_str()), ("vay", "12", ""));
    }
    #[test]
    fn nhan_vat_lech_mau() {
        let n: NhanVat = serde_json::from_value(json!({
            "ma": 5, "ten": "Mèo", "mu": null, "kinh": "rỗng", "rau": "false", "an_mat": 1, "co": "1.1", "manh": [{"gan": "than", "svg": "<path/>"}, 3]
        }))
        .unwrap();
        assert_eq!((n.ma.as_str(), n.mu.as_str(), n.kinh.as_str(), n.rau, n.an_mat), ("5", "", "", false, true));
        assert_eq!((n.co, n.manh.len()), (1.1, 1));
    }
    #[test]
    fn khop_ma() {
        let b = || BO_CUC.iter().map(|b| (b.0, b.1));
        assert_eq!(super::khop("phong_to", b()), Some("phong_to"));
        assert_eq!(super::khop("Soi gần", b()), Some("phong_to"));
        assert_eq!(super::khop("phong-to (kính lúp)", b()), Some("phong_to"));
        assert_eq!(super::khop("bay lên trời", b()), None);
        assert_eq!(super::khop("", b()), None);
    }
}
