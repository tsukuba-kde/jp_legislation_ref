//! 法令およびその中の位置（編・章・節・款・目・条・項）を表す型

use crate::date::Date;
use crate::number::Number;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

/// 法令の種類．
///
/// `japanese_law_xml_schema::law::LawType`と同じ値を持つが，参照抽出のコア部分が
/// XMLスキーマのクレートに依存しないように独立した型として定義している．
/// JSONへの出力は`"Act"`のような文字列になる．
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum LawType {
  /// 憲法
  Constitution,
  /// 法律
  Act,
  /// 政令・太政官布告など
  CabinetOrder,
  /// 勅令
  ImperialOrder,
  /// 府省令
  MinisterialOrdinance,
  /// 規則
  Rule,
  /// その他
  Misc,
}

/// 法令の階層．上から順に編・章・節・款・目・条・項．
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
pub enum ArticleLayer {
  /// 編
  Part,
  /// 章
  Chapter,
  /// 節
  Section,
  /// 款
  Subsection,
  /// 目
  Division,
  /// 条
  Article,
  /// 項
  Paragraph,
}

impl ArticleLayer {
  /// 範囲の始端と終端の階層から，範囲を展開するときに使う階層を決める．
  ///
  /// 基本的には`other`を採用するが，章・節が自分より上の階層と組み合わさったときは自分を採用する．
  /// （元実装の挙動をそのまま残している．単純な「深い方」とは一部異なる点に注意）
  pub fn bottom(&self, other: Self) -> Self {
    match (self, other) {
      (Self::Part, _) => other,
      (Self::Chapter, Self::Part) => Self::Chapter,
      (Self::Chapter, _) => other,
      (Self::Section, Self::Part) => Self::Section,
      (Self::Section, Self::Chapter) => Self::Section,
      (Self::Section, _) => other,
      (Self::Subsection, _) => other,
      (Self::Division, _) => other,
      (Self::Article, _) => other,
      (Self::Paragraph, _) => Self::Paragraph,
    }
  }
}

/// 法令，あるいは法令中の一箇所（編・章・節・款・目・条・項）を表す．
///
/// 番号のフィールドがすべて`None`なら法令全体を表す．
/// 「第三条第二項」なら`article_number`と`paragraph_number`だけが埋まる
/// （条を指すときは編・章などの番号は埋めないことが多い）．
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Law {
  /// 法令のバージョンの日付（e-Govのフォルダ名に含まれる日付）
  pub date: Date,
  /// 法令名．法令名が無く，法令番号だけのときもある
  pub name: Option<String>,
  /// 法令ID（例: `129AC0000000089`）
  pub law_id: String,
  /// 法令番号（例: `明治二十九年法律第八十九号`）
  pub law_id_text: String,
  /// 改正法令ID（e-Govのフォルダ名の末尾）
  pub patch_id: Option<String>,
  pub law_type: LawType,
  /// 編
  pub part_number: Option<Number>,
  /// 章
  pub chapter_number: Option<Number>,
  /// 節
  pub section_number: Option<Number>,
  /// 款
  pub subsection_number: Option<Number>,
  /// 目
  pub division_number: Option<Number>,
  /// 条
  pub article_number: Option<Number>,
  /// 項
  pub paragraph_number: Option<usize>,
  /// 項の本文．参照の抽出対象になる
  pub paragraph_text: Option<String>,
  /// 前文かどうか
  pub preamble: bool,
  /// 附則かどうか
  pub husoku: bool,
}

/// 改正法令IDが無いときに使うダミーの値
pub const NO_PATCH_ID: &str = "000000000000000";

impl Law {
  pub fn new(
    date: Date,
    name: Option<String>,
    law_id: String,
    law_id_text: String,
    law_type: LawType,
  ) -> Self {
    Self {
      date,
      name,
      law_id,
      law_id_text,
      patch_id: None,
      law_type,
      part_number: None,
      chapter_number: None,
      section_number: None,
      subsection_number: None,
      division_number: None,
      article_number: None,
      paragraph_number: None,
      paragraph_text: None,
      preamble: false,
      husoku: false,
    }
  }

  /// 条番号の文字列（ログ出力用）
  pub fn article_number_str(&self) -> Option<String> {
    self
      .article_number
      .as_ref()
      .map(|num| format!("article{}", num.num_str()))
  }

