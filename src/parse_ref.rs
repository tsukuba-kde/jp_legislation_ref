//! 参照抽出の入口

use crate::error::RefError;
use crate::expand::{
  PreviousLink, expand_find_link, expand_law_range_with_layer, find_previous_link,
};
use crate::joukou::{FindPattern, find_all_joukou_list};
use crate::law::Law;
use crate::law_name::{FindLaw, find_abb_def, find_law_name};
use crate::link_text::{FindLink, FindLinkText, find_link_text};
use crate::position::Position;
use crate::text_util::{IROHA_CHARS, inyo_range};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::LazyLock;
use tracing::{error, trace};

/// 法令の参照情報．CLIはこれを1行1つのJSONとして出力する
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct LawLink {
  /// 参照先
  pub to: Law,
  /// 参照元（項）
  pub from: Law,
  /// 参照元の項の本文（`from.paragraph_text`）の中での位置（文字単位・両端を含む）
  pub position: Position,
  /// リンクの種類
  pub link_type: LawLinkType,
}

/// 他の法令へのリンクがどの種類なのかを表す．
/// 現在は常に`Cites`（「〜の規定に基づき」などを判別して`Based`にする処理は未実装）
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub enum LawLinkType {
  Cites,
  Based,
}

/// 「第◯号」あるいは「第◯号イ」のように，号・イロハのみで構成されたマッチ文字列
/// （＝条・項などの情報を持たないマッチ文字列）にのみ一致する正規表現パターンを返す．
/// 現状Law構造体には号・イロハに対応するフィールドがなく，これらのみの参照は
/// 参照として出力しても意味のある情報を持たないため，parse_ref側で出力対象から
/// 除外するために使う．
/// 将来的にLaw側で号・イロハを表現できるようになった場合は，
/// 末尾の `[{IROHA_CHARS}]?` を外せば「号のみ」の判定に戻せる
pub fn gou_or_gou_iroha_only_pattern() -> String {
  format!(
    "^第((?P<arabic_num>[0-9]+)|(?P<zenkaku_num>[０-９]+)|(?P<kansuji>[一二三四五六七八九十百千]+))号[{}]?$",
    IROHA_CHARS.iter().collect::<String>()
  )
}

static GOU_REGEX: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(&gou_or_gou_iroha_only_pattern()).unwrap());

/// 参照情報を抽出する．
///
/// - `target`: 解析対象の法令の中身（[`crate::egov::egov_xml_parse`]の戻り値の2つ目）
/// - `law_map`: 法令名や法令番号のテキストをkeyとし，法令全体を表す`Law`をvalueとする辞書
/// - `target_map`: `{法令ID}_{日付}_{改正法令ID}`（[`Law::law_and_patch_id`]）をkeyとし，
///   その法令の中身をvalueとする辞書．他の法令の「第◯条から第◯条まで」を展開するのに使う
///
/// 項ごとに，本文中の参照を見つかった順に返す．
pub fn parse_ref(
  target: &[Law],
  law_map: &HashMap<String, Law>,
  target_map: &HashMap<String, Vec<Law>>,
) -> Vec<LawLink> {
  // 段落を順番で並べ替える
  let mut paragraph_list = target
    .iter()
    .filter(|l| l.paragraph_text.is_some())
    .collect::<Vec<_>>();
  paragraph_list.sort();

  // 「前条」などを解決するための，参照元の法令の条項のリスト
  let mut from_article_list = target
    .iter()
    .filter(|l| l.article_number.is_some() || l.paragraph_number.is_some())
    .cloned()
    .collect::<Vec<_>>();
  from_article_list.sort();

  // 略称の定義リスト．前の項で定義された略称は後の項でも使える
  let mut abb_list = Vec::new();

  let mut result = Vec::new();

  for paragraph in paragraph_list {
    trace!(
      "[START] parse paragraph {:?} - {:?}",
      paragraph.article_number_str(),
      paragraph.paragraph_number_str()
    );
    if let Some(text) = &paragraph.paragraph_text {
      let mut links = parse_paragraph(
        paragraph,
        text,
        law_map,
        target_map,
        &from_article_list,
        &mut abb_list,
      );
      result.append(&mut links);
    }
    trace!(
      "[END] parse paragraph {:?} - {:?}",
      paragraph.article_number_str(),
      paragraph.paragraph_number_str()
    );
  }
  result
}

