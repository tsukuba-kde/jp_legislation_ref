//! 参照抽出中に発生するエラー

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RefError {
  /// 「同法」「同条」などが指す直前の参照が見つからなかった
  #[error("Not found previous link")]
  NotFoundPreviousLink,
  /// 「前条」「前章」などが指す条・章などが見つからなかった
  #[error("Not found previous jou")]
  NotFoundPreviousJou,
  /// 「前項」が指す項が見つからなかった
  #[error("Not found previous kou")]
  NotFoundPreviousKou,
  /// 「次条」「次章」などが指す条・章などが見つからなかった
  #[error("Not found next jou")]
  NotFoundNextJou,
  /// 「次項」が指す項が見つからなかった
  #[error("Not found next kou")]
  NotFoundNextKou,
  /// 漢数字の解釈に失敗した
  #[error("Kansuji parse error: {str}")]
  KansujiParseError { str: String },
  /// 「第◯条」などの番号として解釈できなかった
  #[error("No joukou number")]
  NoJoukouNumber,
}
