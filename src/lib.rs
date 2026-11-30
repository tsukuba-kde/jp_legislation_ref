//! e-Gov法令XMLから，法令間・法令内の参照（引用）を抽出するライブラリ．
//!
//! 処理の流れは次の通り（詳細は`README.md`と`docs/algorithm.md`を参照）．
//!
//! 1. [`egov`] … e-Govの法令XMLを読み込み，項（段落）単位の[`Law`]の列に変換する
//! 2. [`parse_ref::parse_ref`] … 項ごとに以下を行う
//!    1. [`law_name`] … 法令名・法令番号・略称を検索する
//!    2. [`link_text`] … 「同法」「前条」「この項」などの相対参照の語を検索する
//!    3. [`joukou`] … 「第◯条第◯項」などの条項番号を，並列・範囲・括弧書きを考慮しながら読み取る
//!    4. [`expand`]・[`relative`] … 相対的な参照を絶対的な参照（[`Law`]）に解決し，範囲を展開する
//!
//! # Python移植について
//!
//! 各モジュールはPythonのモジュール1つに対応させることを想定している．
//! コアのアルゴリズムはすべて同期の純粋関数で書かれており，非同期処理は`main.rs`（CLI）にしかない．
//! 文字列中の位置（[`Position`]）はすべて**文字（Unicodeコードポイント）単位**であり，
//! Pythonの`str`のインデックスとそのまま一致する．

pub mod context;
pub mod date;
pub mod egov;
pub mod error;
pub mod expand;
pub mod joukou;
pub mod law;
pub mod law_name;
pub mod link_text;
pub mod number;
pub mod parse_ref;
pub mod position;
pub mod relative;
pub mod text_util;

pub use date::Date;
pub use error::RefError;
pub use law::{ArticleLayer, Law, LawType};
pub use number::Number;
pub use parse_ref::{LawLink, LawLinkType, parse_ref};
pub use position::Position;

#[cfg(test)]
mod tests;
