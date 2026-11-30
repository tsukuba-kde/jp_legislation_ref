use crate::tests::prelude::*;

#[test]
fn check_find_joukou_num_1() {
  let s = "森林法（明治四十年法律第四十三号）（以下「旧法」という。）第九条又は第六十九条ノ三の規定により編成された施業案及び同法第十条第一項の規定により都道府県知事がした指定であつて森林法（昭和二十六年法律第二百四十九号）（以下「新法」という。）の施行の際現に効力を有するものについては、新法附則第二項の規定にかかわらず、旧法第九条から第十一条ノ二まで、第十三条ノ三、第六十九条ノ三、第六十九条ノ四、第九十四条ノ二第一項から第四項まで、第百三条第二項及び第三項の規定は、その施業案又はその指定に係る森林の所在する森林区について第三条第三項の規定により定められた森林区実施計画の期間が開始するまでは、なおその効力を有する。";
  let text_chars = s.chars().collect::<Vec<_>>();
  let num = find_joukou_num(&text_chars, 195, None, false, false, false, true).unwrap();
  let expect = (
    FindLink {
      position: Position {
        start: 195,
        end: 204,
      },
      match_string: "第九十四条ノ二第一項".to_string(),
      find_law_link: FindLinkText::JouKou {
        part: None,
        chapter: None,
        section: None,
        subsection: None,
        division: None,
        article: Some(Number {
          base_number: 94,
          eda_numbers: vec![2],
        }),
        paragraph: Some(1),
        husoku: false,
      },
    },
    205,
  );
  assert_eq!(expect, num);

  let num = find_joukou_num(&text_chars, 34, None, false, false, false, true).unwrap();
  let expect = (
    FindLink {
      position: Position { start: 34, end: 40 },
      match_string: "第六十九条ノ三".to_string(),
      find_law_link: FindLinkText::JouKou {
        part: None,
        chapter: None,
        section: None,
        subsection: None,
        division: None,
        article: Some(Number {
          base_number: 69,
          eda_numbers: vec![3],
        }),
        paragraph: None,
        husoku: false,
      },
    },
    41,
  );
  assert_eq!(expect, num);

  let num = find_joukou_num(&text_chars, 34, None, false, false, false, true).unwrap();
  let expect = (
    FindLink {
      position: Position { start: 34, end: 40 },
      match_string: "第六十九条ノ三".to_string(),
      find_law_link: FindLinkText::JouKou {
        part: None,
        chapter: None,
        section: None,
        subsection: None,
        division: None,
        article: Some(Number {
          base_number: 69,
          eda_numbers: vec![3],
        }),
        paragraph: None,
        husoku: false,
      },
    },
    41,
  );
  assert_eq!(expect, num);
}

#[test]
fn check_find_joukou_list_for_paren() {
  let text = "法第六条第一項の主務省令で定める交付等は、中小企業等協同組合法第四十条第十二項第二号（同法第六十九条及び第八十二条の八において準用する場合を含む。）、第六十三条の四第二項第二号で定める";

  let law1 = Law::new(
    Date::new_ad(1907, 1, 1),
    Some(String::from("法")),
    String::from("law1"),
    String::from("law1"),
    LawType::Act,
  );
  let law2 = Law::new(
    Date::new_ad(1951, 1, 1),
    Some(String::from("中小企業等協同組合法")),
    String::from("law2"),
    String::from("law2"),
    LawType::Act,
  );

  let find_link_list = vec![
    FindLink {
      match_string: String::from("法"),
      position: Position { start: 0, end: 0 },
      find_law_link: FindLinkText::Law(Box::new(law1.clone())),
    },
    FindLink {
      match_string: String::from("中小企業等協同組合法"),
      position: Position { start: 21, end: 30 },
      find_law_link: FindLinkText::Law(Box::new(law2.clone())),
    },
    FindLink {
      match_string: String::from("同法"),
      position: Position { start: 43, end: 44 },
      find_law_link: FindLinkText::Douhou {
        part: None,
        chapter: None,
        section: None,
        subsection: None,
        division: None,
        article: None,
        paragraph: None,
      },
    },
  ];

  let result = find_all_joukou_list(text, &find_link_list, &[]).unwrap();

  let expect = vec![
    vec![FindPattern::Single {
      find: Box::new(FindLink {
        position: Position { start: 0, end: 6 },
        match_string: String::from("法第六条第一項"),
        find_law_link: FindLinkText::Law(Box::new(Law {
          article_number: Some(Number {
            base_number: 6,
            eda_numbers: Vec::new(),
          }),
          paragraph_number: Some(1),
          ..law1.clone()
        })),
      }),
    }],
    vec![
      FindPattern::Single {
        find: Box::new(FindLink {
          position: Position { start: 43, end: 49 },
          match_string: String::from("同法第六十九条"),
          find_law_link: FindLinkText::Douhou {
            part: None,
            chapter: None,
            section: None,
            subsection: None,
            division: None,
            article: Some(Number {
              base_number: 69,
              eda_numbers: Vec::new(),
            }),
            paragraph: None,
          },
        }),
      },
      FindPattern::Single {
        find: Box::new(FindLink {
          position: Position { start: 52, end: 58 },
          match_string: String::from("第八十二条の八"),
          find_law_link: FindLinkText::Douhou {
            part: None,
            chapter: None,
            section: None,
            subsection: None,
            division: None,
            article: Some(Number {
              base_number: 82,
              eda_numbers: vec![8],
            }),
            paragraph: None,
          },
        }),
      },
    ],
    vec![
      FindPattern::Single {
        find: Box::new(FindLink {
          position: Position { start: 21, end: 41 },
          match_string: String::from("中小企業等協同組合法第四十条第十二項第二号"),
          find_law_link: FindLinkText::Law(Box::new(Law {
            article_number: Some(Number {
              base_number: 40,
              eda_numbers: Vec::new(),
            }),
            paragraph_number: Some(12),
            ..law2.clone()
          })),
        }),
      },
      FindPattern::Single {
        find: Box::new(FindLink {
          position: Position { start: 75, end: 87 },
          match_string: String::from("第六十三条の四第二項第二号"),
          find_law_link: FindLinkText::Law(Box::new(Law {
            article_number: Some(Number {
              base_number: 63,
              eda_numbers: vec![4],
            }),
            paragraph_number: Some(2),
            ..law2.clone()
          })),
        }),
      },
    ],
  ];

  let zip = result.iter().zip(expect.iter());
  for (r, e) in zip {
    assert_eq!(r, e)
  }
  assert!(result.len() == expect.len());
}

