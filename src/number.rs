//! 法令で使われる番号（「第三条の二」の`3_2`など）

use crate::error::RefError;
use kansuji::Kansuji;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::sync::LazyLock;

/// 法令で使われる番号．
///
/// 「第三条の二の一」であれば`base_number: 3, eda_numbers: [2, 1]`となる．
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, Hash)]
pub struct Number {
  /// 一番トップの番号
  pub base_number: usize,
  /// 枝番号
  pub eda_numbers: Vec<usize>,
}

/// 番号を表す正規表現．
/// 名前付きグループはPythonの`re`でもそのまま使える`(?P<name>...)`記法で書いている
const NUMBER_RE: &str = r"第((?P<arabic_num>[0-9]+)|(?P<zenkaku_num>[０-９]+)|(?P<kansuji>[一二三四五六七八九十百千]+))(?P<suffix>(編|章|節|款|目|条|項|号))(?P<eda_str>((の|ノ)([0-9]+|[０-９]+|[一二三四五六七八九十百千]+))*)";

static NUMBER_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(NUMBER_RE).unwrap());

/// 全角数字の文字列を数値にする
pub fn parse_zenkaku_num(str: &str) -> Option<usize> {
  str
    .chars()
    .map(|c| match c {
      '０'..='９' => char::from_digit(c as u32 - '０' as u32, 10).unwrap(),
      _ => c,
    })
    .collect::<String>()
    .parse::<usize>()
    .ok()
}

/// 漢数字の文字列を数値にする
pub fn parse_kansuji(str: &str) -> Result<usize, RefError> {
  let kansuji = Kansuji::try_from(str).map_err(|_| RefError::KansujiParseError {
    str: str.to_string(),
  })?;
  let n: u128 = kansuji.into();
  Ok(n as usize)
}

/// 半角数字・全角数字・漢数字のいずれかで書かれた文字列を，この順に試して数値にする
pub fn parse_any_num(str: &str) -> Result<usize, RefError> {
  if let Ok(n) = str.parse::<usize>() {
    Ok(n)
  } else if let Some(n) = parse_zenkaku_num(str) {
    Ok(n)
  } else {
    parse_kansuji(str)
  }
}

impl Number {
  pub fn new(base_number: usize, eda_numbers: Vec<usize>) -> Self {
    Self {
      base_number,
      eda_numbers,
    }
  }

  /// "2_1"などのアンダーバーでつなぐ形式の文字列を生成する
  pub fn num_str(&self) -> String {
    let mut s = self.base_number.to_string();
    for n in self.eda_numbers.iter() {
      s.push('_');
      s.push_str(&n.to_string());
    }
    s
  }

  /// "1_2"などの文字列から生成する
  pub fn from_num_str(num_str: &str) -> Option<Self> {
    let mut n_lst = num_str.split('_').map(|s| s.parse::<usize>().ok());
    let base_number = n_lst.next()??;
    let eda_numbers = n_lst.collect::<Option<Vec<_>>>()?;
    Some(Number {
      base_number,
      eda_numbers,
    })
  }

  /// 「第三条の二」「第十二項」のような文字列から番号を読み取る．
  /// 単位（編・章・条など）の種類は読み捨てる
  pub fn parse(str: &str) -> Result<Self, RefError> {
    let Some(caps) = NUMBER_REGEX.captures(str) else {
      return Err(RefError::NoJoukouNumber);
    };
    let base_number = if let Some(arabic_num) = caps.name("arabic_num") {
      arabic_num.as_str().parse::<usize>().unwrap()
    } else if let Some(zenkaku_num) = caps.name("zenkaku_num") {
      parse_zenkaku_num(zenkaku_num.as_str()).unwrap()
    } else if let Some(kansuji) = caps.name("kansuji") {
      parse_kansuji(kansuji.as_str())?
    } else {
      return Err(RefError::NoJoukouNumber);
    };
    let mut eda_numbers = Vec::new();
    for s in caps["eda_str"]
      .replace('ノ', "の")
      .split('の')
      .filter(|s| !s.is_empty())
    {
      eda_numbers.push(parse_any_num(s)?);
    }
    Ok(Number {
      base_number,
      eda_numbers,
    })
  }
}

/// 基本の番号で比較し，同じなら枝番号を前から順に比較する．
/// 枝番号が途中まで同じ場合は枝番号が少ない方が前になる（第三条 < 第三条の二 < 第三条の二の一）
impl Ord for Number {
  fn cmp(&self, other: &Self) -> Ordering {
    if self.base_number == other.base_number {
      for (a_e, b_e) in self.eda_numbers.iter().zip(&other.eda_numbers) {
        if a_e != b_e {
          return a_e.cmp(b_e);
        }
      }
      self.eda_numbers.len().cmp(&other.eda_numbers.len())
    } else {
      self.base_number.cmp(&other.base_number)
    }
  }
}

impl PartialOrd for Number {
  fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
    Some(self.cmp(other))
  }
}
