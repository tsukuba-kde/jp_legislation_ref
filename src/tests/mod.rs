//! テスト

mod egov;
mod law_number;
mod law_parse_ref;
mod parse_ref;

/// テストで使う型・関数をまとめて読み込むためのモジュール
pub(crate) mod prelude {
  pub use crate::date::*;
  pub use crate::expand::*;
  pub use crate::joukou::*;
  pub use crate::law::*;
  pub use crate::law_name::*;
  pub use crate::link_text::*;
  pub use crate::number::*;
  pub use crate::parse_ref::*;
  pub use crate::position::*;
  pub use crate::relative::*;
  pub use crate::text_util::*;
}
