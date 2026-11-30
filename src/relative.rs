//! 「前条」「次章」「前各項」などの，参照元の位置から見た相対的な位置の解決．
//!
//! 元実装では`previous_part`・`previous_chapter`・…・`previous_article`のように
//! 階層ごとに同じ処理の関数が並んでいたが，ここでは階層（[`ArticleLayer`]）を引数に取る関数にまとめている．
//!
//! いずれの関数も`from_article_list`には参照元の法令の条項のリスト（[`Law`]の順序でソート済み）を渡す．

use crate::error::RefError;
use crate::law::{ArticleLayer, Law};

/// 項番号を持つものだけを取り出し，指定した階層で連続する重複を除く
fn dedup_with_layer(from_article_list: &[Law], layer: ArticleLayer) -> Vec<Law> {
  let mut l = from_article_list
    .iter()
    .filter(|l| l.paragraph_number.is_some())
    .cloned()
    .collect::<Vec<_>>();
  l.dedup_by(|l1, l2| l1.eq_numbers_with_layer(l2, layer));
  l
}

/// 「前◯編」「前◯章」「前◯節」「前◯款」「前◯目」「前◯条」を解決する．
///
/// `layer`の階層で`from`と同じ位置にあるものの直前`n`個を，`layer`より下の番号を消して返す．
/// `layer`に`ArticleLayer::Paragraph`を指定してはいけない（「前◯項」は[`previous_paragraph`]を使う）．
pub fn previous_structure(
  layer: ArticleLayer,
  n: usize,
  from: &Law,
  from_article_list: &[Law],
) -> Result<Vec<Law>, RefError> {
  let l = dedup_with_layer(from_article_list, layer);
  // 一致するものが複数あれば最後のものを使う
  let index_opt = l
    .iter()
    .rposition(|l| l.eq_numbers_with_layer(from, layer) && l.husoku == from.husoku);
  match index_opt {
    Some(index) if index >= n => Ok(
      l[index - n..index]
        .iter()
        .map(|law| law.clear_below(layer))
        .collect(),
    ),
    _ => Err(RefError::NotFoundPreviousJou),
  }
}

/// 「前各条」を解決する．`from`の条より前のすべての条を返す
pub fn previous_all_article(from: &Law, from_article_list: &[Law]) -> Vec<Law> {
  let l = dedup_with_layer(from_article_list, ArticleLayer::Article);
  l.iter()
    .take_while(|l| !(l.article_number == from.article_number && l.husoku == from.husoku))
    .map(|l| l.clear_below(ArticleLayer::Article))
    .collect()
}

/// `from`と同じ条に属する項を順番に並べたもの
fn paragraphs_in_same_article(from: &Law, from_article_list: &[Law]) -> Vec<Law> {
  let mut l = from_article_list
    .iter()
    .filter(|l| l.paragraph_number.is_some() && l.article_number == from.article_number)
    .cloned()
    .collect::<Vec<_>>();
  l.sort();
  l
}

/// 「前◯項」を解決する．`from`と同じ条の中で，`from`の直前`n`個の項を返す
pub fn previous_paragraph(
  n: usize,
  from: &Law,
  from_article_list: &[Law],
) -> Result<Vec<Law>, RefError> {
  let l = paragraphs_in_same_article(from, from_article_list);
  // 一致するものが複数あれば最初のものを使う
  let index_opt = l.iter().position(|l| {
    l.article_number == from.article_number
      && l.paragraph_number == from.paragraph_number
      && l.husoku == from.husoku
  });
  match index_opt {
    Some(index) if index >= n => Ok(l[index - n..index].to_vec()),
    _ => Err(RefError::NotFoundPreviousKou),
  }
}

/// 「前各項」を解決する．`from`と同じ条の中で，`from`より前のすべての項を返す
pub fn previous_all_paragraph(from: &Law, from_article_list: &[Law]) -> Vec<Law> {
  let l = paragraphs_in_same_article(from, from_article_list);
  l.into_iter()
    .take_while(|l| {
      !(l.article_number == from.article_number
        && l.paragraph_number == from.paragraph_number
        && l.husoku == from.husoku)
    })
    .collect()
}

/// 「次編」「次章」「次節」「次款」「次目」「次条」を解決する．
///
/// `layer`の階層で`from`と同じ位置にあるものの次のものを，`layer`より下の番号を消して返す．
/// `layer`に`ArticleLayer::Paragraph`を指定してはいけない（「次項」は[`next_paragraph`]を使う）．
pub fn next_structure(
  layer: ArticleLayer,
  from: &Law,
  from_article_list: &[Law],
) -> Result<Law, RefError> {
  let l = dedup_with_layer(from_article_list, layer);
  l.windows(2)
    .find(|w| {
      w[0].eq_numbers_with_layer(from, layer)
        && w[0].husoku == from.husoku
        && w[1].husoku == from.husoku
    })
    .map(|w| w[1].clear_below(layer))
    .ok_or(RefError::NotFoundNextJou)
}

/// 「次項」を解決する．`from`と同じ条の中で，`from`の次の項を返す
pub fn next_paragraph(from: &Law, from_article_list: &[Law]) -> Result<Law, RefError> {
  let l = from_article_list
    .iter()
    .filter(|l| l.paragraph_number.is_some())
    .collect::<Vec<_>>();
  l.windows(2)
    .find(|w| {
      w[0].article_number == from.article_number
        && w[0].paragraph_number == from.paragraph_number
        && w[0].husoku == from.husoku
        && w[1].article_number == from.article_number
        && w[1].husoku == from.husoku
    })
    .map(|w| w[1].clone())
    .ok_or(RefError::NotFoundNextKou)
}