#[test]
fn check_find_joukou_list() {
  let text = "森林法（明治四十年法律第四十三号）（以下「旧法」という。）第九条又は第六十九条ノ三の規定により編成された施業案及び同法第十条第一項の規定により都道府県知事がした指定であつて森林法（昭和二十六年法律第二百四十九号）（以下「新法」という。）の施行の際現に効力を有するものについては、新法附則第二項の規定にかかわらず、旧法第九条から第十一条ノ二まで、第十三条ノ三、第六十九条ノ三、第六十九条ノ四、第九十四条ノ二第一項から第四項まで、第百三条第二項及び第三項の規定は、その施業案又はその指定に係る森林の所在する森林区について第三条第三項の規定により定められた森林区実施計画の期間が開始するまでは、なおその効力を有する。";

  let law1 = Law::new(
    Date::new_ad(1907, 1, 1),
    Some(String::from("森林法")),
    String::from("law1"),
    String::from("law1"),
    LawType::Act,
  );
  let law2 = Law::new(
    Date::new_ad(1951, 1, 1),
    Some(String::from("森林法")),
    String::from("law2"),
    String::from("law2"),
    LawType::Act,
  );

  let find_link_list = vec![
    FindLink {
      match_string: String::from("森林法（明治四十年法律第四十三号"),
      position: Position { start: 0, end: 15 },
      find_law_link: FindLinkText::Law(Box::new(law1.clone())),
    },
    FindLink {
      match_string: String::from("同法"),
      position: Position { start: 57, end: 58 },
      find_law_link: FindLinkText::Douhou {
        part: None,
        chapter: None,
        section: None,
        subsection: None,
        division: None,
        article: None,
        paragraph: None,
      },
    },
    FindLink {
      match_string: String::from("森林法（昭和二十六年法律第二百四十九号"),
      position: Position {
        start: 86,
        end: 104,
      },
      find_law_link: FindLinkText::Law(Box::new(law2.clone())),
    },
    FindLink {
      match_string: String::from("新法"),
      position: Position {
        start: 139,
        end: 140,
      },
      find_law_link: FindLinkText::Law(Box::new(law2.clone())),
    },
    FindLink {
      match_string: String::from("旧法"),
      position: Position {
        start: 156,
        end: 157,
      },
      find_law_link: FindLinkText::Law(Box::new(law1.clone())),
    },
  ];

  let result = find_all_joukou_list(text, &find_link_list, &[]).unwrap();

  let expect = vec![
    vec![
      FindPattern::Single {
        find: Box::new(FindLink {
          position: Position { start: 0, end: 31 },
          match_string: String::from(
            "森林法（明治四十年法律第四十三号）（以下「旧法」という。）第九条",
          ),
          find_law_link: FindLinkText::Law(Box::new(Law {
            article_number: Some(Number {
              base_number: 9,
              eda_numbers: Vec::new(),
            }),
            ..law1.clone()
          })),
        }),
      },
      FindPattern::Single {
        find: Box::new(FindLink {
          position: Position { start: 34, end: 40 },
          match_string: String::from("第六十九条ノ三"),
          find_law_link: FindLinkText::Law(Box::new(Law {
            article_number: Some(Number {
              base_number: 69,
              eda_numbers: vec![3],
            }),
            ..law1.clone()
          })),
        }),
      },
    ],
    vec![FindPattern::Single {
      find: Box::new(FindLink {
        position: Position { start: 57, end: 64 },
        match_string: String::from("同法第十条第一項"),
        find_law_link: FindLinkText::Douhou {
          part: None,
          chapter: None,
          section: None,
          subsection: None,
          division: None,
          article: Some(Number {
            base_number: 10,
            eda_numbers: Vec::new(),
          }),
          paragraph: Some(1),
        },
      }),
    }],
    vec![FindPattern::Single {
      find: Box::new(FindLink {
        match_string: String::from("森林法（昭和二十六年法律第二百四十九号"),
        position: Position {
          start: 86,
          end: 104,
        },
        find_law_link: FindLinkText::Law(Box::new(law2.clone())),
      }),
    }],
    vec![FindPattern::Single {
      find: Box::new(FindLink {
        match_string: String::from("新法附則第二項"),
        position: Position {
          start: 139,
          end: 145,
        },
        find_law_link: FindLinkText::Law(Box::new(Law {
          paragraph_number: Some(2),
          husoku: true,
          ..law2.clone()
        })),
      }),
    }],
    vec![
      FindPattern::Range {
        start: Box::new(FindLink {
          match_string: String::from("旧法第九条"),
          position: Position {
            start: 156,
            end: 160,
          },
          find_law_link: FindLinkText::Law(Box::new(Law {
            article_number: Some(Number {
              base_number: 9,
              eda_numbers: Vec::new(),
            }),
            ..law1.clone()
          })),
        }),
        end: Box::new(FindLink {
          match_string: String::from("第十一条ノ二"),
          position: Position {
            start: 163,
            end: 168,
          },
          find_law_link: FindLinkText::Law(Box::new(Law {
            article_number: Some(Number {
              base_number: 11,
              eda_numbers: vec![2],
            }),
            ..law1.clone()
          })),
        }),
      },
      FindPattern::Single {
        find: Box::new(FindLink {
          match_string: String::from("第十三条ノ三"),
          position: Position {
            start: 172,
            end: 177,
          },
          find_law_link: FindLinkText::Law(Box::new(Law {
            article_number: Some(Number {
              base_number: 13,
              eda_numbers: vec![3],
            }),
            ..law1.clone()
          })),
        }),
      },
      FindPattern::Single {
        find: Box::new(FindLink {
          match_string: String::from("第六十九条ノ三"),
          position: Position {
            start: 179,
            end: 185,
          },
          find_law_link: FindLinkText::Law(Box::new(Law {
            article_number: Some(Number {
              base_number: 69,
              eda_numbers: vec![3],
            }),
            ..law1.clone()
          })),
        }),
      },
      FindPattern::Single {
        find: Box::new(FindLink {
          match_string: String::from("第六十九条ノ四"),
          position: Position {
            start: 187,
            end: 193,
          },
          find_law_link: FindLinkText::Law(Box::new(Law {
            article_number: Some(Number {
              base_number: 69,
              eda_numbers: vec![4],
            }),
            ..law1.clone()
          })),
        }),
      },
      FindPattern::Range {
        start: Box::new(FindLink {
          match_string: String::from("第九十四条ノ二第一項"),
          position: Position {
            start: 195,
            end: 204,
          },
          find_law_link: FindLinkText::Law(Box::new(Law {
            article_number: Some(Number {
              base_number: 94,
              eda_numbers: vec![2],
            }),
            paragraph_number: Some(1),
            ..law1.clone()
          })),
        }),
        end: Box::new(FindLink {
          match_string: String::from("第四項"),
          position: Position {
            start: 207,
            end: 209,
          },
          find_law_link: FindLinkText::Law(Box::new(Law {
            article_number: Some(Number {
              base_number: 94,
              eda_numbers: vec![2],
            }),
            paragraph_number: Some(4),
            ..law1.clone()
          })),
        }),
      },
      FindPattern::Single {
        find: Box::new(FindLink {
          match_string: String::from("第百三条第二項"),
          position: Position {
            start: 213,
            end: 219,
          },
          find_law_link: FindLinkText::Law(Box::new(Law {
            article_number: Some(Number {
              base_number: 103,
              eda_numbers: Vec::new(),
            }),
            paragraph_number: Some(2),
            ..law1.clone()
          })),
        }),
      },
      FindPattern::Single {
        find: Box::new(FindLink {
          match_string: String::from("第三項"),
          position: Position {
            start: 222,
            end: 224,
          },
          find_law_link: FindLinkText::Law(Box::new(Law {
            article_number: Some(Number {
              base_number: 103,
              eda_numbers: Vec::new(),
            }),
            paragraph_number: Some(3),
            ..law1.clone()
          })),
        }),
      },
    ],
    vec![FindPattern::Single {
      find: Box::new(FindLink {
        match_string: String::from("第三条第三項"),
        position: Position {
          start: 258,
          end: 263,
        },
        find_law_link: FindLinkText::JouKou {
          husoku: false,
          part: None,
          chapter: None,
          section: None,
          subsection: None,
          division: None,
          article: Some(Number {
            base_number: 3,
            eda_numbers: Vec::new(),
          }),
          paragraph: Some(3),
        },
      }),
    }],
  ];

  let zip = result.iter().zip(expect.iter());
  for (r, e) in zip {
    assert_eq!(r, e)
  }
  assert!(result.len() == expect.len());
}

