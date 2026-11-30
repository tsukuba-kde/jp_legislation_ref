//! テキスト中の位置

use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

/// テキスト中の範囲．
///
/// - 単位は**文字（Unicodeコードポイント）**であり，バイト位置ではない
///   （Pythonの`str`のインデックスと一致する）
/// - `start`・`end`ともに**両端を含む**（閉区間）．
///   Pythonのスライスで取り出す場合は`text[start:end + 1]`になる
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub struct Position {
  pub start: usize,
  pub end: usize,
}

/// 開始位置で比較する．
///
/// 元実装の挙動をそのまま残しているため，`start`が同じで`end`が異なる場合は常に`Greater`になる
/// （全順序ではない）．ソート対象は重複解消済みのリストであり`start`が同じ要素は実質的に現れないため，
/// Pythonではソートキーを`start`にすればよい．
impl Ord for Position {
  fn cmp(&self, other: &Self) -> Ordering {
    if self.start == other.start && self.end == other.end {
      Ordering::Equal
    } else if self.start < other.start {
      Ordering::Less
    } else {
      Ordering::Greater
    }
  }
}

impl PartialOrd for Position {
  fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
    Some(self.cmp(other))
  }
}
