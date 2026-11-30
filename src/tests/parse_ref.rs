use crate::egov::{LawCorpus, egov_xml_parse};
use crate::tests::prelude::*;

fn load_test_corpus() -> LawCorpus {
  let mut corpus = LawCorpus::new();
  let (info, contents) = egov_xml_parse(
    include_bytes!("data/test_law.xml"),
    Date::new_ad(2019, 5, 1),
    String::from("501AC0000000001"),
    String::from("000000000000000"),
  )
  .unwrap();
  corpus.insert(
    &[String::from("令和元年法律第一号"), String::from("テスト法")],
    info,
    contents,
  );
  let (info, contents) = egov_xml_parse(
    include_bytes!("data/other_law.xml"),
    Date::new_ad(2019, 5, 1),
    String::from("501AC0000000002"),
    String::from("000000000000000"),
  )
  .unwrap();
  corpus.insert(
    &[String::from("令和元年法律第二号"), String::from("別法")],
    info,
    contents,
  );
  corpus
}

/// 比較しやすいように，参照を（参照元の附則・条・項，位置，参照先の法令ID・附則・条・項，マッチした文字列）にする
type Summary = (
  bool,
  Option<String>,
  Option<usize>,
  (usize, usize),
  String,
  bool,
  Option<String>,
  Option<usize>,
  String,
);

fn summarize(l: &LawLink) -> Summary {
  let text = l.from.paragraph_text.clone().unwrap();
  let matched = text
    .chars()
    .skip(l.position.start)
    .take(l.position.end - l.position.start + 1)
    .collect::<String>();
  (
    l.from.husoku,
    l.from.article_number.as_ref().map(|n| n.num_str()),
    l.from.paragraph_number,
    (l.position.start, l.position.end),
    l.to.law_id.clone(),
    l.to.husoku,
    l.to.article_number.as_ref().map(|n| n.num_str()),
    l.to.paragraph_number,
    matched,
  )
}

#[test]
fn check_parse_ref_end_to_end() {
  let corpus = load_test_corpus();
  let target = &corpus.target_map["501AC0000000001_20190501_000000000000000"];
  let result = parse_ref(target, &corpus.law_map, &corpus.target_map)
    .iter()
    .map(summarize)
    .collect::<Vec<_>>();
  let this = || String::from("501AC0000000001");
  let other = || String::from("501AC0000000002");
  let s = |s: &str| Some(String::from(s));
  let expect: Vec<Summary> = vec![
    // 第一条: この法律は、別法（令和元年法律第二号）の特例を定めるものとする。
    (
      false,
      s("1"),
      Some(1),
      (0, 3),
      this(),
      false,
      None,
      None,
      "この法律".into(),
    ),
    // 法令名と法令番号は1つにまとめられる
    (
      false,
      s("1"),
      Some(1),
      (6, 17),
      other(),
      false,
      None,
      None,
      "別法（令和元年法律第二号".into(),
    ),
    // 第二条第一項: 前条の規定は、別法第三条第二項及び同法第五条の場合について準用する。
    (
      false,
      s("2"),
      Some(1),
      (0, 1),
      this(),
      false,
      s("1"),
      None,
      "前条".into(),
    ),
    (
      false,
      s("2"),
      Some(1),
      (7, 14),
      other(),
      false,
      s("3"),
      Some(2),
      "別法第三条第二項".into(),
    ),
    // 並列のときは番号の部分だけが位置になり，「同法」は直前の別の法律を指す
    (
      false,
      s("2"),
      Some(1),
      (19, 21),
      other(),
      false,
      s("5"),
      None,
      "第五条".into(),
    ),
    // 第二条第二項: 第一条から前条までの規定は、前項の場合に適用する。
    (
      false,
      s("2"),
      Some(2),
      (0, 6),
      this(),
      false,
      s("1"),
      None,
      "第一条から前条".into(),
    ),
    (
      false,
      s("2"),
      Some(2),
      (14, 15),
      this(),
      false,
      s("2"),
      Some(1),
      "前項".into(),
    ),
    // 附則: この法律は、公布の日から施行する。
    (
      true,
      None,
      Some(1),
      (0, 3),
      this(),
      false,
      None,
      None,
      "この法律".into(),
    ),
  ];
  assert_eq!(result, expect);
}

#[test]
fn check_law_link_json() {
  // 出力するJSONのキー（Python版などで読むときに使う）が変わっていないことを確認する
  let corpus = load_test_corpus();
  let target = &corpus.target_map["501AC0000000001_20190501_000000000000000"];
  let links = parse_ref(target, &corpus.law_map, &corpus.target_map);
  let json = serde_json::to_value(&links[3]).unwrap();
  assert_eq!(json["position"], serde_json::json!({"start": 7, "end": 14}));
  assert_eq!(json["link_type"], serde_json::json!("Cites"));
  assert_eq!(json["to"]["law_id"], serde_json::json!("501AC0000000002"));
  assert_eq!(json["to"]["law_type"], serde_json::json!("Act"));
  assert_eq!(json["to"]["name"], serde_json::json!("別法"));
  assert_eq!(
    json["to"]["date"],
    serde_json::json!({"year": 2019, "month": 5, "day": 1})
  );
  assert_eq!(
    json["to"]["article_number"],
    serde_json::json!({"base_number": 3, "eda_numbers": []})
  );
  assert_eq!(json["to"]["paragraph_number"], serde_json::json!(2));
  assert_eq!(json["from"]["name"], serde_json::json!("テスト法"));
  // JSONから読み戻せる
  let back: LawLink = serde_json::from_value(json).unwrap();
  assert_eq!(back, links[3]);
}
