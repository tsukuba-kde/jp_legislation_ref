//! 「第◯条第◯項」などの条項番号の読み取り．
//!
//! 一文字ずつ読み進め，全角括弧（）の深さに応じて文脈（[`Context`]）を切り替えながら，
//! 並列（「、」「及び」「又は」「若しくは」「並びに」）や範囲（「から〜まで」「乃至」）を考慮して
//! 参照のまとまり（[`FindPattern`]の列）を作る．

use crate::context::Context;
use crate::error::RefError;
use crate::link_text::{FindLink, FindLinkText};
use crate::number::Number;
use crate::position::Position;
use crate::text_util::{
  CHAPTER_CHARS, CITATION_PART_SUFFIXES, IROHA_CHARS, KANSUJI_CHARS, contains_hiragana,
  is_katakana, starts_with_at,
};
use serde::{Deserialize, Serialize};

/// 範囲や単独の参照などのパターン
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub enum FindPattern {
  /// 範囲（「第一条から第三条まで」など）
  Range {
    start: Box<FindLink>,
    end: Box<FindLink>,
  },
  /// 単独
  Single { find: Box<FindLink> },
}

impl FindPattern {
  /// パターンの開始位置
  pub fn start_position(&self) -> Position {
    match self {
      FindPattern::Range { start, .. } => start.position,
      FindPattern::Single { find } => find.position,
    }
  }
}

/// 読み取った条項番号
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct JoukouNumbers {
  part: Option<Number>,
  chapter: Option<Number>,
  section: Option<Number>,
  subsection: Option<Number>,
  division: Option<Number>,
  article: Option<Number>,
  paragraph: Option<usize>,
}

impl JoukouNumbers {
  /// 項番号だけが書かれている（「第二項」）かどうか
  fn is_paragraph_only(&self) -> bool {
    self.part.is_none()
      && self.chapter.is_none()
      && self.section.is_none()
      && self.subsection.is_none()
      && self.division.is_none()
      && self.article.is_none()
      && self.paragraph.is_some()
  }
}

/// 開き括弧の位置から対応する閉じ括弧までの中身が「〜を除く」で終わる除外表現かどうかを判定する
/// （例：「第五条（第二項を除く）」の括弧内）．
/// この場合に限り，括弧内の項番号のみの参照（「第二項」など）は括弧の外側の条文（「第五条」）を
/// 引き継いだ参照として扱う必要があるため，事前にこの判定を行う
pub fn is_jogaikaki_paren(text_chars: &[char], open_pos: usize) -> bool {
  let mut depth = 0;
  let mut i = open_pos;
  while i < text_chars.len() {
    match text_chars[i] {
      '（' => depth += 1,
      '）' => {
        depth -= 1;
        if depth == 0 {
          let mut end = i;
          while end > open_pos + 1 && matches!(text_chars[end - 1], '。' | '、') {
            end -= 1;
          }
          return end >= open_pos + 4
            && text_chars[end - 3] == 'を'
            && text_chars[end - 2] == '除'
            && text_chars[end - 1] == 'く';
        }
      }
      _ => {}
    }
    i += 1;
  }
  false
}

/// 「第◯条から前条まで」「第◯項から次項まで」のように，範囲表記の終端に
/// 「前条」「次項」「この条」などの相対参照が来る場合，それを`finded_list`から取得する．
/// 範囲の終端は「第◯条」のような通常の条項番号とは限らないため，
/// `find_joukou_num`では解決できない終端をここで拾う
fn find_relative_range_end(finded_list: &[FindLink], pos: usize) -> Option<FindLink> {
  finded_list
    .iter()
    .find(|f| f.position.start == pos)
    .cloned()
}

/// 並列を表す接続詞の1文字目になりうる文字．
/// この文字で始まるのに接続詞ではなかった場合は，文脈をリセットする（元実装の挙動）
const CONJUNCTION_FIRST_CHARS: [char; 12] = [
  '又', 'ま', 'マ', '及', 'お', 'オ', '若', 'も', 'モ', '並', 'な', 'ナ',
];