#[test]
fn check_find_joukou_list_for_jogaikaki_paren() {
  // 「第五条（第二項を除く）」の括弧内の「第二項」は，第五条の第二項を指す
  // （fromに相当する法令の第二項を指してはいけない）
  let text = "第五条（第二項を除く）及び第六条の規定を適用する。";

  let result = find_all_joukou_list(text, &[], &[]).unwrap();

  let expect = vec![
    vec![FindPattern::Single {
      find: Box::new(FindLink {
        position: Position { start: 4, end: 6 },
        match_string: String::from("第二項"),
        find_law_link: FindLinkText::JouKou {
          part: None,
          chapter: None,
          section: None,
          subsection: None,
          division: None,
          article: Some(Number {
            base_number: 5,
            eda_numbers: Vec::new(),
          }),
          paragraph: Some(2),
          husoku: false,
        },
      }),
    }],
    vec![
      FindPattern::Single {
        find: Box::new(FindLink {
          position: Position { start: 0, end: 2 },
          match_string: String::from("第五条"),
          find_law_link: FindLinkText::JouKou {
            part: None,
            chapter: None,
            section: None,
            subsection: None,
            division: None,
            article: Some(Number {
              base_number: 5,
              eda_numbers: Vec::new(),
            }),
            paragraph: None,
            husoku: false,
          },
        }),
      },
      FindPattern::Single {
        find: Box::new(FindLink {
          position: Position { start: 13, end: 15 },
          match_string: String::from("第六条"),
          find_law_link: FindLinkText::JouKou {
            part: None,
            chapter: None,
            section: None,
            subsection: None,
            division: None,
            article: Some(Number {
              base_number: 6,
              eda_numbers: Vec::new(),
            }),
            paragraph: None,
            husoku: false,
          },
        }),
      },
    ],
  ];

  let zip = result.iter().zip(expect.iter());
  for (r, e) in zip {
    assert_eq!(r, e)
  }
  assert!(result.len() == expect.len());
}