/// 1つの項の本文から参照を抽出する．
///
/// `abb_list`にはこれまでの項で定義された略称が入っており，この項で定義された略称が追加される
fn parse_paragraph(
  paragraph: &Law,
  text: &str,
  law_map: &HashMap<String, Law>,
  target_map: &HashMap<String, Vec<Law>>,
  from_article_list: &[Law],
  abb_list: &mut Vec<FindLaw>,
) -> Vec<LawLink> {
  let mut result = Vec::new();
  // この項で見つかった参照（号のみのものも含む）．「同条」などの解決に使う
  let mut paragraph_finded_list = Vec::new();

  // 1. 鉤括弧で括られた範囲を探す
  let inyo_lst = inyo_range(text);

  // 2. 正式名称の一覧を持ってテキスト内検索を行う
  let mut find_law_list = find_law_name(text, law_map, abb_list, &inyo_lst, &[], &[]);

  // 3. 略称の定義箇所を検索し，この項で見つかった法令名と紐付ける
  let linked_abb_def_result = find_abb_def(text, &inyo_lst)
    .iter()
    .filter_map(|l| l.linking_full_name(&find_law_list))
    .collect::<Vec<_>>();

  // 略称名を検索するためのダミーのmap
  let mut abb_map = HashMap::new();
  for l in linked_abb_def_result.iter() {
    abb_map.insert(l.match_string.clone(), l.find_law.clone());
    abb_list.push(l.clone());
  }

  // 4. 略称を定義した項の中で略称を呼び出している箇所を検索し，登録
  let mut find_abb_result = find_law_name(
    text,
    &abb_map,
    &[],
    &inyo_lst,
    &find_law_list,
    &linked_abb_def_result,
  );
  find_law_list.append(&mut find_abb_result);

  let mut find_link_list = find_law_list
    .iter()
    .map(|l| FindLink {
      position: l.position,
      find_law_link: FindLinkText::Law(Box::new(l.find_law.clone())),
      match_string: l.match_string.clone(),
    })
    .collect::<Vec<_>>();

  // 5. 同法や同令, 次条などの相対的な参照を表すテキストを検索する
  match find_link_text(text, &inyo_lst) {
    Ok(mut lst) => find_link_list.append(&mut lst),
    Err(RefError::KansujiParseError { str }) => {
      error!("parse kansuji error > \"str\": {str}, \"from\": {paragraph:?}")
    }
    Err(_) => (),
  }

  // 6. 条項番号を，並列・範囲を考慮しながら読み取る
  let mut find_pattern_list = match find_all_joukou_list(text, &find_link_list, &inyo_lst) {
    Ok(lst) => lst.into_iter().flatten().collect::<Vec<FindPattern>>(),
    Err(RefError::KansujiParseError { str }) => {
      error!("parse kansuji error > \"str\": {str}, \"from\": {paragraph:?}");
      Vec::new()
    }
    Err(_) => Vec::new(),
  };
  find_pattern_list.sort_by_key(|p| p.start_position());

  // 7. 見つかった参照を解決する
  for pattern in find_pattern_list.iter() {
    match pattern {
      FindPattern::Range { start, end } => {
        let previous_link = find_previous_link(&paragraph_finded_list, start.position, paragraph);
        let Some((start_link, range)) = expand_range(
          start,
          end,
          &previous_link,
          paragraph,
          from_article_list,
          target_map,
        ) else {
          continue;
        };
        let links = range
          .into_iter()
          .map(|to| LawLink {
            to,
            from: paragraph.clone(),
            position: Position {
              start: start.position.start,
              end: end.position.end,
            },
            link_type: LawLinkType::Cites,
          })
          .collect::<Vec<_>>();
        // ○○条から○○条
        //   => resultsには全部含める
        // ○○条○○号から○○号
        //   => resultsには最初のだけ含める
        // ○○号から○○号
        //   => resultsには全て含めない
        let start_is_gou = GOU_REGEX.is_match(&start.match_string);
        let end_is_gou = GOU_REGEX.is_match(&end.match_string);
        match (start_is_gou, end_is_gou) {
          (true, true) => {
            paragraph_finded_list.extend(links);
          }
          (false, false) => {
            for link in links {
              trace!("link find: {link:?}");
              result.push(link.clone());
              paragraph_finded_list.push(link);
            }
          }
          _ => {
            if links.is_empty() {
              // 号の範囲（例: 第一号乃至第七号，第一号イ乃至第七号ロ）はLaw構造体に
              // 号・イロハに対応するフィールドがないためrange expansionが空になる。
              // startリンクだけを直接resultに追加する。
              if !start_is_gou {
                trace!("link find: {start_link:?}");
                result.push(start_link.clone());
              }
              paragraph_finded_list.push(start_link);
            } else {
              for (i, link) in links.into_iter().enumerate() {
                if i == 0 {
                  trace!("link find: {link:?}");
                  result.push(link.clone());
                }
                paragraph_finded_list.push(link);
              }
            }
          }
        }
      }
      FindPattern::Single { find } => {
        let previous_link = find_previous_link(&paragraph_finded_list, find.position, paragraph);
        match expand_find_link(find, &previous_link, paragraph, from_article_list) {
          Ok(links) => {
            // 号・イロハ番号のみ（第◯号，第◯号イ など）は結果に含めない
            let is_gou = GOU_REGEX.is_match(&find.match_string);
            for link in links {
              if !is_gou {
                trace!("link find: {link:?}");
                result.push(link.clone());
              }
              paragraph_finded_list.push(link);
            }
          }
          Err(_) => {
            error!("link found error > \"link\": {find:?}, \"from\": {paragraph:?}");
          }
        }
      }
    }
  }
  result
}

