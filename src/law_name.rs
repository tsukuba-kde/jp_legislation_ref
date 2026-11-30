//! 法令名・法令番号・略称の検索

use crate::law::Law;
use crate::position::Position;
use crate::text_util::{byte_to_char_index_map, is_in_inyo};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::LazyLock;

/// 見つかった法令名
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct FindLaw {
  pub position: Position,
  /// 見つかった法令（法令全体を表す`Law`）
  pub find_law: Law,
  pub match_string: String,
}

/// 略称の定義（「以下「法」という。」の「法」）を表す
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct AbbDef {
  pub position: Position,
  pub text: String,
}

impl AbbDef {
  /// `find_law_name`の実行結果と比較して，略称の定義より前にある法令名のうち最も近いものと紐づける
  pub fn linking_full_name(&self, law_list: &[FindLaw]) -> Option<FindLaw> {
    let mut result: Option<&FindLaw> = None;
    for full_name_info in law_list.iter() {
      if full_name_info.position.end <= self.position.start {
        if let Some(old_result) = result
          && full_name_info.position.end < old_result.position.end
        {
          // すでに見つかったものよりも遠い場合は上書きしない
          continue;
        }
        result = Some(full_name_info)
      }
    }

    result.map(|result| FindLaw {
      find_law: result.find_law.clone(),
      position: self.position,
      match_string: self.text.clone(),
    })
  }
}

/// 法令名の検索．
///
/// - `law_map`: 法令名や法令番号のテキストをkey，法令全体を表す`Law`をvalueとする辞書
/// - `abb_lst`: これまでの項で定義された略称（`law_map`の後に検索されるため，同じ範囲なら略称が優先される）
/// - `inyo_lst`: 引用の鉤括弧の範囲．この中にあるものは無視する
/// - `finded_law_lst`: すでに見つかっている法令のリスト．この中に含まれるものは無視する
/// - `linked_abb_def_list`: この項で見つかった略称の定義箇所．この中に含まれるものは無視する
pub fn find_law_name(
  text: &str,
  law_map: &HashMap<String, Law>,
  abb_lst: &[FindLaw],
  inyo_lst: &[Position],
  finded_law_lst: &[FindLaw],
  linked_abb_def_list: &[FindLaw],
) -> Vec<FindLaw> {
  let text_chars = text.chars().collect::<Vec<_>>();
  let byte_to_char_map = byte_to_char_index_map(text);
  let mut lst = Vec::new();

  // 検索する名前の一覧．
  // HashMapの反復順序は実行ごとに変わるため，結果が決定的になるようにkeyでソートする
  // （元実装はソートしておらず，重複解消の結果がまれに実行ごとに変わっていた）
  let mut names = law_map.iter().collect::<Vec<_>>();
  names.sort_by_key(|(k, _)| *k);
  let names = names.into_iter().map(|(k, v)| (k.as_str(), v)).chain(
    abb_lst
      .iter()
      .map(|v| (v.match_string.as_str(), &v.find_law)),
  );

  for (find_law_name, law) in names {
    for (start, s) in text.match_indices(find_law_name) {
      let end = start + s.len();
      let start = byte_to_char_map[start];
      let end = byte_to_char_map[end] - 1;
      // 引用鉤括弧内に入っていたらスルーする
      if is_in_inyo(inyo_lst, start, end) {
        continue;
      }
      // すでに見つかっている正式法令名の中に入っていたらスルーする
      if finded_law_lst
        .iter()
        .any(|l| l.position.start <= start && l.position.end >= end)
      {
        continue;
      }
      // 本項で見つかった略称の定義箇所に一致したらスルーする
      if linked_abb_def_list
        .iter()
        .any(|l| l.position.start <= start && l.position.end >= end)
      {
        continue;
      }
      if !is_universal_name(find_law_name, &text_chars, start, end) {
        let find = FindLaw {
          position: Position { start, end },
          match_string: s.to_string(),
          find_law: law.clone(),
        };
        lst = resolve_duplicates(&lst, &find);
      }
    }
  }
  // 「内閣は、消防施設強化促進法（昭和二十八年法律第八十七号）第三条の規定に基き、この政令を制定する。」
  // のような文における，法令名と法令番号の重複を解消する
  lst.sort_by_key(|l| l.position);
  if !lst.is_empty() {
    lst = resolve_name_and_number(&lst, text);
  }
  lst
}