#[test]
fn check_find_joukou_list_for_normal_paren_no_jogaikaki() {
  // 除外表現ではない普通の括弧書き（「準用する場合を含む」など）では，
  // 括弧内の項番号のみの参照は括弧外の条文を引き継がない（Douhouのfromに解決される想定）
  let text = "第五条（第二項に規定する場合を含む）及び第六条の規定を適用する。";

  let result = find_all_joukou_list(text, &[], &[]).unwrap();

  // 括弧内の「第二項」は第五条を引き継がず，articleがNoneのまま（fromの項として解決される）
  let paren_group = result
    .iter()
    .find(|group| {
      group
        .iter()
        .any(|p| matches!(p, FindPattern::Single { find } if find.match_string == "第二項"))
    })
    .expect("第二項 を含むグループが見つかること");
  match &paren_group[0] {
    FindPattern::Single { find } => match &find.find_law_link {
      FindLinkText::JouKou {
        article, paragraph, ..
      } => {
        assert_eq!(*article, None);
        assert_eq!(*paragraph, Some(2));
      }
      other => panic!("unexpected find_law_link: {:?}", other),
    },
    other => panic!("unexpected find pattern: {:?}", other),
  }
}

#[test]
fn check_find_joukou_num_no_unit_suffix_is_not_matched() {
  // 「第十三級」の「級」，「様式第十三」の後続文字は編・章・節・款・目・条・項・号の
  // いずれでもないので，法令参照として取ってはいけない
  let text = "船員は第十三級の障害を有するに至つたときは、手当金を受けることができる。";
  let text_chars = text.chars().collect::<Vec<_>>();
  let (_link, new_pos) = find_joukou_num(&text_chars, 3, None, false, false, false, true).unwrap();
  assert_eq!(new_pos, 3);

  let text = "様式第十三に定めるところにより申請しなければならない。";
  let text_chars = text.chars().collect::<Vec<_>>();
  let (_link, new_pos) = find_joukou_num(&text_chars, 2, None, false, false, false, true).unwrap();
  assert_eq!(new_pos, 2);
}

#[test]
fn check_find_joukou_list_no_unit_suffix_is_not_matched() {
  // find_all_joukou_list のレベルでも，単位の付かない「第◯」は結果に含まれない
  let text = "船員は第十三級の障害を有するに至つたときは、手当金を受けることができる。";
  let result = find_all_joukou_list(text, &[], &[]).unwrap();
  assert!(result.is_empty());

  let text = "様式第十三に定めるところにより申請しなければならない。";
  let result = find_all_joukou_list(text, &[], &[]).unwrap();
  assert!(result.is_empty());
}

#[test]
fn check_find_joukou_num_iroha_suffix() {
  // 「第五条第二項イ」「第五条第二項ロ」のように，号と同様のイロハ表記が
  // 単位のすぐ後に続く場合，マッチ範囲には含めるが，article・paragraphなどの
  // どの項目にも反映しない（号と同じ扱い）
  for (text, kana) in [
    ("第五条第二項イに規定する場合は、この限りでない。", "イ"),
    ("第五条第二項ロに規定する場合は、この限りでない。", "ロ"),
  ] {
    let text_chars = text.chars().collect::<Vec<_>>();
    let (link, new_pos) = find_joukou_num(&text_chars, 0, None, false, false, false, true).unwrap();
    assert_eq!(new_pos, 7);
    assert_eq!(link.match_string, format!("第五条第二項{kana}"));
    assert_eq!(
      link.find_law_link,
      FindLinkText::JouKou {
        part: None,
        chapter: None,
        section: None,
        subsection: None,
        division: None,
        article: Some(Number {
          base_number: 5,
          eda_numbers: Vec::new(),
        }),
        paragraph: Some(2),
        husoku: false,
      }
    );
  }
}

#[test]
fn check_find_joukou_num_branch_number_not_confused_with_iroha() {
  // 枝番号の「ノ」（第三条ノ二 など）はイロハ表記の対象から除外しているため，
  // 従来通り枝番号として解釈される
  let text = "森林法第三条ノ二の規定により編成された施業案";
  let text_chars = text.chars().collect::<Vec<_>>();
  let (link, new_pos) = find_joukou_num(&text_chars, 3, None, false, false, false, true).unwrap();
  assert_eq!(new_pos, 8);
  assert_eq!(link.match_string, "第三条ノ二");
  assert_eq!(
    link.find_law_link,
    FindLinkText::JouKou {
      part: None,
      chapter: None,
      section: None,
      subsection: None,
      division: None,
      article: Some(Number {
        base_number: 3,
        eda_numbers: vec![2],
      }),
      paragraph: None,
      husoku: false,
    }
  );
}

