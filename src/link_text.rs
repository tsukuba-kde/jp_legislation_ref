//! 「同法」「前条」「この項」などの，文脈に依存する参照の語の検索

use crate::error::RefError;
use crate::law::Law;
use crate::number::{Number, parse_any_num};
use crate::position::Position;
use crate::text_util::{byte_to_char_index_map, is_in_inyo};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

/// 参照を表すテキストの種類．
///
/// `Law`以外は相対的な参照であり，[`crate::expand::expand_find_link`]で絶対的な参照に解決される．
/// 条項番号を持つもの（`Douhou`など）は，直後に続く「第◯条」を[`crate::joukou`]で読み取ったときに埋まる．
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub enum FindLinkText {
  /// 単体で出現する法令
  Law(Box<Law>),
  /// 前文
  Preamble,
  /// 同法
  Douhou {
    part: Option<Number>,
    chapter: Option<Number>,
    section: Option<Number>,
    subsection: Option<Number>,
    division: Option<Number>,
    article: Option<Number>,
    paragraph: Option<usize>,
  },
  /// 同令
  Dourei {
    part: Option<Number>,
    chapter: Option<Number>,
    section: Option<Number>,
    subsection: Option<Number>,
    division: Option<Number>,
    article: Option<Number>,
    paragraph: Option<usize>,
  },
  /// 同規則
  Doukisoku {
    part: Option<Number>,
    chapter: Option<Number>,
    section: Option<Number>,
    subsection: Option<Number>,
    division: Option<Number>,
    article: Option<Number>,
    paragraph: Option<usize>,
  },
  /// 同条．それ以下の項番号も持つ
  Doujou { kou: Option<usize> },
  /// 同項
  Doukou,
  /// この法律・この令・この規則など
  ThisLaw,
  /// この編
  ThisPart,
  /// この章
  ThisChapter,
  /// この節
  ThisSection,
  /// この目（※元実装の命名をそのまま残している．款・目との対応は`ThisDivision`も参照）
  ThisSubsection,
  /// この款（※元実装の命名をそのまま残している）
  ThisDivision,
  /// この条
  ThisArticle,
  /// この項
  ThisParagraph,
  /// 前編・前◯編
  PreviousPart { n: usize },
  /// 前章・前◯章
  PreviousChapter { n: usize },
  /// 前節・前◯節
  PreviousSection { n: usize },
  /// 前款・前◯款
  PreviousSubsection { n: usize },
  /// 前目・前◯目
  PreviousDivision { n: usize },
  /// 前条・前◯条
  PreviousArticle { n: usize, paragraph: Option<usize> },
  /// 前各条
  PreviousAllArticle,
  /// 前項・前◯項
  PreviousParagraph { n: usize },
  /// 前各項
  PreviousAllParagraph,
  /// 次編
  NextPart,
  /// 次章
  NextChapter,
  /// 次節
  NextSection,
  /// 次款
  NextSubsection,
  /// 次目
  NextDivision,
  /// 次条
  NextArticle { paragraph: Option<usize> },
  /// 次項
  NextParagraph,
  /// 法令の条項番号だけが書かれているもの．
  /// 書かれている法令の該当条項を指す
  JouKou {
    part: Option<Number>,
    chapter: Option<Number>,
    section: Option<Number>,
    subsection: Option<Number>,
    division: Option<Number>,
    article: Option<Number>,
    paragraph: Option<usize>,
    husoku: bool,
  },
}

/// 見つかった参照の情報
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct FindLink {
  pub position: Position,
  pub find_law_link: FindLinkText,
  pub match_string: String,
}

/// 文脈に依存する参照の語を探す正規表現
static LINK_REGEX: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(r"前文|同法|同令|同規則|同条|同項|この(法律|令|省令|府令|勅令|規則|編|章|節|目|款|条|項)|次(編|章|節|款|目|条|項)|前各条|前各項|前条|前項|前((?P<arabic_num>[0-9]+)|(?P<zenkaku_num>[０-９]+)|(?P<kansuji>[一二三四五六七八九十百千]+))?(編|章|節|款|目|条|項)").unwrap()
});