  /// 項番号の文字列（ログ出力用）
  pub fn paragraph_number_str(&self) -> Option<String> {
    self.paragraph_number.map(|num| format!("paragraph{}", num))
  }

  /// `{法令ID}_{日付}_{改正法令ID}`形式の文字列．e-Govのフォルダ名と一致し，
  /// 法令のバージョンを特定するキーとして使う
  pub fn law_and_patch_id(&self) -> String {
    format!(
      "{}_{}_{}",
      self.law_id,
      self.date.joined_str(),
      self.patch_id.as_deref().unwrap_or(NO_PATCH_ID),
    )
  }

  /// 番号が埋まっている一番下の階層
  pub fn bottom_layer(&self) -> ArticleLayer {
    if self.paragraph_number.is_some() {
      ArticleLayer::Paragraph
    } else if self.article_number.is_some() {
      ArticleLayer::Article
    } else if self.division_number.is_some() {
      ArticleLayer::Division
    } else if self.subsection_number.is_some() {
      ArticleLayer::Subsection
    } else if self.section_number.is_some() {
      ArticleLayer::Section
    } else if self.chapter_number.is_some() {
      ArticleLayer::Chapter
    } else {
      ArticleLayer::Part
    }
  }

  /// 本則・附則の区別と，指定した階層までの番号が一致するかどうか．
  ///
  /// 本則と附則は条番号が重複しうる（本則の第九条と附則の第九条）ので，まず附則かどうかで区別する．
  /// 範囲の展開（[`Law::layer_filter`]，[`crate::expand::expand_law_range_with_layer`]）で使う．
  pub fn eq_with_layer(&self, other: &Self, layer: ArticleLayer) -> bool {
    self.husoku == other.husoku && self.eq_numbers_with_layer(other, layer)
  }

  /// 指定した階層までの番号が一致するかどうか（本則・附則の区別はしない）．
  ///
  /// 編〜目は上位の階層の番号もすべて比較するが，条・項は条番号（と項番号）だけを比較する
  /// （条番号は本則・附則それぞれの中で一意なので）．
  /// 「前条」「次章」などの解決（[`crate::relative`]）で使う．元実装のそれらの関数は
  /// 附則かどうかを別に比較しており，重複の除去では附則かどうかを見ていないため，こちらを使う．
  pub fn eq_numbers_with_layer(&self, other: &Self, layer: ArticleLayer) -> bool {
    match layer {
      ArticleLayer::Part => self.part_number == other.part_number,
      ArticleLayer::Chapter => {
        self.eq_numbers_with_layer(other, ArticleLayer::Part)
          && self.chapter_number == other.chapter_number
      }
      ArticleLayer::Section => {
        self.eq_numbers_with_layer(other, ArticleLayer::Chapter)
          && self.section_number == other.section_number
      }
      ArticleLayer::Subsection => {
        self.eq_numbers_with_layer(other, ArticleLayer::Section)
          && self.subsection_number == other.subsection_number
      }
      ArticleLayer::Division => {
        self.eq_numbers_with_layer(other, ArticleLayer::Subsection)
          && self.division_number == other.division_number
      }
      ArticleLayer::Article => self.article_number == other.article_number,
      ArticleLayer::Paragraph => {
        self.article_number == other.article_number
          && self.paragraph_number == other.paragraph_number
      }
    }
  }

  /// 本則・附則の区別と，指定した階層までの番号で比較する．本則が附則より前，`None`は`Some`より前になる
  pub fn cmp_with_layer(&self, other: &Self, layer: ArticleLayer) -> Ordering {
    // 本則と附則は条番号が重複しうるため，範囲の展開で互いを取り違えないよう，まず附則かどうかで比較する
    if self.husoku != other.husoku {
      return self.husoku.cmp(&other.husoku);
    }
    match layer {
      ArticleLayer::Part => self.part_number.cmp(&other.part_number),
      ArticleLayer::Chapter => {
        if self.part_number == other.part_number {
          self.chapter_number.cmp(&other.chapter_number)
        } else {
          self.part_number.cmp(&other.part_number)
        }
      }
      ArticleLayer::Section => {
        if self.eq_numbers_with_layer(other, ArticleLayer::Chapter) {
          self.section_number.cmp(&other.section_number)
        } else {
          self.cmp_with_layer(other, ArticleLayer::Chapter)
        }
      }
      ArticleLayer::Subsection => {
        if self.eq_numbers_with_layer(other, ArticleLayer::Section) {
          self.subsection_number.cmp(&other.subsection_number)
        } else {
          self.cmp_with_layer(other, ArticleLayer::Section)
        }
      }
      ArticleLayer::Division => {
        if self.eq_numbers_with_layer(other, ArticleLayer::Subsection) {
          self.division_number.cmp(&other.division_number)
        } else {
          self.cmp_with_layer(other, ArticleLayer::Subsection)
        }
      }
      ArticleLayer::Article => self.article_number.cmp(&other.article_number),
      ArticleLayer::Paragraph => {
        if self.article_number == other.article_number {
          self.paragraph_number.cmp(&other.paragraph_number)
        } else {
          self.article_number.cmp(&other.article_number)
        }
      }
    }
  }