#[test]
fn check_find_joukou_num_katakana_word_not_confused_with_iroha() {
  // 「第三条アメリカ合衆国」のように，イロハ表記の直後に別のカタカナが
  // 続く場合は外来語などの一部とみなし，イロハ表記としては取らない
  let text = "第三条アメリカ合衆国との協定に基づき";
  let text_chars = text.chars().collect::<Vec<_>>();
  let (link, new_pos) = find_joukou_num(&text_chars, 0, None, false, false, false, true).unwrap();
  assert_eq!(new_pos, 3);
  assert_eq!(link.match_string, "第三条");
}

#[test]
fn check_find_joukou_list_husoku_heiretsu() {
  // 「法附則第一条、第二条及び第三条の場合」のように，附則の条項番号が
  // 読点や及び等で列挙されている場合，2つ目以降もhusoku: trueになる
  let text = "法附則第一条、第二条及び第三条の場合には、この限りでない。";

  let result = find_all_joukou_list(text, &[], &[]).unwrap();

  assert_eq!(result.len(), 1);
  assert_eq!(result[0].len(), 3);
  for pattern in &result[0] {
    match pattern {
      FindPattern::Single { find } => match &find.find_law_link {
        FindLinkText::JouKou { husoku, .. } => assert!(husoku, "{find:?} should be husoku"),
        other => panic!("unexpected find_law_link: {:?}", other),
      },
      other => panic!("unexpected find pattern: {:?}", other),
    }
  }
}

#[test]
fn check_find_joukou_list_husoku_range() {
  // 「法附則第一条から第三条まで」のような範囲指定でも，
  // 開始・終了ともにhusoku: trueになる
  let text = "法附則第一条から第三条までの場合には、この限りでない。";

  let result = find_all_joukou_list(text, &[], &[]).unwrap();

  assert_eq!(result.len(), 1);
  assert_eq!(result[0].len(), 1);
  match &result[0][0] {
    FindPattern::Range { start, end } => {
      for find in [start, end] {
        match &find.find_law_link {
          FindLinkText::JouKou { husoku, .. } => assert!(husoku, "{find:?} should be husoku"),
          other => panic!("unexpected find_law_link: {:?}", other),
        }
      }
    }
    other => panic!("unexpected find pattern: {:?}", other),
  }
}

#[test]
fn check_find_all_joukou_list_relative_range_end() {
  // 「第五条から前条まで」「第五条から次条まで」「第五条からこの条まで」
  // 「第五条第一項から前項まで」「第五条第一項から次項まで」のように，範囲の終端が
  // 「第◯条」ではなく相対参照になっている場合でも，正しくRangeとして取れる
  for (text, expect_end) in [
    (
      "第五条から前条まで",
      FindLinkText::PreviousArticle {
        n: 1,
        paragraph: None,
      },
    ),
    (
      "第五条から次条まで",
      FindLinkText::NextArticle { paragraph: None },
    ),
    ("第五条からこの条まで", FindLinkText::ThisArticle),
    (
      "第五条第一項から前項まで",
      FindLinkText::PreviousParagraph { n: 1 },
    ),
    ("第五条第一項から次項まで", FindLinkText::NextParagraph),
  ] {
    let inyo_lst = Vec::new();
    let finded_list = find_link_text(text, &inyo_lst).unwrap();
    let result = find_all_joukou_list(text, &finded_list, &inyo_lst).unwrap();
    assert_eq!(result.len(), 1, "text: {text}");
    assert_eq!(result[0].len(), 1, "text: {text}");
    match &result[0][0] {
      FindPattern::Range { start, end } => {
        assert_eq!(
          start.find_law_link,
          FindLinkText::JouKou {
            part: None,
            chapter: None,
            section: None,
            subsection: None,
            division: None,
            article: Some(Number {
              base_number: 5,
              eda_numbers: Vec::new(),
            }),
            paragraph: if text.contains("第一項") {
              Some(1)
            } else {
              None
            },
            husoku: false,
          },
          "text: {text}"
        );
        assert_eq!(end.find_law_link, expect_end, "text: {text}");
      }
      other => panic!("unexpected find pattern: {:?} (text: {text})", other),
    }
  }
}

#[test]
fn check_find_all_joukou_list_numeric_range_not_broken() {
  // 相対参照の終端対応を追加しても，従来通りの数値範囲（第五条から第七条まで）が
  // 壊れていないことを確認する
  let text = "第五条から第七条まで";
  let inyo_lst = Vec::new();
  let finded_list = find_link_text(text, &inyo_lst).unwrap();
  let result = find_all_joukou_list(text, &finded_list, &inyo_lst).unwrap();
  assert_eq!(result.len(), 1);
  assert_eq!(result[0].len(), 1);
  match &result[0][0] {
    FindPattern::Range { start, end } => {
      assert_eq!(
        start.find_law_link,
        FindLinkText::JouKou {
          part: None,
          chapter: None,
          section: None,
          subsection: None,
          division: None,
          article: Some(Number {
            base_number: 5,
            eda_numbers: Vec::new(),
          }),
          paragraph: None,
          husoku: false,
        }
      );
      assert_eq!(
        end.find_law_link,
        FindLinkText::JouKou {
          part: None,
          chapter: None,
          section: None,
          subsection: None,
          division: None,
          article: Some(Number {
            base_number: 7,
            eda_numbers: Vec::new(),
          }),
          paragraph: None,
          husoku: false,
        }
      );
    }
    other => panic!("unexpected find pattern: {:?}", other),
  }
}