/// 「同法」，「同令」，「前条」，「次条」などの文脈に依存する参照の文字列を検索する
pub fn find_link_text(text: &str, inyo_lst: &[Position]) -> Result<Vec<FindLink>, RefError> {
  let text_chars = text.chars().collect::<Vec<char>>();
  let byte_to_char_map = byte_to_char_index_map(text);
  let mut lst = Vec::new();
  for m in LINK_REGEX.find_iter(text) {
    let start = byte_to_char_map[m.start()];
    let end = byte_to_char_map[m.end()] - 1;
    if is_in_inyo(inyo_lst, start, end) {
      // 引用鉤括弧内に入ってたらスルーする
      continue;
    }
    // 「同法人」「同法律」などは参照ではない
    if matches!(text_chars.get(end + 1), Some('人' | '律')) {
      continue;
    }
    let match_text = m.as_str();
    let link_text = match match_text {
      "同法" => FindLinkText::Douhou {
        part: None,
        chapter: None,
        section: None,
        subsection: None,
        division: None,
        article: None,
        paragraph: None,
      },
      "同令" => FindLinkText::Dourei {
        part: None,
        chapter: None,
        section: None,
        subsection: None,
        division: None,
        article: None,
        paragraph: None,
      },
      "同規則" => FindLinkText::Doukisoku {
        part: None,
        chapter: None,
        section: None,
        subsection: None,
        division: None,
        article: None,
        paragraph: None,
      },
      "同条" => FindLinkText::Doujou { kou: None },
      "同項" => FindLinkText::Doukou,
      "この法律" | "この令" | "この規則" | "この省令" | "この府令" | "この勅令" => {
        FindLinkText::ThisLaw
      }
      "この編" => FindLinkText::ThisPart,
      "この章" => FindLinkText::ThisChapter,
      "この節" => FindLinkText::ThisSection,
      "この目" => FindLinkText::ThisSubsection,
      "この款" => FindLinkText::ThisDivision,
      "この条" => FindLinkText::ThisArticle,
      "この項" => FindLinkText::ThisParagraph,
      "前各条" => FindLinkText::PreviousAllArticle,
      "前条" => FindLinkText::PreviousArticle {
        n: 1,
        paragraph: None,
      },
      "前各項" => FindLinkText::PreviousAllParagraph,
      "前文" => FindLinkText::Preamble,
      "前項" => FindLinkText::PreviousParagraph { n: 1 },
      "次編" => FindLinkText::NextPart,
      "次章" => FindLinkText::NextChapter,
      "次節" => FindLinkText::NextSection,
      "次款" => FindLinkText::NextSubsection,
      "次目" => FindLinkText::NextDivision,
      "次条" => FindLinkText::NextArticle { paragraph: None },
      "次項" => FindLinkText::NextParagraph,
      _ => {
        // 「前◯条」などの数を伴うもの．「前編」「前章」などの数が省略されたものもここに来る
        let mut s = match_text.trim_start_matches('前').to_string();
        let last_s = s.pop();
        // 「前章」「前節」のように数の付かないものは「前一章」と同じ扱い
        let n = if s.is_empty() { 1 } else { parse_any_num(&s)? };
        match last_s {
          Some('編') => FindLinkText::PreviousPart { n },
          Some('章') => FindLinkText::PreviousChapter { n },
          Some('節') => FindLinkText::PreviousSection { n },
          Some('款') => FindLinkText::PreviousSubsection { n },
          Some('目') => FindLinkText::PreviousDivision { n },
          Some('条') => FindLinkText::PreviousArticle { n, paragraph: None },
          Some('項') => FindLinkText::PreviousParagraph { n },
          _ => unreachable!(),
        }
      }
    };
    lst.push(FindLink {
      position: Position { start, end },
      match_string: match_text.to_string(),
      find_law_link: link_text,
    });
  }
  Ok(lst)
}
