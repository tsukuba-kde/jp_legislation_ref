//! e-Govの一括ダウンロードデータの読み込み．
//!
//! 想定するフォルダ構成（e-Gov法令検索の「法令データ一括ダウンロード」を展開したもの）:
//!
//! ```text
//! {egov_folder}/
//!   all_law_list.csv
//!   {法令ID}_{施行日YYYYMMDD}_{改正法令ID}/
//!     {法令ID}_{施行日YYYYMMDD}_{改正法令ID}.xml
//! ```
//!
//! XMLの解析に`japanese_law_xml_schema`を使うのはこのモジュールだけである．
//! Python版ではこのモジュールだけを別のXMLパーサ（`xml.etree.ElementTree`など）で書き直せばよい．

use crate::date::Date;
use crate::law::{Law, LawType};
use crate::number::Number;
use japanese_law_xml_schema::utils::{
  Toc, WithNumberArticle, text_from_paragraph_list, toc_list_from_main_provision,
  toc_list_from_suppl_provision, with_number_article_list_from_main_provision,
  with_number_article_list_from_suppl_provision,
};
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

/// e-Govのフォルダ名（`{法令ID}_{日付}_{改正法令ID}`）を分解したもの
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderName {
  pub law_id: String,
  pub date: Date,
  pub patch_id: String,
}

/// e-Govのフォルダ名を分解する
pub fn parse_folder_name(folder_name: &str) -> Option<FolderName> {
  let mut iter = folder_name.split('_');
  let law_id = iter.next()?.to_string();
  let date = Date::from_joined_str(iter.next()?)?;
  let patch_id = iter.next()?.to_string();
  Some(FolderName {
    law_id,
    date,
    patch_id,
  })
}

/// 法令名が法令番号だけで，括弧書きで件名が付いているもの（「明治五年太政官布告第三百三十七号（改暦ノ布告）」）
static RE_FIX_NAME: LazyLock<Regex> =
  LazyLock::new(|| Regex::new("^(?P<name>.+号)（(?P<kenmei>.+)）$").unwrap());

/// 人事院規則は「規則九―一三」のように参照されるので，「人事院」を除いた名前も登録する
static RE_JINJIIN: LazyLock<Regex> =
  LazyLock::new(|| Regex::new("人事院(?P<name>規則.+)").unwrap());

/// `all_law_list.csv`の中身から，法令IDごとに「法令名として本文中に出現しうる名前」の一覧を作る．
///
/// 名前の並び順は元実装と同じ（法令番号，件名，人事院規則の略称，法令名，旧法令の番号，旧法令名）．
/// 最後の名前が法令の中身（[`Law::name`]）に使われる．
pub fn parse_all_law_list(csv_text: &str) -> HashMap<String, Vec<String>> {
  let mut law_name_list = HashMap::new();
  // 1行目はヘッダ
  for line in csv_text.lines().skip(1) {
    if line.trim().is_empty() {
      continue;
    }
    // 元実装と同じく単純に','で区切る（このCSVの値には','が含まれない）
    let info = line.split(',').collect::<Vec<_>>();
    if info.len() < 12 {
      continue;
    }
    let law_id = info[11].to_string();
    let mut v = Vec::new();
    // 法令番号
    let law_num = info[1];
    if !law_num.is_empty() {
      v.push(law_num.to_string());
    }
    // 法令名
    let law_name = info[2];
    if !law_name.is_empty() {
      if let Some(caps) = RE_FIX_NAME.captures(law_name) {
        v.push(caps["name"].to_string());
        v.push(caps["kenmei"].to_string());
      }
      if let Some(caps) = RE_JINJIIN.captures(law_name) {
        v.push(caps["name"].to_string());
      }
      v.push(law_name.to_string());
    }
    // 旧法令名
    let old_law_name = info[4];
    if !old_law_name.is_empty() {
      if let Some(caps) = RE_FIX_NAME.captures(old_law_name) {
        v.push(caps["name"].to_string());
      }
      v.push(old_law_name.to_string());
    }
    law_name_list.insert(law_id, v);
  }
  law_name_list
}