/// 並列を表す接続詞が`pos`から始まっていれば，その文字数を返す．
///
/// - 「又は」「または」「及び」「および」「若しくは」「もしくは」「並びに」「ならびに」
/// - 旧仮名遣いの法令のためにカタカナ表記（「及ビ」「又ハ」「マタハ」など）にも対応する
fn conjunction_len(text_chars: &[char], pos: usize) -> Option<usize> {
  let at = |i: usize| text_chars.get(pos + i).copied();
  match at(0)? {
    '又' if matches!(at(1), Some('ハ' | 'は')) => Some(2),
    'ま' | 'マ' if matches!(at(1), Some('タ' | 'た')) && matches!(at(2), Some('ハ' | 'は')) => {
      Some(3)
    }
    '及' if matches!(at(1), Some('び' | 'ビ')) => Some(2),
    'お' | 'オ' if matches!(at(1), Some('よ' | 'ヨ')) && matches!(at(2), Some('び' | 'ビ')) => {
      Some(3)
    }
    '若' | 'も' | 'モ'
      if matches!(at(1), Some('し' | 'シ'))
        && matches!(at(2), Some('く' | 'ク'))
        && matches!(at(3), Some('は' | 'ハ')) =>
    {
      Some(4)
    }
    '並' if matches!(at(1), Some('び' | 'ビ')) && matches!(at(2), Some('に' | 'ニ')) => {
      Some(3)
    }
    'な' | 'ナ'
      if matches!(at(1), Some('ら' | 'ラ'))
        && matches!(at(2), Some('び' | 'ビ'))
        && matches!(at(3), Some('に' | 'ニ')) =>
    {
      Some(4)
    }
    _ => None,
  }
}

/// 範囲を表す語（「から」「乃至」）が`pos`から始まっているかどうか
fn is_range_word(text_chars: &[char], pos: usize) -> bool {
  starts_with_at(text_chars, pos, "から") || starts_with_at(text_chars, pos, "乃至")
}

/// 文脈中の参照パターンのリストにパターンを追加する
fn push_pattern(ctx_find_patterns: &mut Context<Vec<FindPattern>>, pattern: FindPattern) {
  ctx_find_patterns.map_current(|lst_opt| {
    let mut lst = lst_opt.unwrap_or_default();
    lst.push(pattern);
    Some(lst)
  });
}

