//! 見つかった参照（[`FindLink`]）を，参照先の[`Law`]に解決する

use crate::error::RefError;
use crate::law::{ArticleLayer, Law, LawType};
use crate::link_text::{FindLink, FindLinkText};
use crate::number::Number;
use crate::parse_ref::{LawLink, LawLinkType};
use crate::position::Position;
use crate::relative::{
  next_paragraph, next_structure, previous_all_article, previous_all_paragraph, previous_paragraph,
  previous_structure,
};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

/// 直前にある参照の情報．
/// 「同法」「同令」「同規則」「同条・同項」にそれぞれ対応する
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct PreviousLink {
  /// 「同法」に対応する，参照元の法令とは違う法律
  pub previous_other_law: Option<LawLink>,
  /// 「同令」に対応する，参照元の法令とは違う政令・勅令・府省令・規則
  pub previous_other_rei: Option<LawLink>,
  /// 「同規則」に対応する，参照元の法令とは違う規則（または名前に「規則」を含むもの）
  pub previous_other_kisoku: Option<LawLink>,
  /// 「同条」・「同項」などに対応する，直前の参照
  pub previous_link: Option<LawLink>,
}

/// `slot`の参照より後ろにあり，かつ`start`より前で終わる参照`l`があれば，`slot`を`l`で更新する．
///
/// `slot`が空の場合は位置に関係なく`l`を入れる（元実装の挙動をそのまま残している）
fn update_nearest(slot: &mut Option<LawLink>, l: &LawLink, start: usize) {
  match slot {
    Some(f_l) => {
      if f_l.position.end < l.position.start && l.position.end < start {
        *slot = Some(l.clone())
      }
    }
    None => *slot = Some(l.clone()),
  }
}

/// 同じ項の中ですでに見つかった参照（`list`）から，`now_pos`の直前にある参照を探す
pub fn find_previous_link(list: &[LawLink], now_pos: Position, paragraph: &Law) -> PreviousLink {
  let start = now_pos.start;
  let mut previous_other_law: Option<LawLink> = None;
  let mut previous_other_rei: Option<LawLink> = None;
  let mut previous_other_kisoku: Option<LawLink> = None;
  let mut previous_link: Option<LawLink> = None;
  for l in list.iter() {
    // 直前の参照を取る
    update_nearest(&mut previous_link, l, start);

    let is_other_law = l.to.law_id != paragraph.law_id;

    // 直前の，参照元とは別の法律への参照を取る
    if is_other_law && l.to.law_type == LawType::Act {
      update_nearest(&mut previous_other_law, l, start);
    }

    // 直前の，参照元とは別の令（政令・勅令・府省令・規則）への参照を取る
    if is_other_law
      && matches!(
        l.to.law_type,
        LawType::CabinetOrder
          | LawType::ImperialOrder
          | LawType::MinisterialOrdinance
          | LawType::Rule
      )
    {
      update_nearest(&mut previous_other_rei, l, start);
    }

    // 直前の，参照元とは別の規則への参照を取る
    if is_other_law
      && (l.to.law_type == LawType::Rule || l.to.name.as_ref().is_some_and(|s| s.contains("規則")))
    {
      update_nearest(&mut previous_other_kisoku, l, start);
    }
  }

  PreviousLink {
    previous_other_law,
    previous_other_rei,
    previous_other_kisoku,
    previous_link,
  }
}

/// 範囲で与えられたものを個別の条項に展開する．
///
/// `to_article_list`（参照先の法令の条項のリスト）のうち，`layer`の階層で`start`以上`end`以下のものを返す
pub fn expand_law_range_with_layer(
  start: &Law,
  end: &Law,
  layer: ArticleLayer,
  to_article_list: &[Law],
) -> Vec<Law> {
  Law::layer_filter(to_article_list, layer)
    .iter()
    .filter(|l| {
      start.cmp_with_layer(l, layer) != Ordering::Greater
        && l.cmp_with_layer(end, layer) != Ordering::Greater
    })
    .map(|l| l.clear_below(layer))
    .collect()
}

/// `base`の編〜項の番号を置き換えたものを返す
#[allow(clippy::too_many_arguments)]
fn with_numbers(
  base: &Law,
  part: &Option<Number>,
  chapter: &Option<Number>,
  section: &Option<Number>,
  subsection: &Option<Number>,
  division: &Option<Number>,
  article: &Option<Number>,
  paragraph: &Option<usize>,
) -> Law {
  Law {
    part_number: part.clone(),
    chapter_number: chapter.clone(),
    section_number: section.clone(),
    subsection_number: subsection.clone(),
    division_number: division.clone(),
    article_number: article.clone(),
    paragraph_number: *paragraph,
    ..base.clone()
  }
}