#[test]
fn check_range_end_previous_article_expands_correctly() {
  // 「第五条から前条まで」の展開が，fromから見た「前条」を正しく終端として
  // 中間の条文（5〜9条）まで展開できることを確認する（実際にバグが起きていた箇所）
  let base_law = Law::new(
    Date::new_ad(2024, 1, 1),
    Some(String::from("テスト法")),
    String::from("test_law"),
    String::from("テスト法律第一号"),
    LawType::Act,
  );
  let mut from_article_list = Vec::new();
  for n in 1..=10 {
    from_article_list.push(Law {
      article_number: Some(Number {
        base_number: n,
        eda_numbers: Vec::new(),
      }),
      paragraph_number: Some(1),
      ..base_law.clone()
    });
  }
  let from = Law {
    article_number: Some(Number {
      base_number: 10,
      eda_numbers: Vec::new(),
    }),
    paragraph_number: Some(1),
    ..base_law.clone()
  };

  let text = "第五条から前条まで";
  let inyo_lst = Vec::new();
  let finded_list = find_link_text(text, &inyo_lst).unwrap();
  let result = find_all_joukou_list(text, &finded_list, &inyo_lst).unwrap();
  let (start, end) = match &result[0][0] {
    FindPattern::Range { start, end } => (start.as_ref().clone(), end.as_ref().clone()),
    other => panic!("unexpected find pattern: {:?}", other),
  };

  let previous_link = PreviousLink {
    previous_other_law: None,
    previous_other_rei: None,
    previous_other_kisoku: None,
    previous_link: None,
  };
  let start_links = expand_find_link(&start, &previous_link, &from, &from_article_list).unwrap();
  let end_links = expand_find_link(&end, &previous_link, &from, &from_article_list).unwrap();

  let start_law = start_links.first().unwrap().to.clone();
  let end_law = end_links.last().unwrap().to.clone();

  let range = expand_law_range_with_layer(
    &start_law,
    &end_law,
    ArticleLayer::Article,
    &from_article_list,
  );

  let article_numbers = range
    .iter()
    .map(|l| l.article_number.as_ref().unwrap().base_number)
    .collect::<Vec<_>>();
  assert_eq!(article_numbers, vec![5, 6, 7, 8, 9]);
}

#[test]
fn check_find_all_joukou_list_iroha_suffix_disabled_for_old_kana_text() {
  // 旧仮名遣い（文語体）の条文はひらがなが一切出現しないため，
  // イロハ表記かどうかの判定（直後がカタカナでないこと）が機能しない．
  // そのため，ひらがなが一切出現しないテキストではイロハ表記の対象としない
  let text = "第五条第二項イ規定ニ依ル場合ハ其ノ効力ヲ有セズ";
  let result = find_all_joukou_list(text, &[], &[]).unwrap();
  assert_eq!(result.len(), 1);
  assert_eq!(result[0].len(), 1);
  match &result[0][0] {
    FindPattern::Single { find } => {
      assert_eq!(find.match_string, "第五条第二項");
      assert_eq!(
        find.find_law_link,
        FindLinkText::JouKou {
          part: None,
          chapter: None,
          section: None,
          subsection: None,
          division: None,
          article: Some(Number {
            base_number: 5,
            eda_numbers: Vec::new(),
          }),
          paragraph: Some(2),
          husoku: false,
        }
      );
    }
    other => panic!("unexpected find pattern: {:?}", other),
  }
}

#[test]
fn check_find_all_joukou_list_iroha_suffix_enabled_for_modern_text() {
  // ひらがなを含む現代文の条文では，同じ位置関係でもイロハ表記が取れる
  let text = "第五条第二項イに規定する場合は、その効力を有しない。";
  let result = find_all_joukou_list(text, &[], &[]).unwrap();
  assert_eq!(result.len(), 1);
  assert_eq!(result[0].len(), 1);
  match &result[0][0] {
    FindPattern::Single { find } => {
      assert_eq!(find.match_string, "第五条第二項イ");
    }
    other => panic!("unexpected find pattern: {:?}", other),
  }
}

#[test]
fn check_gou_or_gou_iroha_only_pattern() {
  // 号のみ（第◯号）と同様に，号とイロハの組み合わせのみ（第◯号イ など）も
  // 判定対象に含まれる（＝出力から除外される）ことを確認する
  let re = regex::Regex::new(&gou_or_gou_iroha_only_pattern()).unwrap();

  // 号のみ・号とイロハの組み合わせのみは対象
  assert!(re.is_match("第二号"));
  assert!(re.is_match("第二号ロ"));
  assert!(re.is_match("第十三号イ"));

  // 条・項などの情報を伴う場合は対象外（出力される）
  assert!(!re.is_match("第五条第二号ロ"));
  assert!(!re.is_match("第五条第二号"));
  assert!(!re.is_match("第二項第二号ロ"));
  // 号の後にイロハ以外の文字が続く場合も対象外
  assert!(!re.is_match("第二号ロに"));
}