/// 条項番号を範囲で記述している場合や並列の場合も取れるようにする．
/// 一文字ずつ読んでいき，全角かっこで深さを変えてContextを更新していく．
///
/// - `finded_list`: 法令名や「同法」「前条」などのすでに見つかっている参照
/// - 戻り値: ひとまとまりの参照（並列・範囲でつながったもの）ごとのリスト
pub fn find_all_joukou_list(
  text: &str,
  finded_list: &[FindLink],
  inyo_lst: &[Position],
) -> Result<Vec<Vec<FindPattern>>, RefError> {
  let mut lst = Vec::new();

  // 現在の参照先（法令名や直前の条項番号）
  let mut ctx: Context<FindLink> = Context::new();
  // 現在のまとまりの参照パターン
  let mut ctx_find_patterns: Context<Vec<FindPattern>> = Context::new();
  // 並列表現の途中かどうか
  let mut ctx_heiretsu: Context<bool> = Context::new();

  let mut pos = 0_usize;
  let text_chars = text.chars().collect::<Vec<char>>();
  let text_len = text_chars.len();
  let has_hiragana = contains_hiragana(&text_chars);
  // 現在の参照先（ctx）がすでにパターンとして登録済みかどうか
  let mut is_registered = false;
  let mut is_registered_stack: Vec<bool> = Vec::new();
  while pos < text_len {
    // 鉤括弧中のものは除外
    if let Some(inyo) = inyo_lst
      .iter()
      .find(|inyo| inyo.start <= pos && pos <= inyo.end)
    {
      pos = inyo.end + 1;
      continue;
    }

    let c = text_chars[pos];

    // 開きカッコになったら文脈追加
    if c == '（' {
      is_registered_stack.push(is_registered);
      let outer_ctx = ctx.get_current();
      ctx.increment();
      ctx_find_patterns.increment();
      ctx_heiretsu.increment();
      is_registered = false;
      // 「第五条（第二項を除く）」のような除外表現の場合，括弧内の項番号のみの参照は
      // 括弧の外側の条文を引き継いだ参照として扱うため，外側の文脈を括弧内に伝播する
      if let Some(outer) = outer_ctx
        && is_jogaikaki_paren(&text_chars, pos)
      {
        ctx.set_current(outer);
        // 括弧の外側の条文を引き継ぐ際は，マッチ範囲が括弧をまたがないように
        // 括弧内で新たに見つかった番号だけの範囲にする
        ctx_heiretsu.set_current(true);
        // 引き継いだ参照は括弧の外で既にctx_find_patternsへ登録済みのため，
        // 未登録扱い（false）のままだと括弧内の最初の文字で catch-all 処理により
        // 二重に登録されてしまう．登録済みとして扱う
        is_registered = true;
      }
      pos += 1;
      continue;
    }

    // 閉じカッコになったら文脈削除
    if c == '）' {
      // パターンがあるか事前チェック（伝播判定用）
      let has_patterns = ctx_find_patterns
        .get_current()
        .is_some_and(|p| !p.is_empty());

      // 法令番号のみを含む括弧の場合，外側に法令コンテキストを伝播する準備
      // （法令短縮名が未登録でも法令番号から law_id を特定できるケースへの対応）
      let propagate_law = if !has_patterns {
        ctx
          .get_current()
          .filter(|l| matches!(l.find_law_link, FindLinkText::Law(_)))
      } else {
        None
      };

      // 参照の列があったら追加
      if has_patterns && let Some(find_patterns) = ctx_find_patterns.get_current() {
        lst.push(find_patterns);
        ctx_find_patterns.set_current_none();
      }

      ctx.decrement();
      ctx_find_patterns.decrement();
      ctx_heiretsu.decrement();
      // （ 時点での is_registered を復元する
      is_registered = is_registered_stack.pop().unwrap_or(false);

      // 外側のコンテキストが未設定なら括弧内の法令番号を伝播する
      // 外側が別法令の場合は括弧内法令を独立した参照として登録する
      if let Some(law) = propagate_law {
        if ctx.get_current().is_none() {
          ctx.set_current(law);
        } else {
          let inner_law_id = match &law.find_law_link {
            FindLinkText::Law(l) => Some(l.law_id.clone()),
            _ => None,
          };
          let outer_law_id = ctx
            .get_current()
            .and_then(|outer| match &outer.find_law_link {
              FindLinkText::Law(outer_l) => Some(outer_l.law_id.clone()),
              _ => None,
            });
          if let (Some(inner_id), Some(outer_id)) = (inner_law_id, outer_law_id)
            && inner_id != outer_id
          {
            push_pattern(
              &mut ctx_find_patterns,
              FindPattern::Single {
                find: Box::new(law),
              },
            );
          }
        }
      }

      pos += 1;
      continue;
    }

    // 法令名や「前条」などに当たったら文脈設定
    if let Some(findlink) = finded_list
      .iter()
      .find(|f| f.position.start <= pos && pos <= f.position.end)
    {
      ctx.set_current(findlink.clone());
      is_registered = false;
      // 法令名の中にカッコがあったらそれの処理をしておく
      for c2 in findlink.match_string.chars() {
        if c2 == '（' {
          is_registered_stack.push(is_registered);
          ctx.increment();
          ctx_find_patterns.increment();
          ctx_heiretsu.increment();
          is_registered = false;
        }
        if c2 == '）' {
          ctx.decrement();
          ctx_find_patterns.decrement();
          ctx_heiretsu.decrement();
          is_registered = is_registered_stack.pop().unwrap_or(false);
        }
      }
      pos = findlink.position.end + 1;
      continue;
    }

    // 条番号などがあらわれた
    if c == '第' {
      let current = ctx.get_current();
      let (link, new_pos) = find_joukou_num(
        &text_chars,
        pos,
        current,
        false,
        ctx_heiretsu.get_current().unwrap_or(false),
        false,
        has_hiragana,
      )?;
      if new_pos > pos + 2 && new_pos + 3 < text_len {
        if is_range_word(&text_chars, new_pos) {
          let end_pos = new_pos + 2;
          let (link2, new_pos) = match find_relative_range_end(finded_list, end_pos) {
            // 「前条」「次項」「この条」などの相対参照が終端に来る場合
            Some(rel_end) => {
              let end = rel_end.position.end;
              (rel_end, end + 1)
            }
            None => find_joukou_num(
              &text_chars,
              end_pos,
              Some(link.clone()),
              false,
              ctx_heiretsu.get_current().unwrap_or(false),
              true,
              has_hiragana,
            )?,
          };
          push_pattern(
            &mut ctx_find_patterns,
            FindPattern::Range {
              start: Box::new(link),
              end: Box::new(link2.clone()),
            },
          );
          if starts_with_at(&text_chars, new_pos, "まで") {
            pos = new_pos + 2;
          } else {
            pos = new_pos;
          }
          ctx.set_current(link2);
        } else {
          push_pattern(
            &mut ctx_find_patterns,
            FindPattern::Single {
              find: Box::new(link.clone()),
            },
          );
          ctx.set_current(link);
          pos = new_pos;
        }
        is_registered = true;
        ctx_heiretsu.set_current(true);
      } else {
        pos += 1;
      }
      continue;
    }

    // 附則の条項番号があらわれた
    if c == '附' {
      if starts_with_at(&text_chars, pos, "附則第") {
        let current = ctx.get_current();
        let (link, new_pos) = find_joukou_num(
          &text_chars,
          pos + 2,
          current,
          true,
          ctx_heiretsu.get_current().unwrap_or(false),
          false,
          has_hiragana,
        )?;
        if new_pos > pos + 2 && new_pos + 2 < text_len {
          if is_range_word(&text_chars, new_pos) {
            let end_pos = new_pos + 2;
            let (link2, new_pos) = match find_relative_range_end(finded_list, end_pos) {
              // 「前条」「次項」「この条」などの相対参照が終端に来る場合
              Some(rel_end) => {
                let end = rel_end.position.end;
                (rel_end, end + 1)
              }
              None => {
                let (mut link2, new_pos) = find_joukou_num(
                  &text_chars,
                  end_pos,
                  Some(link.clone()),
                  true,
                  ctx_heiretsu.get_current().unwrap_or(false),
                  true,
                  has_hiragana,
                )?;
                // 元実装の挙動をそのまま残している．
                // `husoku = true`で呼んでいるため`link2.position.start`はすでに終端の「第」の2文字前になっており，
                // ここからさらに2文字前に広げるので，結果として終端の「第」の4文字前から始まる
                // 出力の`position`は範囲の始端の`start`と終端の`end`だけを使うので影響しないが，
                // `match_string`には余分な文字が入るため，parse_refでの「号のみ」の判定に影響しうる
                link2.position.start = link2.position.start.saturating_sub(2);
                link2.match_string = text_chars[link2.position.start..=link2.position.end]
                  .iter()
                  .collect();
                (link2, new_pos)
              }
            };
            push_pattern(
              &mut ctx_find_patterns,
              FindPattern::Range {
                start: Box::new(link),
                end: Box::new(link2.clone()),
              },
            );
            ctx.set_current(link2);
            pos = new_pos;
          } else {
            push_pattern(
              &mut ctx_find_patterns,
              FindPattern::Single {
                find: Box::new(link.clone()),
              },
            );
            ctx.set_current(link);
            pos = new_pos;
          }
          is_registered = true;
          ctx_heiretsu.set_current(true);
        } else {
          pos += 1;
        }
        continue;
      } else {
        pos += 1;
        continue;
      }
    }

    // 読点や「及び」「又は」「若しくは」「並びに」（とそのひらがな表記）の時は文脈継続
    let conj_len = if c == '、' {
      Some(1)
    } else if CONJUNCTION_FIRST_CHARS.contains(&c) {
      match conjunction_len(&text_chars, pos) {
        Some(n) => Some(n),
        None => {
          // 「又」「及」「ま」「お」などで始まるが接続詞ではなかった．
          // 「まで」「おいて」「ならない」「もの」なども含まれるため影響が大きい点に注意（元実装の挙動）
          ctx.set_current_none();
          ctx_heiretsu.set_current(false);
          pos += 1;
          continue;
        }
      }
    } else {
      None
    };
    if let Some(n) = conj_len {
      pos += n;
      if ctx_heiretsu.get_current().unwrap_or(false) {
        ctx_heiretsu.set_current(true);
      } else if !is_registered {
        // 相対参照（次項など）や法令名の直後に並列接続詞が来た場合:
        // 保留中のリンクをSingleとして登録してコンテキストをリセットする
        if let Some(link) = ctx.get_current() {
          push_pattern(
            &mut ctx_find_patterns,
            FindPattern::Single {
              find: Box::new(link),
            },
          );
          is_registered = true;
        }
        ctx.set_current_none();
      }
      continue;
    }

    if let Some(link) = ctx.get_current() {
      if !is_registered {
        // 未登録の法令名のとき，つまり単独の法令名のときに登録する
        push_pattern(
          &mut ctx_find_patterns,
          FindPattern::Single {
            find: Box::new(link),
          },
        );
        is_registered = true;
      }
      ctx.set_current_none();
      if ctx_heiretsu.get_current().unwrap_or(false) {
        ctx_heiretsu.set_current(true);
      }
      pos += 1;
      continue;
    } else {
      // 特に何もない状況
      pos += 1;
      ctx_heiretsu.set_current(false);
      // find_patternsがあったら登録
      if let Some(find_patterns) = ctx_find_patterns.get_current()
        && !find_patterns.is_empty()
      {
        lst.push(find_patterns);
        ctx_find_patterns.set_current_none();
      }
      continue;
    }
  }

  // ループ終了後に残存する未登録リンクをflushする
  // （段落末尾が法令名で終わりcatch-allのelse節が実行されない場合への対応）
  if let Some(link) = ctx.get_current()
    && !is_registered
  {
    push_pattern(
      &mut ctx_find_patterns,
      FindPattern::Single {
        find: Box::new(link),
      },
    );
  }
  if let Some(find_patterns) = ctx_find_patterns.get_current()
    && !find_patterns.is_empty()
  {
    lst.push(find_patterns);
  }

  Ok(lst)
}

