//! 日付（西暦）
//!
//! 元実装では`japanese_law_id::Date`を使っていたが，参照抽出に必要なのは
//! 「西暦の年月日を保持し，`YYYYMMDD`形式の文字列にできること」だけなので最小限の型で置き換えている．
//! JSONへの出力形式（`{"year":..,"month":..,"day":..}`）は元実装と同じ．

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
pub struct Date {
  pub year: usize,
  pub month: usize,
  pub day: usize,
}

impl Date {
  /// 西暦から作成する
  pub fn new_ad(year: usize, month: usize, day: usize) -> Self {
    Self { year, month, day }
  }

  /// `YYYYMMDD`形式の文字列にする（e-Govのフォルダ名に使われている形式）
  pub fn joined_str(&self) -> String {
    format!("{:0>4}{:0>2}{:0>2}", self.year, self.month, self.day)
  }

  /// `YYYYMMDD`形式の文字列から作成する
  pub fn from_joined_str(s: &str) -> Option<Self> {
    if s.len() != 8 || !s.is_ascii() {
      return None;
    }
    let year = s[0..4].parse().ok()?;
    let month = s[4..6].parse().ok()?;
    let day = s[6..8].parse().ok()?;
    Some(Self::new_ad(year, month, day))
  }
}