#[test]
fn check_find_joukou_num_citation_part_suffix() {
  // 「第◯条ただし書き」「第◯条ただし書」「第◯条本文」「第◯条前段」「第◯条中段」
  // 「第◯条後段」のように，条項番号の直後に参照範囲を限定する語句が続く場合，
  // マッチ範囲に含める（Numberなどのどの項目にも反映しない点は号・イロハと同じ）
  for (text, expect_match_string) in [
    (
      "第五条ただし書きの規定は、この場合に準用する。",
      "第五条ただし書き",
    ),
    (
      "第五条ただし書の規定は、この場合に準用する。",
      "第五条ただし書",
    ),
    ("第五条本文の規定は、この場合に準用する。", "第五条本文"),
    ("第五条前段の規定は、この場合に準用する。", "第五条前段"),
    ("第五条中段の規定は、この場合に準用する。", "第五条中段"),
    ("第五条後段の規定は、この場合に準用する。", "第五条後段"),
  ] {
    let result = find_all_joukou_list(text, &[], &[]).unwrap();
    assert_eq!(result.len(), 1, "text: {text}");
    assert_eq!(result[0].len(), 1, "text: {text}");
    match &result[0][0] {
      FindPattern::Single { find } => {
        assert_eq!(find.match_string, expect_match_string, "text: {text}");
        assert_eq!(
          find.find_law_link,
          FindLinkText::JouKou {
            part: None,
            chapter: None,
            section: None,
            subsection: None,
            division: None,
            article: Some(Number {
              base_number: 5,
              eda_numbers: Vec::new(),
            }),
            paragraph: None,
            husoku: false,
          },
          "text: {text}"
        );
      }
      other => panic!("unexpected find pattern: {:?} (text: {text})", other),
    }
  }
}

#[test]
fn check_find_joukou_num_citation_part_suffix_with_paragraph_and_husoku() {
  // 項番号と組み合わさる場合や，附則の条項番号でも同様に扱える
  let text = "第五条第二項ただし書の規定は、この場合に準用する。";
  let result = find_all_joukou_list(text, &[], &[]).unwrap();
  match &result[0][0] {
    FindPattern::Single { find } => {
      assert_eq!(find.match_string, "第五条第二項ただし書");
      assert_eq!(
        find.find_law_link,
        FindLinkText::JouKou {
          part: None,
          chapter: None,
          section: None,
          subsection: None,
          division: None,
          article: Some(Number {
            base_number: 5,
            eda_numbers: Vec::new(),
          }),
          paragraph: Some(2),
          husoku: false,
        }
      );
    }
    other => panic!("unexpected find pattern: {:?}", other),
  }

  let text = "附則第五条ただし書の規定は、この場合に準用する。";
  let result = find_all_joukou_list(text, &[], &[]).unwrap();
  match &result[0][0] {
    FindPattern::Single { find } => {
      assert_eq!(find.match_string, "附則第五条ただし書");
      assert_eq!(
        find.find_law_link,
        FindLinkText::JouKou {
          part: None,
          chapter: None,
          section: None,
          subsection: None,
          division: None,
          article: Some(Number {
            base_number: 5,
            eda_numbers: Vec::new(),
          }),
          paragraph: None,
          husoku: true,
        }
      );
    }
    other => panic!("unexpected find pattern: {:?}", other),
  }
}

#[test]
fn check_find_joukou_num_citation_part_suffix_multiple_citations() {
  // 複数の参照が並んでいても，それぞれ正しく語句を含めて分離できる
  let text = "第五条ただし書及び第六条本文の規定は、この場合に準用する。";
  let result = find_all_joukou_list(text, &[], &[]).unwrap();
  assert_eq!(result.len(), 1);
  assert_eq!(result[0].len(), 2);
  let match_strings = result[0]
    .iter()
    .map(|p| match p {
      FindPattern::Single { find } => find.match_string.clone(),
      other => panic!("unexpected find pattern: {:?}", other),
    })
    .collect::<Vec<_>>();
  assert_eq!(match_strings, vec!["第五条ただし書", "第六条本文"]);
}

#[test]
fn check_expand_law_range_with_layer_does_not_cross_husoku_boundary() {
  // 「第八条から第十条まで」に本則の第八〜十条だけでなく，附則の同番号の条文
  // （附則第九条など）まで誤って含んでしまうバグの回帰テスト．
  // 逆に「附則第八条から第十条まで」に本則側の条文を含んでしまわないことも確認する
  let base_law = Law::new(
    Date::new_ad(2024, 1, 1),
    Some(String::from("テスト法")),
    String::from("test_law"),
    String::from("テスト法律第一号"),
    LawType::Act,
  );
  let mut to_article_list = Vec::new();
  for n in 1..=12 {
    // 本則側
    to_article_list.push(Law {
      article_number: Some(Number {
        base_number: n,
        eda_numbers: Vec::new(),
      }),
      paragraph_number: Some(1),
      husoku: false,
      ..base_law.clone()
    });
    // 附則側（同じ条番号が重複してあり得る）
    to_article_list.push(Law {
      article_number: Some(Number {
        base_number: n,
        eda_numbers: Vec::new(),
      }),
      paragraph_number: Some(1),
      husoku: true,
      ..base_law.clone()
    });
  }

  // 本則「第八条から第十条まで」
  let start = Law {
    article_number: Some(Number {
      base_number: 8,
      eda_numbers: Vec::new(),
    }),
    husoku: false,
    ..base_law.clone()
  };
  let end = Law {
    article_number: Some(Number {
      base_number: 10,
      eda_numbers: Vec::new(),
    }),
    husoku: false,
    ..base_law.clone()
  };
  let range = expand_law_range_with_layer(&start, &end, ArticleLayer::Article, &to_article_list);
  assert!(
    range.iter().all(|l| !l.husoku),
    "本則の範囲に附則の条文が混入している: {:?}",
    range
  );
  let article_numbers = range
    .iter()
    .map(|l| l.article_number.as_ref().unwrap().base_number)
    .collect::<Vec<_>>();
  assert_eq!(article_numbers, vec![8, 9, 10]);

  // 附則「第八条から第十条まで」
  let husoku_start = Law {
    article_number: Some(Number {
      base_number: 8,
      eda_numbers: Vec::new(),
    }),
    husoku: true,
    ..base_law.clone()
  };
  let husoku_end = Law {
    article_number: Some(Number {
      base_number: 10,
      eda_numbers: Vec::new(),
    }),
    husoku: true,
    ..base_law.clone()
  };
  let husoku_range = expand_law_range_with_layer(
    &husoku_start,
    &husoku_end,
    ArticleLayer::Article,
    &to_article_list,
  );
  assert!(
    husoku_range.iter().all(|l| l.husoku),
    "附則の範囲に本則の条文が混入している: {:?}",
    husoku_range
  );
  let husoku_article_numbers = husoku_range
    .iter()
    .map(|l| l.article_number.as_ref().unwrap().base_number)
    .collect::<Vec<_>>();
  assert_eq!(husoku_article_numbers, vec![8, 9, 10]);
}

