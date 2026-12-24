//! Video mẫu: mỗi kiểu hình một video ngắn, lời đọc đã thu sẵn, có bản dịch cho một số video.
use crate::{js::*, may::May};
use leptos::prelude::*;
use loi::canh::*;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, rc::Rc};

/// Một dòng trong danh sách video mẫu
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Mau {
    pub ma: String,
    pub ten: String,
    pub ta: String,
    pub repo: u8,
    pub kieu: String,
    pub dinh_dang: String,
    pub giay: f32,
    /// các thứ tiếng có sẵn
    pub ngu: Vec<String>,
}
/// Tệp của một video mẫu: dự án gốc tiếng Việt kèm các bản dịch
#[derive(Clone, Default, Deserialize)]
#[serde(default)]
struct Tep {
    du_an: DuAn,
    dich: HashMap<String, DuAn>,
}

impl May {
    pub async fn nap_mau(&self) {
        if let Ok(t) = tai_chu("mau/muc_luc.json").await {
            if let Ok(v) = serde_json::from_str::<Vec<Mau>>(&t) {
                self.s.mau.set(v);
            }
        }
    }
    async fn doc_mau(&self, ma: &str) -> Result<Tep, String> {
        serde_json::from_str(&tai_chu(&format!("mau/{ma}.json")).await?).map_err(|e| format!("Video mẫu hỏng: {e}"))
    }
    /// Mở một video mẫu. Thứ tiếng không có sẵn thì mở bản tiếng Việt.
    pub async fn mo_mau(self: &Rc<Self>, ma: &str, ngu: &str, phat: bool) -> Result<(), String> {
        let t = self.doc_mau(ma).await?;
        let mut d = t.dich.get(ngu).cloned().unwrap_or(t.du_an);
        d.ma = format!("mau/{ma}");
        self.mo_du_an(d);
        if phat {
            // chờ dựng xong bản đầu rồi mới phát
            let p = self.phien.get();
            for _ in 0..60 {
                cho(50).await;
                if self.phien.get() != p {
                    break;
                }
            }
            let ds = self.s.da.with_untracked(|d| (0..d.canh.len()).collect::<Vec<_>>());
            if self.s.da.with_untracked(|d| d.canh.iter().all(|c| !c.am.is_empty())) {
                let _ = self.doc_canh(ds).await;
                cho(200).await;
            }
            self.clone().phat().await;
        }
        Ok(())
    }
    /// Bản dịch có sẵn của video mẫu đang mở
    pub async fn mau_dich(&self, ngu: &str) -> Option<DuAn> {
        let ma = self.s.da.with_untracked(|d| d.ma.strip_prefix("mau/").map(String::from))?;
        let t = self.doc_mau(&ma).await.ok()?;
        let mut d = if ngu == "vi" { t.du_an } else { t.dich.get(ngu).cloned()? };
        d.ma = format!("mau/{ma}");
        Some(d)
    }
}