  /// 指定した階層より下の番号をすべて`None`にしたものを返す．
  /// 例えば`ArticleLayer::Chapter`なら，節・款・目・条・項の番号を消す．
  /// （Pythonでは`dataclasses.replace`で同じことができる）
  pub fn clear_below(&self, layer: ArticleLayer) -> Self {
    let mut l = self.clone();
    if layer < ArticleLayer::Chapter {
      l.chapter_number = None;
    }
    if layer < ArticleLayer::Section {
      l.section_number = None;
    }
    if layer < ArticleLayer::Subsection {
      l.subsection_number = None;
    }
    if layer < ArticleLayer::Division {
      l.division_number = None;
    }
    if layer < ArticleLayer::Article {
      l.article_number = None;
    }
    if layer < ArticleLayer::Paragraph {
      l.paragraph_number = None;
    }
    l
  }

  /// 編〜項の番号をすべて`None`にしたものを返す（前文・附則などのフラグはそのまま）
  pub fn clear_numbers(&self) -> Self {
    Law {
      part_number: None,
      ..self.clear_below(ArticleLayer::Part)
    }
  }

  /// 条・項の番号を持つものだけを取り出し，指定した階層で重複を除いたリストを返す
  pub fn layer_filter(list: &[Self], layer: ArticleLayer) -> Vec<Self> {
    let mut l = list
      .iter()
      .filter(|l| l.article_number.is_some() && l.paragraph_number.is_some())
      .cloned()
      .collect::<Vec<_>>();
    l.sort();
    l.dedup_by(|l1, l2| l1.eq_with_layer(l2, layer));
    l
  }

  /// 番号などの位置情報を取り除いた，法令全体を表す値を返す
  pub fn law_info(&self) -> Self {
    Law {
      patch_id: None,
      part_number: None,
      chapter_number: None,
      section_number: None,
      subsection_number: None,
      division_number: None,
      article_number: None,
      paragraph_number: None,
      paragraph_text: None,
      preamble: false,
      husoku: false,
      ..self.clone()
    }
  }
}

/// 法令中の位置の順序．
///
/// 本則 < 附則 とし，その中では条番号（`None`が先），項番号（`None`が先）の順で比較する．
/// 編・章などの番号は比較に使わない（条番号は法令全体で一意なので）．
/// Pythonでは`(husoku, article_number is not None, article_number, paragraph_number is not None, paragraph_number)`
/// のようなタプルをソートキーにすれば同じ順序になる．
impl Ord for Law {
  fn cmp(&self, other: &Self) -> Ordering {
    self
      .husoku
      .cmp(&other.husoku)
      .then_with(|| self.article_number.cmp(&other.article_number))
      .then_with(|| self.paragraph_number.cmp(&other.paragraph_number))
  }
}

/// 法令のバージョン・種類と，本則/附則・条・項の番号が一致すれば等しいとみなす．
/// 編・章などの番号や法令名は比較に使わない（元実装の挙動）．
impl PartialEq for Law {
  fn eq(&self, other: &Self) -> bool {
    self.husoku == other.husoku
      && self.article_number == other.article_number
      && self.paragraph_number == other.paragraph_number
      && self.date == other.date
      && self.law_id == other.law_id
      && self.law_id_text == other.law_id_text
      && self.patch_id == other.patch_id
      && self.law_type == other.law_type
  }
}

impl Eq for Law {}

impl PartialOrd for Law {
  fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
    Some(self.cmp(other))
  }
}