#[test]
fn check_find_joukou_list_jogaikaki_paren_without_number_inside_not_duplicated() {
  // 職業能力開発促進法第九十六条第一項で実際に起きていたバグの回帰テスト．
  // 「第十五条の二第一項及び第二項（障害者職業能力開発校に係る部分を除く。）」のように，
  // 「〜を除く」括弧の直前にある参照（第二項）を括弧内に引き継ぐと，
  // 括弧の中身に条項番号が一切無い場合でも，その参照が二重に登録されてはいけない
  let text = "第十五条の二第一項及び第二項（障害者職業能力開発校に係る部分を除く。）、第十五条の三の規定による";

  let result = find_all_joukou_list(text, &[], &[]).unwrap();

  let match_strings = result
    .iter()
    .flatten()
    .map(|p| match p {
      FindPattern::Single { find } => find.match_string.clone(),
      other => panic!("unexpected find pattern: {:?}", other),
    })
    .collect::<Vec<_>>();
  assert_eq!(
    match_strings,
    vec!["第十五条の二第一項", "第二項", "第十五条の三"]
  );
}

#[test]
fn check_find_all_joukou_list_does_not_panic_on_truncated_text_end() {
  // 「index out of bounds: the len is 632 but the index is 632」のように，
  // テキストの末尾ぎりぎりで各種の判定（第◯条の単位文字，附則，又は・及び等の
  // 接続詞判定）が範囲外アクセスを起こしてpanicしないことを確認する回帰テスト．
  // どのケースも「panicしないこと」を確認するのが目的で，結果の内容自体は問わない
  let texts = [
    // 「第」+ 漢数字の直後で文字列が終わる（実際に報告されたパターン）
    "以上のとおり第五",
    "以上のとおり第五条第一項第五",
    // 「附」「附則」だけで終わる
    "この場合において附",
    "この場合において附則",
    "この場合において附則第",
    // 接続詞の途中で終わる
    "第一条又",
    "第一条ま",
    "第一条マ",
    "第一条及",
    "第一条お",
    "第一条オ",
    "第一条若",
    "第一条も",
    "第一条モ",
    "第一条並",
    "第一条な",
    "第一条ナ",
    // 「から」の直後，「まで」の途中で終わる
    "第一条から第二条ま",
    // イロハ・ただし書き等の判定の境界
    "第一条第二項イ",
    "第一条ただし",
    // 空文字列
    "",
  ];
  for text in texts {
    let inyo_lst = Vec::new();
    let finded_list = find_link_text(text, &inyo_lst).unwrap();
    let result = find_all_joukou_list(text, &finded_list, &inyo_lst);
    assert!(result.is_ok(), "text: {text:?}, error: {result:?}");
  }
}

#[test]
fn check_find_joukou_num_no_unit_at_end_of_text_does_not_panic() {
  // find_joukou_num自体を境界ぎりぎりの位置で直接呼んでも範囲外アクセスにならない
  let text = "第五";
  let text_chars = text.chars().collect::<Vec<_>>();
  let (link, new_pos) = find_joukou_num(&text_chars, 0, None, false, false, false, true).unwrap();
  // 単位が見つからないので何も読み取らない扱いになる
  assert_eq!(new_pos, 0);
  assert_eq!(link.match_string, "");
}

#[test]
fn check_find_all_joukou_list_hiragana_conjunctions() {
  // 「または」「および」「もしくは」「ならびに」も「又は」などと同じく並列として扱う
  for conj in [
    "又は",
    "または",
    "及び",
    "および",
    "若しくは",
    "もしくは",
    "並びに",
    "ならびに",
  ] {
    let text = format!("第一条{conj}第二条の規定を準用する。");
    let result = find_all_joukou_list(&text, &[], &[]).unwrap();
    let match_strings = result
      .iter()
      .flatten()
      .map(|p| match p {
        FindPattern::Single { find } => find.match_string.clone(),
        other => panic!("unexpected find pattern: {:?}", other),
      })
      .collect::<Vec<_>>();
    assert_eq!(result.len(), 1, "conj: {conj}");
    assert_eq!(match_strings, vec!["第一条", "第二条"], "conj: {conj}");
  }
}