/// `all_law_list.csv`の中身から，未施行の版（`未施行`列が空でない行）のフォルダ名の集合を作る．
/// フォルダ名は`本文URL`列（`https://laws.e-gov.go.jp/law/{法令ID}/{日付}_{改正法令ID}`）から作る
pub fn parse_not_in_force_folders(csv_text: &str) -> HashSet<String> {
  let mut set = HashSet::new();
  for line in csv_text.lines().skip(1) {
    let info = line.split(',').collect::<Vec<_>>();
    if info.len() < 14 || info[13].trim().is_empty() {
      continue;
    }
    if let Some(version) = info[12].rsplit('/').next() {
      set.insert(format!("{}_{}", info[11], version));
    }
  }
  set
}

/// 法令を[`LawCorpus::insert`]で登録する順にフォルダ名を並べ替える．
///
/// 同じ法令IDのフォルダ（版）が複数あるとき，法令名は後から登録した版で上書きされる．
/// そこで未施行の版を先に，施行済みの版を後に，それぞれの中ではフォルダ名（＝法令ID・日付）の順に並べる．
/// その結果，本文中の法令名は「施行済みの版のうち最新のもの」を指すことになる．
///
/// （元実装ではファイルシステムが返す順に登録していたため，どの版を指すかは決まっていなかった）
pub fn sort_for_registration(folders: &mut [String], not_in_force: &HashSet<String>) {
  folders.sort_by(|a, b| (!not_in_force.contains(a), a).cmp(&(!not_in_force.contains(b), b)));
}

/// `japanese_law_xml_schema`の法令の種類を変換する
pub fn law_type_from_schema(t: &japanese_law_xml_schema::law::LawType) -> LawType {
  use japanese_law_xml_schema::law::LawType as S;
  match t {
    S::Constitution => LawType::Constitution,
    S::Act => LawType::Act,
    S::CabinetOrder => LawType::CabinetOrder,
    S::ImperialOrder => LawType::ImperialOrder,
    S::MinisterialOrdinance => LawType::MinisterialOrdinance,
    S::Rule => LawType::Rule,
    S::Misc => LawType::Misc,
  }
}

fn number_from_schema(n: japanese_law_xml_schema::article_number::ArticleNumber) -> Number {
  Number {
    base_number: n.base_number,
    eda_numbers: n.eda_numbers,
  }
}

/// 条の番号（と，それが属する編・章などの番号）を設定する
fn set_numbers(law: &mut Law, number: &WithNumberArticle) {
  law.part_number = number.get_part().map(number_from_schema);
  law.chapter_number = number.get_chapter().map(number_from_schema);
  law.section_number = number.get_section().map(number_from_schema);
  law.subsection_number = number.get_subsection().map(number_from_schema);
  law.division_number = number.get_division().map(number_from_schema);
  law.article_number = Some(number_from_schema(number.get_article().num));
  law.paragraph_number = None;
  law.preamble = false;
}

/// 目次の項目（編・章・節・款・目，または条）の番号を設定する
fn set_numbers_from_toc(law: &mut Law, toc: &Toc) {
  law.part_number = toc.get_part().map(number_from_schema);
  law.chapter_number = toc.get_chapter().map(number_from_schema);
  law.section_number = toc.get_section().map(number_from_schema);
  law.subsection_number = toc.get_subsection().map(number_from_schema);
  law.division_number = toc.get_division().map(number_from_schema);
  law.article_number = toc.get_article().map(number_from_schema);
  law.paragraph_number = None;
  law.preamble = false;
}

/// 項（段落）を登録する
fn push_paragraph(
  law_data: &mut Vec<Law>,
  base: &Law,
  para: &japanese_law_xml_schema::paragraph::Paragraph,
) {
  let mut l = base.clone();
  l.preamble = false;
  l.paragraph_number = Some(para.num.base_number);
  l.paragraph_text = Some(text_from_paragraph_list(std::slice::from_ref(para)));
  law_data.push(l);
}