/// 範囲の参照（「第一条から第三条まで」）を展開する．
///
/// 始端と終端をそれぞれ解決し，始端の参照先の法令の条項のうち範囲内にあるものを返す．
/// 戻り値は（始端の参照，範囲内の条項のリスト）．解決できなかった場合は`None`
fn expand_range(
  start: &FindLink,
  end: &FindLink,
  previous_link: &PreviousLink,
  paragraph: &Law,
  from_article_list: &[Law],
  target_map: &HashMap<String, Vec<Law>>,
) -> Option<(LawLink, Vec<Law>)> {
  let start_link = expand_find_link(start, previous_link, paragraph, from_article_list);
  if start_link.is_err() {
    error!("link found error > \"link\": {start:?}, \"from\": {paragraph:?}");
  }
  let end_link = expand_find_link(end, previous_link, paragraph, from_article_list);
  if end_link.is_err() {
    error!("link found error > \"link\": {end:?}, \"from\": {paragraph:?}");
  }
  let start_link = start_link.ok()?.first()?.clone();
  let end_link = end_link.ok()?.last()?.clone();

  // 範囲を展開するために，参照先の法令の中身を取得する
  let Some(to_article_list) = target_map.get(&start_link.to.law_and_patch_id()) else {
    // 元実装ではここでpanicしていた
    error!(
      "Not found target: {}({:?})",
      start_link.to.law_and_patch_id(),
      start_link.to
    );
    return None;
  };
  let mut to_article_list = to_article_list.clone();
  to_article_list.sort();

  // 終端が条・項ではなく編・章などの場合は，始端の法令の該当する階層の番号だけを置き換えたものを終端にする
  let end_law = if end_link.to.article_number.is_none() && end_link.to.paragraph_number.is_none() {
    let s = &start_link.to;
    let e = &end_link.to;
    if e.division_number.is_some() {
      Law {
        division_number: e.division_number.clone(),
        ..s.clone()
      }
    } else if e.subsection_number.is_some() {
      Law {
        subsection_number: e.subsection_number.clone(),
        ..s.clone()
      }
    } else if e.section_number.is_some() {
      Law {
        section_number: e.section_number.clone(),
        ..s.clone()
      }
    } else if e.chapter_number.is_some() {
      Law {
        chapter_number: e.chapter_number.clone(),
        ..s.clone()
      }
    } else {
      Law {
        part_number: e.part_number.clone(),
        ..s.clone()
      }
    }
  } else {
    end_link.to.clone()
  };
  let bottom_layer = start_link.to.bottom_layer().bottom(end_law.bottom_layer());
  let range = expand_law_range_with_layer(&start_link.to, &end_law, bottom_layer, &to_article_list);
  Some((start_link, range))
}