/// 見つかった法令名が，前後の文字を含めると一般的な語であり法令名ではないかどうかを判定する．
///
/// - 略称「法」が「方法」「同法」「旧法」「立法」「法人」「法令」「法律」「法定」の一部である
/// - 「〇〇法」の直後が「人」（「〇〇法人」）
/// - 「〇〇法」の直後が「律第」（「〇〇年法律第〇〇号」）
/// - 略称「令」が「命令」「政令」「同令」「法令」「省令」「府令」「勅令」「旧令」「房令」「令和」の一部である
/// - 「〇〇院規則第」「〇〇会規則第」の一部
/// - 直後が「」」（引用の終わり）
///
/// `start`・`end`は文字位置（両端を含む）
fn is_universal_name(find_law_name: &str, text_chars: &[char], start: usize, end: usize) -> bool {
  let prev = |n: usize| -> Option<char> { start.checked_sub(n).map(|i| text_chars[i]) };
  let len = text_chars.len();
  let next = |n: usize| -> Option<char> { text_chars.get(end + n).copied() };

  if find_law_name == "法" && matches!(prev(1), Some('方' | '同' | '旧' | '立')) {
    return true;
  }
  if find_law_name.ends_with('法') && next(1) == Some('人') {
    return true;
  }
  if find_law_name == "法" && matches!(next(1), Some('令' | '律' | '定')) {
    return true;
  }
  if find_law_name.ends_with('法')
    && end + 2 < len
    && text_chars[end + 1] == '律'
    && text_chars[end + 2] == '第'
  {
    return true;
  }
  if find_law_name == "令"
    && matches!(
      prev(1),
      Some('命' | '政' | '同' | '法' | '省' | '府' | '勅' | '旧' | '房')
    )
  {
    return true;
  }
  if find_law_name == "令" && next(1) == Some('和') {
    return true;
  }
  // 元実装では`text_chars[end]`（＝一致した文字列の最後の文字）を見ており，
  // 「則」で終わる名前に対しては常に偽になる．挙動を変えないためにそのまま残している
  if find_law_name.ends_with('則')
    && end + 1 < len
    && text_chars[end] == '第'
    && start > 2
    && text_chars[start - 1] == '規'
    && (text_chars[start - 2] == '院' || text_chars[start - 2] == '会')
  {
    return true;
  }
  // 元実装では`text_chars[end]`（＝一致した文字列の最後の文字）を見ている．挙動を変えないためにそのまま残している
  if end + 1 < len && text_chars[end] == '」' {
    return true;
  }
  false
}