/// e-Govの法令XMLを読み込み，法令全体を表す`Law`と，法令の中身（前文・編章節款目条・項）の`Law`のリストを返す．
///
/// - 返す`Law`の`name`は`None`になっているので，必要に応じて呼び出し側で設定する
/// - 中身のリストには，法令全体・前文・目次の各項目（編〜条）・各項が含まれる．
///   参照の抽出対象になるのは本文（`paragraph_text`）を持つもの（前文と項）だけ
/// - 附則は，改正附則ではない（`AmendLawNum`属性を持たない）ものだけを対象にする
pub fn egov_xml_parse(
  buf: &[u8],
  date: Date,
  law_id: String,
  patch_id: String,
) -> anyhow::Result<(Law, Vec<Law>)> {
  let parsed_law = japanese_law_xml_schema::parse_xml(buf)?;
  let law_type = law_type_from_schema(&parsed_law.law_type);
  let mut law = Law::new(date, None, law_id, parsed_law.law_num, law_type);
  law.patch_id = Some(patch_id);
  let mut law_data = vec![law.clone()];

  // 前文を登録
  if !parsed_law.law_body.enact_statement.is_empty() {
    let mut preamble = law.clone();
    let mut s = String::new();
    for text in parsed_law.law_body.enact_statement {
      s.push_str(&text.to_string());
    }
    preamble.preamble = true;
    preamble.paragraph_text = Some(s);
    law_data.push(preamble);
  }

  // 本則の編番号・章番号・条番号などを登録
  for toc in toc_list_from_main_provision(&parsed_law.law_body.main_provision).iter() {
    let mut l = law.clone();
    set_numbers_from_toc(&mut l, toc);
    law_data.push(l);
  }

  // 本則の項を登録する
  let (with_number_articles, paragraphs) =
    with_number_article_list_from_main_provision(&parsed_law.law_body.main_provision);
  for a in with_number_articles.iter() {
    let mut l = law.clone();
    set_numbers(&mut l, a);
    for para in a.get_article().paragraph.iter() {
      push_paragraph(&mut law_data, &l, para);
    }
  }
  // 条に属さない項（条が無い法令の項）
  for para in paragraphs.iter().flatten() {
    push_paragraph(&mut law_data, &law, para);
  }

  // 附則も追加する．もとの法令のものだけを扱いたいのでamend_law_numがNoneのものを選ぶ
  if let Some(suppl_provision) = parsed_law
    .law_body
    .suppl_provision
    .iter()
    .find(|s| s.amend_law_num.is_none())
  {
    let mut husoku_law = law.clone();
    husoku_law.husoku = true;

    for toc in toc_list_from_suppl_provision(suppl_provision).iter() {
      let mut l = husoku_law.clone();
      set_numbers_from_toc(&mut l, toc);
      law_data.push(l);
    }

    let (with_number_articles, paragraphs) =
      with_number_article_list_from_suppl_provision(suppl_provision);
    for a in with_number_articles.iter() {
      let mut l = husoku_law.clone();
      set_numbers(&mut l, a);
      for para in a.get_article().paragraph.iter() {
        push_paragraph(&mut law_data, &l, para);
      }
    }
    for para in paragraphs.iter().flatten() {
      push_paragraph(&mut law_data, &husoku_law, para);
    }
  }

  Ok((law, law_data))
}

/// 参照抽出に必要な，全法令の情報
#[derive(Debug, Clone, Default)]
pub struct LawCorpus {
  /// 法令名・法令番号 → 法令全体を表す`Law`（[`crate::parse_ref::parse_ref`]の`law_map`）
  pub law_map: HashMap<String, Law>,
  /// `{法令ID}_{日付}_{改正法令ID}` → 法令の中身（[`crate::parse_ref::parse_ref`]の`target_map`）
  pub target_map: HashMap<String, Vec<Law>>,
}

impl LawCorpus {
  pub fn new() -> Self {
    Self::default()
  }

  /// 法令を1つ登録する．
  ///
  /// - `names`: この法令が本文中で呼ばれうる名前（[`parse_all_law_list`]の値）
  /// - `info`, `contents`: [`egov_xml_parse`]の戻り値
  ///
  /// 同じ名前の法令がすでに登録されていた場合は上書きする．
  /// 法令の中身の`name`には`names`の最後の名前を設定する（元実装の挙動）．
  pub fn insert(&mut self, names: &[String], info: Law, mut contents: Vec<Law>) {
    if names.is_empty() {
      // 名前が一つも無い法令は，元実装では解析対象にも参照先にもならない
      return;
    }
    for name in names {
      let mut l = info.clone();
      l.name = Some(name.clone());
      self.law_map.insert(name.clone(), l);
    }
    let last_name = names.last().unwrap();
    for l in contents.iter_mut() {
      l.name = Some(last_name.clone());
    }
    self.target_map.insert(info.law_and_patch_id(), contents);
  }
}