/// `pos`から始まる「第◯編第◯章…第◯条第◯項」を読み取る．
///
/// - `current`: 直前の参照（法令名や「同法」など）．これに読み取った番号を埋めて返す
/// - `husoku`: 附則の条項番号かどうか（`pos`は「附則第」の「第」の位置）
/// - `is_heiretsu`: 並列表現の途中かどうか．この場合マッチ範囲は番号部分だけになる
/// - `is_range`: 範囲の終端かどうか．この場合マッチ範囲は番号部分だけになる
/// - `has_hiragana`: テキストにひらがなが含まれるか（イロハ表記の判定に使う）
///
/// 戻り値は見つかった参照と，読み終えた位置（次に読むべき位置）．
/// 単位（編・章・節・款・目・条・項・号）が一つも見つからなかった場合は，読み終えた位置として`pos`をそのまま返す．
pub fn find_joukou_num(
  text_chars: &[char],
  pos: usize,
  current: Option<FindLink>,
  husoku: bool,
  is_heiretsu: bool,
  is_range: bool,
  has_hiragana: bool,
) -> Result<(FindLink, usize), RefError> {
  let mut pos_plus = 0;
  let mut nums = JoukouNumbers::default();
  // 「編・章・節・款・目・条・項・号」のいずれかを一度でも読み取れたかどうか．
  // 「第十三級」「様式第十三」のように，漢数字の後に単位を表す文字が続かない場合は
  // 法令上の参照ではないので，最終的に何も見つからなかった扱いにする
  let mut matched_unit = false;
  while text_chars.get(pos + pos_plus) == Some(&'第') {
    let mut s = String::from('第');
    pos_plus += 1;
    while let Some(&c) = text_chars.get(pos + pos_plus)
      && KANSUJI_CHARS.contains(&c)
    {
      s.push(c);
      pos_plus += 1;
    }
    let Some(&chapter_s) = text_chars.get(pos + pos_plus) else {
      break;
    };
    if !CHAPTER_CHARS.contains(&chapter_s) {
      break;
    }
    matched_unit = true;
    s.push(chapter_s);
    pos_plus += 1;

    // 枝番号検索
    while let Some(&no_c) = text_chars.get(pos + pos_plus)
      && (no_c == 'の' || no_c == 'ノ')
    {
      pos_plus += 1;
      let mut s2 = String::new();
      while let Some(&c) = text_chars.get(pos + pos_plus)
        && KANSUJI_CHARS.contains(&c)
      {
        s2.push(c);
        pos_plus += 1;
      }
      if s2.is_empty() {
        // 漢数字が取れていなかったらそれは枝番号ではないということ
        pos_plus -= 1;
        break;
      }
      // 漢数字が取れていたら枝番号なので追加
      s.push('の');
      s.push_str(&s2);
    }

    // 番号が十分に取れたのでパース
    let num = Number::parse(&s)?;
    match chapter_s {
      '編' => nums.part = Some(num),
      '章' => nums.chapter = Some(num),
      '節' => nums.section = Some(num),
      '款' => nums.subsection = Some(num),
      '目' => nums.division = Some(num),
      '条' => nums.article = Some(num),
      '項' => nums.paragraph = Some(num.base_number),
      // 号はLawに対応するフィールドが無いので，マッチ範囲に含めるだけで番号は捨てる
      _ => (),
    }
  }

  // 「第◯項イ」「第◯号ロ」のように，号と同様のイロハ表記が単位のすぐ後に
  // 続く場合はマッチ範囲に含める．号と同じく，このイロハ文字自体は
  // Numberなどのどの項目にも反映しない．
  // 「第三条アメリカ合衆国」のような外来語のカタカナと区別するため，
  // 続く文字がカタカナでない場合に限りイロハ文字として扱う．
  // 旧仮名遣いの法令は地の文が全てカタカナで書かれておりこの判定が機能しないため，
  // ひらがなが一切出現しない場合はイロハ表記の対象としない
  if has_hiragana
    && matched_unit
    && text_chars
      .get(pos + pos_plus)
      .is_some_and(|c| IROHA_CHARS.contains(c))
    && !text_chars
      .get(pos + pos_plus + 1)
      .is_some_and(|c| is_katakana(*c))
  {
    pos_plus += 1;
  }

  // 「第◯条ただし書」「第◯条本文」「第◯条前段」「第◯条中段」「第◯条後段」のように，
  // 条項番号の直後に参照範囲を限定する語句が続く場合はマッチ範囲に含める．
  // 号やイロハと同じく，この語句自体はNumberなどのどの項目にも反映しない
  if matched_unit
    && let Some(suffix) = CITATION_PART_SUFFIXES
      .iter()
      .find(|suffix| starts_with_at(text_chars, pos + pos_plus, suffix))
  {
    pos_plus += suffix.chars().count();
  }

  // 単位（編・章・節・款・目・条・項・号）が一つも見つからなかった場合は，
  // 「第十三級」「様式第十三」のような法令参照ではない文字列を誤って取ってしまうため，
  // 何も見つからなかったものとして扱う（呼び出し元は new_pos == pos で判定する）
  if !matched_unit {
    return Ok((
      FindLink {
        position: Position {
          start: pos,
          end: pos,
        },
        match_string: String::new(),
        find_law_link: FindLinkText::JouKou {
          part: None,
          chapter: None,
          section: None,
          subsection: None,
          division: None,
          article: None,
          paragraph: None,
          husoku,
        },
      },
      pos,
    ));
  }

  let new_pos = pos + pos_plus;
  // 「附則第」のときは「附則」の2文字分前から始まる
  let own_start = if husoku { pos.saturating_sub(2) } else { pos };

  // 全部の章節条項番号の取得が完了
  let Some(mut link) = current else {
    // 直前の参照が無いので，条項番号だけの参照として返す
    let link = FindLink {
      position: Position {
        start: own_start,
        end: new_pos - 1,
      },
      find_law_link: FindLinkText::JouKou {
        part: nums.part,
        chapter: nums.chapter,
        section: nums.section,
        subsection: nums.subsection,
        division: nums.division,
        article: nums.article,
        paragraph: nums.paragraph,
        husoku,
      },
      match_string: text_chars[own_start..new_pos].iter().collect::<String>(),
    };
    return Ok((link, new_pos));
  };

  // 直前の参照に番号を埋める
  if is_heiretsu || is_range {
    // 並列・範囲の終端のときは番号部分だけをマッチ範囲にする
    link.position = Position {
      start: own_start,
      end: new_pos - 1,
    };
    link.match_string = text_chars[pos..new_pos].iter().collect::<String>();
  } else {
    // 直前の参照（法令名など）から番号の終わりまでをマッチ範囲にする
    link.position.end = new_pos - 1;
    link.match_string = text_chars[link.position.start..new_pos]
      .iter()
      .collect::<String>();
  }
  // 附則ではなく項番号だけが書かれているとき（「同法第二項」など）は，項番号だけを書き換える
  let paragraph_only = !husoku && nums.is_paragraph_only();
  match &mut link.find_law_link {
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
      if paragraph_only {
        *paragraph = nums.paragraph;
      } else {
        *part = nums.part;
        *chapter = nums.chapter;
        *section = nums.section;
        *subsection = nums.subsection;
        *division = nums.division;
        *article = nums.article;
        *paragraph = nums.paragraph;
      }
    }
    FindLinkText::Doujou { kou } => {
      *kou = nums.paragraph;
    }
    FindLinkText::PreviousArticle { paragraph, .. } => {
      *paragraph = nums.paragraph;
    }
    FindLinkText::NextArticle { paragraph } => {
      *paragraph = nums.paragraph;
    }
    FindLinkText::JouKou {
      part,
      chapter,
      section,
      subsection,
      division,
      article,
      paragraph,
      husoku: husoku_v,
    } => {
      if paragraph_only {
        *paragraph = nums.paragraph;
      } else {
        // 「法附則第一条、第二条、第三条の場合」のように，附則の条項番号が
        // 読点などで列挙されている場合，2つ目以降はhusokuを引き継ぐ
        *husoku_v = husoku || *husoku_v;
        *part = nums.part;
        *chapter = nums.chapter;
        *section = nums.section;
        *subsection = nums.subsection;
        *division = nums.division;
        *article = nums.article;
        *paragraph = nums.paragraph;
      }
    }
    FindLinkText::Law(law) => {
      if paragraph_only {
        law.paragraph_number = nums.paragraph;
      } else {
        // 「法附則第一条、第二条、第三条の場合」のように，附則の条項番号が
        // 読点などで列挙されている場合，2つ目以降はhusokuを引き継ぐ
        law.husoku = husoku || law.husoku;
        law.part_number = nums.part;
        law.chapter_number = nums.chapter;
        law.section_number = nums.section;
        law.subsection_number = nums.subsection;
        law.division_number = nums.division;
        law.article_number = nums.article;
        law.paragraph_number = nums.paragraph;
      }
    }
    // その他の相対参照（「前項」「この条」など）には番号を埋めない
    _ => (),
  }
  Ok((link, new_pos))
}