/// 「内閣は、消防施設強化促進法（昭和二十八年法律第八十七号）第三条の規定に基き、この政令を制定する。」
/// のような文における，法令名と法令番号の重複を解消する．
///
/// 位置順に並んだ隣り合う2つが次の条件をすべて満たすとき，1つにまとめる．
/// - 前側の終端と後ろ側の始端の間に「（」が1文字だけある
/// - 同じ法令（`law_id`が同じ）を指している
/// - 前側は「号」で終わらず，後ろ側は「号」で終わる（＝前側が法令名，後ろ側が法令番号）
///
/// まとめた結果は，前側の始端から後ろ側の終端までの範囲で，法令は後ろ側（法令番号）のものを使う．
pub fn resolve_name_and_number(lst: &[FindLaw], text: &str) -> Vec<FindLaw> {
  let chars = text.chars().collect::<Vec<char>>();
  // 削除対象
  let mut remove_index: Vec<usize> = Vec::new();
  let mut replace_value = HashMap::new();
  for i in 0..lst.len().saturating_sub(1) {
    let j = i + 1;
    // 順序の保証がないため，どっちであっても対応できるようにする
    let (i1, i2, law1, law2) = if lst[i].position.end < lst[j].position.start {
      (i, j, &lst[i], &lst[j])
    } else {
      (j, i, &lst[j], &lst[i])
    };
    if law1.position.end.abs_diff(law2.position.start) == 2
      && chars.get(law1.position.end + 1) == Some(&'（')
      && law1.find_law.law_id == law2.find_law.law_id
      && !law1.match_string.ends_with('号')
      && law2.match_string.ends_with('号')
    {
      replace_value.insert(i1, law2.clone());
      remove_index.push(i2);
    }
  }

  lst
    .iter()
    .enumerate()
    .filter_map(|(i, v)| {
      if remove_index.contains(&i) {
        None
      } else if let Some(v2) = replace_value.get(&i) {
        Some(FindLaw {
          find_law: v2.find_law.clone(),
          position: Position {
            start: v.position.start,
            end: v2.position.end,
          },
          match_string: chars[v.position.start..=v2.position.end].iter().collect(),
        })
      } else {
        Some(v.clone())
      }
    })
    .collect::<Vec<_>>()
}

/// 範囲が重複した法令について，重複を解消する．
///
/// - 原則として範囲が大きい方が優先
/// - 同じ範囲だった場合は後から見つかったものを優先（略称は後から検索されるので優先される）
/// - 入力の`find_lst`は常に解消済みのものであるとする
pub fn resolve_duplicates(find_lst: &[FindLaw], find: &FindLaw) -> Vec<FindLaw> {
  let mut lst = Vec::new();
  let mut ok = false;
  for f in find_lst.iter() {
    if ok {
      // 重複する物が見つかったのであとはスルー
      lst.push(f.clone())
    } else if f.position.start >= find.position.start && f.position.end <= find.position.end {
      // 完全に一致するものか，見つかったものの方が小さいものがあったので置き換え
      lst.push(find.clone());
      ok = true;
    } else if f.position.start <= find.position.start && f.position.end >= find.position.end {
      // 見つかったものの方が大きかったので置き換えない
      lst.push(f.clone());
      ok = true
    } else {
      // 無関係だった
      lst.push(f.clone())
    }
  }
  // 重複は無かったので追加
  if !ok {
    lst.push(find.clone())
  }
  lst
}

/// 略称の定義（「「〇〇法」という。」など）を探す正規表現
static ABB_REGEX: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"「(?P<abb>[^」]*(法|令|規則))」という。").unwrap());

/// 略称の定義を検索する．返す位置は鉤括弧の内側（略称そのもの）の範囲
pub fn find_abb_def(text: &str, inyo_lst: &[Position]) -> Vec<AbbDef> {
  let byte_to_char_map = byte_to_char_index_map(text);
  let mut lst = Vec::new();
  for m in ABB_REGEX.find_iter(text) {
    // charでのインデックスにマップする
    let start = byte_to_char_map[m.start()];
    let end = byte_to_char_map[m.end()] - 1;
    if is_in_inyo(inyo_lst, start, end) {
      // 引用鉤括弧内に入ってたらスルーする
      continue;
    }
    // 「「」の分足す
    let start = start + 1;
    // 「」という。」の分引く
    let end = end - 5;
    // 先頭の「は繰り返し取り除く（Pythonの`str.lstrip("「")`に相当）
    let abb = m
      .as_str()
      .trim_start_matches('「')
      .trim_end_matches("」という。")
      .to_string();
    // 方法や命令は今回の対象ではないので除く
    if !(abb.ends_with("方法") || abb.ends_with("命令")) {
      lst.push(AbbDef {
        position: Position { start, end },
        text: abb,
      })
    }
  }
  lst
}