/// 見つかった相対的な参照を絶対的な参照に変換する．
///
/// - `previous_link`: 同じ項の中で直前にある参照（「同法」などの解決に使う）
/// - `from`: 参照元の項
/// - `from_article_list`: 参照元の法令の条項のリスト（ソート済み．「前条」などの解決に使う）
///
/// 「前三条」のように複数の条項を指す場合があるため，結果はリストで返す
pub fn expand_find_link(
  find: &FindLink,
  previous_link: &PreviousLink,
  from: &Law,
  from_article_list: &[Law],
) -> Result<Vec<LawLink>, RefError> {
  let to_list: Vec<Law> = match &find.find_law_link {
    FindLinkText::Law(l) => vec![*l.clone()],
    FindLinkText::Preamble => {
      let l = previous_link
        .previous_link
        .as_ref()
        .ok_or(RefError::NotFoundPreviousLink)?;
      vec![Law {
        preamble: true,
        ..l.to.clear_numbers()
      }]
    }
    FindLinkText::JouKou {
      part,
      chapter,
      section,
      subsection,
      division,
      article,
      paragraph,
      husoku,
    } => {
      if part.is_none()
        && chapter.is_none()
        && section.is_none()
        && subsection.is_none()
        && division.is_none()
        && article.is_none()
        && paragraph.is_some()
        && !*husoku
        && from.article_number.is_some()
      {
        // 条の内部で「第一項」などがあった場合は，その条の項番号のことになる
        // 例：鉄道運輸規程（昭和十七年鉄道省令第三号）第十条第三項 <https://laws.e-gov.go.jp/law/317M10000800003>
        vec![Law {
          paragraph_number: *paragraph,
          ..from.clone()
        }]
      } else {
        vec![Law {
          husoku: *husoku,
          ..with_numbers(
            from, part, chapter, section, subsection, division, article, paragraph,
          )
        }]
      }
    }
    FindLinkText::Douhou {
      part,
      chapter,
      section,
      subsection,
      division,
      article,
      paragraph,
    }
    | FindLinkText::Dourei {
      part,
      chapter,
      section,
      subsection,
      division,
      article,
      paragraph,
    }
    | FindLinkText::Doukisoku {
      part,
      chapter,
      section,
      subsection,
      division,
      article,
      paragraph,
    } => {
      let previous = match &find.find_law_link {
        FindLinkText::Douhou { .. } => &previous_link.previous_other_law,
        FindLinkText::Dourei { .. } => &previous_link.previous_other_rei,
        _ => &previous_link.previous_other_kisoku,
      };
      let l = previous.as_ref().ok_or(RefError::NotFoundPreviousLink)?;
      vec![with_numbers(
        &l.to, part, chapter, section, subsection, division, article, paragraph,
      )]
    }
    FindLinkText::Doujou { kou } => {
      let l = previous_link
        .previous_link
        .as_ref()
        .ok_or(RefError::NotFoundPreviousLink)?;
      vec![Law {
        paragraph_number: *kou,
        ..l.to.clone()
      }]
    }
    FindLinkText::Doukou => {
      let l = previous_link
        .previous_link
        .as_ref()
        .ok_or(RefError::NotFoundPreviousLink)?;
      vec![l.to.clone()]
    }
    FindLinkText::ThisLaw => vec![Law {
      husoku: false,
      ..from.clear_numbers()
    }],
    FindLinkText::ThisPart => vec![from.clear_below(ArticleLayer::Part)],
    FindLinkText::ThisChapter => vec![from.clear_below(ArticleLayer::Chapter)],
    FindLinkText::ThisSection => vec![from.clear_below(ArticleLayer::Section)],
    FindLinkText::ThisSubsection => vec![from.clear_below(ArticleLayer::Subsection)],
    FindLinkText::ThisDivision => vec![from.clear_below(ArticleLayer::Division)],
    FindLinkText::ThisArticle => vec![from.clear_below(ArticleLayer::Article)],
    FindLinkText::ThisParagraph => vec![from.clone()],
    FindLinkText::PreviousPart { n } => {
      previous_structure(ArticleLayer::Part, *n, from, from_article_list)?
    }
    FindLinkText::PreviousChapter { n } => {
      previous_structure(ArticleLayer::Chapter, *n, from, from_article_list)?
    }
    FindLinkText::PreviousSection { n } => {
      previous_structure(ArticleLayer::Section, *n, from, from_article_list)?
    }
    FindLinkText::PreviousSubsection { n } => {
      previous_structure(ArticleLayer::Subsection, *n, from, from_article_list)?
    }
    FindLinkText::PreviousDivision { n } => {
      previous_structure(ArticleLayer::Division, *n, from, from_article_list)?
    }
    FindLinkText::PreviousArticle { n, paragraph } => {
      previous_structure(ArticleLayer::Article, *n, from, from_article_list)?
        .into_iter()
        .map(|l| Law {
          paragraph_number: *paragraph,
          ..l
        })
        .collect()
    }
    FindLinkText::PreviousAllArticle => previous_all_article(from, from_article_list),
    FindLinkText::PreviousParagraph { n } => previous_paragraph(*n, from, from_article_list)?,
    FindLinkText::PreviousAllParagraph => previous_all_paragraph(from, from_article_list),
    FindLinkText::NextPart => vec![next_structure(ArticleLayer::Part, from, from_article_list)?],
    FindLinkText::NextChapter => vec![next_structure(
      ArticleLayer::Chapter,
      from,
      from_article_list,
    )?],
    FindLinkText::NextSection => vec![next_structure(
      ArticleLayer::Section,
      from,
      from_article_list,
    )?],
    FindLinkText::NextSubsection => vec![next_structure(
      ArticleLayer::Subsection,
      from,
      from_article_list,
    )?],
    FindLinkText::NextDivision => vec![next_structure(
      ArticleLayer::Division,
      from,
      from_article_list,
    )?],
    FindLinkText::NextArticle { paragraph } => vec![Law {
      paragraph_number: *paragraph,
      ..next_structure(ArticleLayer::Article, from, from_article_list)?
    }],
    FindLinkText::NextParagraph => vec![next_paragraph(from, from_article_list)?],
  };
  Ok(
    to_list
      .into_iter()
      .map(|to| LawLink {
        to,
        from: from.clone(),
        position: find.position,
        link_type: LawLinkType::Cites,
      })
      .collect(),
  )
}
