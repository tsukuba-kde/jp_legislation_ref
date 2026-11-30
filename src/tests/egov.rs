use crate::egov::*;
use crate::tests::prelude::*;

#[test]
fn check_parse_folder_name() {
  assert_eq!(
    parse_folder_name("129AC0000000089_20250401_506AC0000000033"),
    Some(FolderName {
      law_id: String::from("129AC0000000089"),
      date: Date::new_ad(2025, 4, 1),
      patch_id: String::from("506AC0000000033"),
    })
  );
  assert_eq!(parse_folder_name("129AC0000000089_20250401"), None);
  assert_eq!(parse_folder_name("129AC0000000089_2025041_x"), None);
  assert_eq!(
    Date::new_ad(2025, 4, 1).joined_str(),
    String::from("20250401")
  );
}

#[test]
fn check_parse_all_law_list() {
  let csv = "\u{feff}法令種別,法令番号,法令名,法令名読み,旧法令名,公布日,改正法令名,改正法令番号,改正法令公布日,施行日,施行日備考,法令ID,本文URL,未施行
政令,明治五年太政官布告第三百三十七号,明治五年太政官布告第三百三十七号（改暦ノ布告）,かいれきのふこく,,明治五年十一月九日,,,明治五年十一月九日,明治五年十一月九日,,105DF0000000337,https://laws.e-gov.go.jp/law/105DF0000000337/18721109_000000000000000,
規則,昭和四十年人事院規則九―一三,人事院規則九―一三（独立行政法人等の職員の給与）,,旧名称,,,,,,,340RJNJ09013000,,

法律,明治二十九年法律第八十九号,民法,みんぽう,,明治二十九年四月二十七日,,,,,,129AC0000000089,,
";
  let list = parse_all_law_list(csv);
  assert_eq!(list.len(), 3);
  assert_eq!(
    list["105DF0000000337"],
    vec![
      "明治五年太政官布告第三百三十七号",
      "明治五年太政官布告第三百三十七号",
      "改暦ノ布告",
      "明治五年太政官布告第三百三十七号（改暦ノ布告）",
    ]
  );
  assert_eq!(
    list["340RJNJ09013000"],
    vec![
      "昭和四十年人事院規則九―一三",
      "規則九―一三（独立行政法人等の職員の給与）",
      "人事院規則九―一三（独立行政法人等の職員の給与）",
      "旧名称",
    ]
  );
  assert_eq!(
    list["129AC0000000089"],
    vec!["明治二十九年法律第八十九号", "民法"]
  );
}

#[test]
fn check_egov_xml_parse() {
  let (info, contents) = egov_xml_parse(
    include_bytes!("data/test_law.xml"),
    Date::new_ad(2019, 5, 1),
    String::from("501AC0000000001"),
    String::from("000000000000000"),
  )
  .unwrap();
  assert_eq!(info.law_id_text, "令和元年法律第一号");
  assert_eq!(info.law_type, LawType::Act);
  assert_eq!(info.name, None);
  assert_eq!(
    info.law_and_patch_id(),
    "501AC0000000001_20190501_000000000000000"
  );
  // 本文を持つもの（項）だけを取り出す
  let paragraphs = contents
    .iter()
    .filter_map(|l| {
      l.paragraph_text.as_ref().map(|t| {
        (
          l.husoku,
          l.article_number.as_ref().map(|n| n.base_number),
          l.paragraph_number,
          t.clone(),
        )
      })
    })
    .collect::<Vec<_>>();
  assert_eq!(
    paragraphs,
    vec![
      (
        false,
        Some(1),
        Some(1),
        String::from("この法律は、別法（令和元年法律第二号）の特例を定めるものとする。")
      ),
      (
        false,
        Some(2),
        Some(1),
        String::from("前条の規定は、別法第三条第二項及び同法第五条の場合について準用する。")
      ),
      (
        false,
        Some(2),
        Some(2),
        String::from("第一条から前条までの規定は、前項の場合に適用する。")
      ),
      (
        true,
        None,
        Some(1),
        String::from("この法律は、公布の日から施行する。")
      ),
    ]
  );
}

#[test]
fn check_sort_for_registration() {
  let csv = "法令種別,法令番号,法令名,法令名読み,旧法令名,公布日,改正法令名,改正法令番号,改正法令公布日,施行日,施行日備考,法令ID,本文URL,未施行
法律,番号,名前,,,,,,,,,A,https://laws.e-gov.go.jp/law/A/20250101_P1,
法律,番号,名前,,,,,,,,,A,https://laws.e-gov.go.jp/law/A/20260101_P2,○
法律,番号,名前,,,,,,,,,A,https://laws.e-gov.go.jp/law/A/20270101_P3,○
";
  let not_in_force = parse_not_in_force_folders(csv);
  assert_eq!(
    not_in_force,
    ["A_20260101_P2", "A_20270101_P3"]
      .iter()
      .map(|s| s.to_string())
      .collect()
  );
  let mut folders = vec![
    "A_20270101_P3".to_string(),
    "B_20200101_P0".to_string(),
    "A_20250101_P1".to_string(),
    "A_20240101_P0".to_string(),
    "A_20260101_P2".to_string(),
  ];
  sort_for_registration(&mut folders, &not_in_force);
  // 後に登録したものが優先されるので，Aの法令名は施行済みで最新の A_20250101_P1 を指す
  assert_eq!(
    folders,
    vec![
      "A_20260101_P2",
      "A_20270101_P3",
      "A_20240101_P0",
      "A_20250101_P1",
      "B_20200101_P0",
    ]
  );
}
