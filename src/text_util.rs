//! 文字列処理の補助関数と定数

use crate::position::Position;

/// 条項番号に使われる漢数字
pub const KANSUJI_CHARS: [char; 12] = [
  '一', '二', '三', '四', '五', '六', '七', '八', '九', '十', '百', '千',
];

/// 条項番号の単位（「第◯条」の「条」の部分）
pub const CHAPTER_CHARS: [char; 8] = ['編', '章', '節', '款', '目', '条', '項', '号'];

/// 号のイロハ表記（第◯項イ，第◯号ロ など）で使われるカタカナ一文字．
/// 「ノ」は枝番号（条ノ二 など）の連結文字と衝突するため対象外とする
pub const IROHA_CHARS: [char; 46] = [
  'イ', 'ロ', 'ハ', 'ニ', 'ホ', 'ヘ', 'ト', 'チ', 'リ', 'ヌ', 'ル', 'ヲ', 'ワ', 'カ', 'ヨ', 'タ',
  'レ', 'ソ', 'ツ', 'ネ', 'ナ', 'ラ', 'ム', 'ウ', 'ヰ', 'オ', 'ク', 'ヤ', 'マ', 'ケ', 'フ', 'コ',
  'エ', 'テ', 'ア', 'サ', 'キ', 'ユ', 'メ', 'ミ', 'シ', 'ヱ', 'ヒ', 'モ', 'セ', 'ス',
];

/// 「第◯条ただし書」「第◯条本文」「第◯条前段」のように，条項番号の直後に続き，
/// 参照範囲を条項の一部に限定する語句．「ただし書き」は「ただし書」より長いため，
/// 先に判定できるよう先頭に置く
pub const CITATION_PART_SUFFIXES: [&str; 6] =
  ["ただし書き", "ただし書", "本文", "前段", "中段", "後段"];

/// ひらがなかどうか（U+3041〜U+3096）
pub fn is_hiragana(c: char) -> bool {
  ('\u{3041}'..='\u{3096}').contains(&c)
}

/// カタカナかどうか（U+30A0〜U+30FF）
pub fn is_katakana(c: char) -> bool {
  ('\u{30A0}'..='\u{30FF}').contains(&c)
}

/// 旧仮名遣い（文語体）の法令はひらがなが一切出現せず，助詞などもすべて
/// カタカナで書かれる（例：「〜スル」「〜トキハ」）．そのような条文では
/// イロハ表記かどうかの判定（直後がカタカナでないこと）がほぼ機能しないため，
/// テキスト中にひらがなが一つでも含まれるかどうかで旧仮名遣いかどうかを判定する
pub fn contains_hiragana(text_chars: &[char]) -> bool {
  text_chars.iter().any(|c| is_hiragana(*c))
}

/// バイト位置から文字位置への変換表を作る．
///
/// Rustの`regex`や`str::match_indices`はバイト位置を返すため，
/// それを文字位置に直すのに使う．Pythonの`re`や`str.find`は最初から文字位置を返すので，
/// Python版ではこの関数は不要．
pub fn byte_to_char_index_map(text: &str) -> Vec<usize> {
  let mut map = vec![0; text.len() + 1];
  let mut char_index = 0;
  for (byte_index, _) in text.char_indices() {
    map[byte_index] = char_index;
    char_index += 1;
  }
  map[text.len()] = char_index;
  map
}

/// 引用を表す鉤括弧（「」）の範囲を取得する．入れ子の場合は一番外側の範囲だけを返す
pub fn inyo_range(text: &str) -> Vec<Position> {
  let mut v = Vec::new();
  let mut paren_dep = 0;
  let mut start = 0;
  for (i, c) in text.chars().enumerate() {
    if c == '「' {
      paren_dep += 1;
      if paren_dep == 1 {
        start = i
      }
    }
    if c == '」' {
      paren_dep -= 1;
      if paren_dep == 0 {
        v.push(Position { start, end: i })
      }
    }
  }
  v
}

/// `pos`が引用の鉤括弧の範囲（`inyo_lst`）のいずれかに完全に含まれるかどうか
pub fn is_in_inyo(inyo_lst: &[Position], start: usize, end: usize) -> bool {
  inyo_lst
    .iter()
    .any(|pos| pos.start <= start && pos.end >= end)
}

/// `text_chars[pos..]`が`s`で始まるかどうか
pub fn starts_with_at(text_chars: &[char], pos: usize, s: &str) -> bool {
  s.chars()
    .enumerate()
    .all(|(i, c)| text_chars.get(pos + i) == Some(&c))
}
