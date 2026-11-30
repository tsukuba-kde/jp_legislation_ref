use crate::tests::prelude::*;
use std::collections::HashMap;

mod find_num;
mod previous_or_next;

#[test]
fn check_abb_linking() {
  let f = AbbDef {
    position: Position { start: 20, end: 27 },
    text: String::from("abb"),
  };
  let lst = vec![
    FindLaw {
      position: Position { start: 5, end: 7 },
      match_string: String::from("test1"),
      find_law: Law::new(
        Date::new_ad(2025, 11, 26),
        None,
        String::from("test1"),
        String::new(),
        LawType::Act,
      ),
    },
    FindLaw {
      position: Position { start: 8, end: 10 },
      match_string: String::from("test2"),
      find_law: Law::new(
        Date::new_ad(2025, 11, 26),
        None,
        String::from("test2"),
        String::new(),
        LawType::Act,
      ),
    },
    FindLaw {
      position: Position { start: 29, end: 31 },
      match_string: String::from("test3"),
      find_law: Law::new(
        Date::new_ad(2025, 11, 26),
        None,
        String::from("test3"),
        String::new(),
        LawType::Act,
      ),
    },
  ];
  let result = f.linking_full_name(&lst);
  assert!(result.is_some());
  assert_eq!(
    result.clone().unwrap(),
    FindLaw {
      position: Position { start: 20, end: 27 },
      match_string: String::from("abb"),
      find_law: Law::new(
        Date::new_ad(2025, 11, 26),
        None,
        String::from("test2"),
        String::new(),
        LawType::Act,
      ),
    }
  );
  assert_eq!(result.unwrap().match_string, String::from("abb"));
}

#[test]
fn check_find_previous_link() {
  let from = Law {
    article_number: Some(Number {
      base_number: 2,
      eda_numbers: Vec::new(),
    }),
    paragraph_number: Some(1),
    ..Law::new(
      Date::new_ad(2023, 4, 1),
      Some(String::from("船員職業安定法施行規則")),
      String::from("323M40000800032"),
      String::from("昭和二十三年運輸省令第三十二号"),
      LawType::MinisterialOrdinance,
    )
  };

  let to1 = Law {
    article_number: Some(Number {
      base_number: 5,
      eda_numbers: Vec::new(),
    }),
    paragraph_number: Some(1),
    ..Law::new(
      Date::new_ad(2025, 10, 1),
      Some(String::from("船員職業安定法施行規則")),
      String::from("323M40000800032"),
      String::from("昭和二十三年運輸省令第三十二号"),
      LawType::MinisterialOrdinance,
    )
  };
  let to2 = Law {
    article_number: Some(Number {
      base_number: 10,
      eda_numbers: Vec::new(),
    }),
    paragraph_number: Some(1),
    ..Law::new(
      Date::new_ad(2025, 10, 1),
      Some(String::from("船員職業安定法施行規則")),
      String::from("323M40000800032"),
      String::from("昭和二十三年運輸省令第三十二号"),
      LawType::MinisterialOrdinance,
    )
  };
  let to3 = Law {
    article_number: Some(Number {
      base_number: 15,
      eda_numbers: Vec::new(),
    }),
    paragraph_number: Some(1),
    ..Law::new(
      Date::new_ad(2025, 10, 1),
      Some(String::from("船員職業安定法施行規則")),
      String::from("323M40000800032"),
      String::from("昭和二十三年運輸省令第三十二号"),
      LawType::MinisterialOrdinance,
    )
  };
  let to4 = Law {
    article_number: Some(Number {
      base_number: 20,
      eda_numbers: Vec::new(),
    }),
    paragraph_number: Some(1),
    ..Law::new(
      Date::new_ad(2025, 10, 1),
      Some(String::from("船員職業安定法施行規則")),
      String::from("323M40000800032"),
      String::from("昭和二十三年運輸省令第三十二号"),
      LawType::MinisterialOrdinance,
    )
  };

  // 別法令への参照（同法・同令・同規則 の対象となりうる）
  let to_act = Law::new(
    Date::new_ad(2025, 10, 1),
    Some(String::from("船員職業安定法")),
    String::from("323AC0000000130"),
    String::from("昭和二十三年法律第百三十号"),
    LawType::Act,
  );
  let to_rei = Law::new(
    Date::new_ad(2025, 10, 1),
    Some(String::from("船員法施行規則")),
    String::from("322M40000800073"),
    String::from("昭和二十二年運輸省令第七十三号"),
    LawType::MinisterialOrdinance,
  );
  let to_kisoku = Law::new(
    Date::new_ad(2025, 10, 1),
    Some(String::from("船員保険法施行規則")),
    String::from("350M50000040049"),
    String::from("昭和二十五年厚生省令第四十九号"),
    LawType::Rule,
  );

  let mut l = Vec::new();

  // リストが空のとき，すべて None
  assert_eq!(
    find_previous_link(
      &l,
      Position {
        start: 101,
        end: 105
      },
      &from,
    ),
    PreviousLink {
      previous_other_law: None,
      previous_other_rei: None,
      previous_other_kisoku: None,
      previous_link: None,
    }
  );

  // 同一法令への参照が 1 件：previous_link のみセットされる（previous_other_* は同一 law_id のため None）
  l.push(LawLink {
    to: to1.clone(),
    from: from.clone(),
    position: Position { start: 5, end: 10 },
    link_type: LawLinkType::Cites,
  });

  assert_eq!(
    find_previous_link(
      &l,
      Position {
        start: 101,
        end: 105
      },
      &from,
    ),
    PreviousLink {
      previous_other_law: None,
      previous_other_rei: None,
      previous_other_kisoku: None,
      previous_link: Some(LawLink {
        to: to1.clone(),
        from: from.clone(),
        position: Position { start: 5, end: 10 },
        link_type: LawLinkType::Cites,
      }),
    }
  );

  // 同一法令への参照が複数件：最も後ろのものが previous_link になる
  l.push(LawLink {
    to: to2.clone(),
    from: from.clone(),
    position: Position { start: 30, end: 50 },
    link_type: LawLinkType::Cites,
  });
  l.push(LawLink {
    to: to3.clone(),
    from: from.clone(),
    position: Position { start: 15, end: 20 },
    link_type: LawLinkType::Cites,
  });

  assert_eq!(
    find_previous_link(
      &l,
      Position {
        start: 101,
        end: 105
      },
      &from,
    ),
    PreviousLink {
      previous_other_law: None,
      previous_other_rei: None,
      previous_other_kisoku: None,
      previous_link: Some(LawLink {
        to: to2.clone(),
        from: from.clone(),
        position: Position { start: 30, end: 50 },
        link_type: LawLinkType::Cites,
      }),
    }
  );

  // now_pos より後ろの参照は無視される
  l.push(LawLink {
    to: to4.clone(),
    from: from.clone(),
    position: Position {
      start: 150,
      end: 155,
    },
    link_type: LawLinkType::Cites,
  });

  assert_eq!(
    find_previous_link(
      &l,
      Position {
        start: 101,
        end: 105
      },
      &from,
    ),
    PreviousLink {
      previous_other_law: None,
      previous_other_rei: None,
      previous_other_kisoku: None,
      previous_link: Some(LawLink {
        to: to2.clone(),
        from: from.clone(),
        position: Position { start: 30, end: 50 },
        link_type: LawLinkType::Cites,
      }),
    }
  );

  // 同法（Act, 別 law_id）への参照：previous_other_law がセットされる
  let l_act = vec![LawLink {
    to: to_act.clone(),
    from: from.clone(),
    position: Position { start: 20, end: 30 },
    link_type: LawLinkType::Cites,
  }];
  assert_eq!(
    find_previous_link(
      &l_act,
      Position {
        start: 101,
        end: 105
      },
      &from,
    ),
    PreviousLink {
      previous_other_law: Some(LawLink {
        to: to_act.clone(),
        from: from.clone(),
        position: Position { start: 20, end: 30 },
        link_type: LawLinkType::Cites,
      }),
      previous_other_rei: None,
      previous_other_kisoku: None,
      previous_link: Some(LawLink {
        to: to_act.clone(),
        from: from.clone(),
        position: Position { start: 20, end: 30 },
        link_type: LawLinkType::Cites,
      }),
    }
  );

  // 同令（MinisterialOrdinance, 別 law_id）への参照：previous_other_rei がセットされる
  // 名前が「〜施行規則」なので，同規則としても参照できるよう previous_other_kisoku もセットされる
  let l_rei = vec![LawLink {
    to: to_rei.clone(),
    from: from.clone(),
    position: Position { start: 20, end: 30 },
    link_type: LawLinkType::Cites,
  }];
  assert_eq!(
    find_previous_link(
      &l_rei,
      Position {
        start: 101,
        end: 105
      },
      &from,
    ),
    PreviousLink {
      previous_other_law: None,
      previous_other_rei: Some(LawLink {
        to: to_rei.clone(),
        from: from.clone(),
        position: Position { start: 20, end: 30 },
        link_type: LawLinkType::Cites,
      }),
      previous_other_kisoku: Some(LawLink {
        to: to_rei.clone(),
        from: from.clone(),
        position: Position { start: 20, end: 30 },
        link_type: LawLinkType::Cites,
      }),
      previous_link: Some(LawLink {
        to: to_rei.clone(),
        from: from.clone(),
        position: Position { start: 20, end: 30 },
        link_type: LawLinkType::Cites,
      }),
    }
  );

  // 同規則（Rule, 別 law_id）への参照：previous_other_rei と previous_other_kisoku の両方がセットされる
  let l_kisoku = vec![LawLink {
    to: to_kisoku.clone(),
    from: from.clone(),
    position: Position { start: 20, end: 30 },
    link_type: LawLinkType::Cites,
  }];
  assert_eq!(
    find_previous_link(
      &l_kisoku,
      Position {
        start: 101,
        end: 105
      },
      &from,
    ),
    PreviousLink {
      previous_other_law: None,
      previous_other_rei: Some(LawLink {
        to: to_kisoku.clone(),
        from: from.clone(),
        position: Position { start: 20, end: 30 },
        link_type: LawLinkType::Cites,
      }),
      previous_other_kisoku: Some(LawLink {
        to: to_kisoku.clone(),
        from: from.clone(),
        position: Position { start: 20, end: 30 },
        link_type: LawLinkType::Cites,
      }),
      previous_link: Some(LawLink {
        to: to_kisoku.clone(),
        from: from.clone(),
        position: Position { start: 20, end: 30 },
        link_type: LawLinkType::Cites,
      }),
    }
  );
}

#[test]
fn check_find_law_name() {
  let text = "森林法（明治四十年法律第四十三号）（以下「旧法」という。）第九条又は第六十九条ノ三の規定により編成された施業案及び同法第十条第一項の規定により都道府県知事がした指定であつて森林法（昭和二十六年法律第二百四十九号）（以下「新法」という。）の施行の際現に効力を有するものについては、新法附則第二項の規定にかかわらず、旧法第九条から第十一条ノ二まで、第十三条ノ三、第六十九条ノ三、第六十九条ノ四、第九十四条ノ二、第百三条及び第百三条ノ二の規定は、その施業案又はその指定に係る森林の所在する森林区について第三条第三項の規定により定められた森林区実施計画の期間が開始するまでは、なおその効力を有する。";

  let law1 = Law::new(
    Date::new_ad(1907, 1, 1),
    Some(String::from("森林法")),
    String::from("law1"),
    String::from("明治四十年法律第四十三号"),
    LawType::Act,
  );
  let law2 = Law {
    law_id_text: String::from("昭和二十六年法律第二百四十九号"),
    date: Date::new_ad(1951, 1, 1),
    patch_id: Some(String::from("patch1")),
    ..law1.clone()
  };

  let mut law_map = HashMap::new();
  law_map.insert(String::from("森林法"), law2.clone());
  law_map.insert(String::from("明治四十年法律第四十三号"), law1.clone());
  law_map.insert(String::from("昭和二十六年法律第二百四十九号"), law2.clone());
  let result = find_law_name(text, &law_map, &Vec::new(), &[], &[], &[]);
  assert_eq!(
    result,
    vec![
      FindLaw {
        match_string: String::from("森林法（明治四十年法律第四十三号"),
        position: Position { start: 0, end: 15 },
        find_law: law1.clone(),
      },
      FindLaw {
        match_string: String::from("森林法（昭和二十六年法律第二百四十九号"),
        position: Position {
          start: 86,
          end: 104
        },
        find_law: law2.clone(),
      },
    ]
  )
}

#[test]
fn check_resolve_name_and_number() {
  let s = "陸上交通事業調整法（以下「法」という。）第二条第一項の政令で定める審議会等は、交通政策審議会とする。ただし、法第二条第一項の規定に基づき、国土交通大臣が都市計画法（昭和四十三年法律第百号）第四条第二項に規定する都市計画区域内において調整の区域を決定しようとするときは、当該調整の区域について交通政策審議会及び社会資本整備審議会とする。";
  let mut v = vec![
    FindLaw {
      position: Position { start: 0, end: 25 },
      match_string: String::from("陸上交通事業調整法"),
      find_law: Law::new(
        Date::new_ad(2000, 1, 1),
        Some(String::from("陸上交通事業調整法")),
        String::from("313AC0000000071"),
        String::from("昭和十三年法律第七十一号"),
        LawType::Act,
      ),
    },
    FindLaw {
      position: Position { start: 82, end: 93 },
      match_string: String::from("昭和四十三年法律第百号"),
      find_law: Law::new(
        Date::new_ad(2000, 1, 1),
        Some(String::from("都市計画法")),
        String::from("343AC0000000100"),
        String::from("昭和四十三年法律第百号"),
        LawType::Act,
      ),
    },
    FindLaw {
      position: Position { start: 76, end: 80 },
      match_string: String::from("都市計画法"),
      find_law: Law::new(
        Date::new_ad(2000, 1, 1),
        Some(String::from("都市計画法")),
        String::from("343AC0000000100"),
        String::from("昭和四十三年法律第百号"),
        LawType::Act,
      ),
    },
    FindLaw {
      position: Position { start: 13, end: 14 },
      match_string: String::from("法"),
      find_law: Law::new(
        Date::new_ad(2000, 1, 1),
        Some(String::from("陸上交通事業調整法")),
        String::from("313AC0000000071"),
        String::from("昭和十三年法律第七十一号"),
        LawType::Act,
      ),
    },
  ];
  v.sort_by(|l1, l2| l1.position.cmp(&l2.position));

  let v2 = vec![
    FindLaw {
      position: Position { start: 0, end: 25 },
      match_string: String::from("陸上交通事業調整法"),
      find_law: Law::new(
        Date::new_ad(2000, 1, 1),
        Some(String::from("陸上交通事業調整法")),
        String::from("313AC0000000071"),
        String::from("昭和十三年法律第七十一号"),
        LawType::Act,
      ),
    },
    FindLaw {
      position: Position { start: 13, end: 14 },
      match_string: String::from("法"),
      find_law: Law::new(
        Date::new_ad(2000, 1, 1),
        Some(String::from("陸上交通事業調整法")),
        String::from("313AC0000000071"),
        String::from("昭和十三年法律第七十一号"),
        LawType::Act,
      ),
    },
    FindLaw {
      position: Position { start: 76, end: 93 },
      match_string: String::from("都市計画法（昭和四十三年法律第百号）"),
      find_law: Law::new(
        Date::new_ad(2000, 1, 1),
        Some(String::from("都市計画法")),
        String::from("343AC0000000100"),
        String::from("昭和四十三年法律第百号"),
        LawType::Act,
      ),
    },
  ];
  assert_eq!(resolve_name_and_number(&v, s), v2)
}

#[test]
fn check_resolve_name_and_number2() {
  let s = "情報通信技術を活用した行政の推進等に関する法律（以下「法」という。）第二十四条第一項の規定に基づき内閣総理大臣が保管する金銭（以下「本保管金」という。）の受払い等については、この庁令の規定によるほか、保管金取扱規程（大正十一年大蔵省令第五号）、保管金払込事務等取扱規程（昭和二十六年大蔵省令第三十号）、電子情報処理組織を使用して処理する場合における保管金取扱規程等の特例に関する省令（平成十七年財務省令第五号。以下「特例省令」という。）及び出納官吏事務規程（昭和二十二年大蔵省令第九十五号）の定めるところによる。";
  let mut v = vec![
    FindLaw {
      position: Position {
        start: 192,
        end: 203,
      },
      match_string: String::from("平成十七年財務省令第五号"),
      find_law: Law::new(
        Date::new_ad(2025, 4, 1),
        Some(String::from(
          "電子情報処理組織を使用して処理する場合における保管金取扱規程等の特例に関する省令",
        )),
        String::from("417M60000040005"),
        String::from("平成十七年財務省令第五号"),
        LawType::MinisterialOrdinance,
      ),
    },
    FindLaw {
      position: Position {
        start: 220,
        end: 227,
      },
      match_string: String::from("出納官吏事務規程"),
      find_law: Law::new(
        Date::new_ad(2025, 5, 1),
        Some(String::from("出納官吏事務規程")),
        String::from("322M40000040095"),
        String::from("昭和二十二年大蔵省令第九十五号"),
        LawType::MinisterialOrdinance,
      ),
    },
    FindLaw {
      position: Position {
        start: 151,
        end: 190,
      },
      match_string: String::from(
        "電子情報処理組織を使用して処理する場合における保管金取扱規程等の特例に関する省令",
      ),
      find_law: Law::new(
        Date::new_ad(2025, 4, 1),
        Some(String::from(
          "電子情報処理組織を使用して処理する場合における保管金取扱規程等の特例に関する省令",
        )),
        String::from("417M60000040005"),
        String::from("平成十七年財務省令第五号"),
        LawType::MinisterialOrdinance,
      ),
    },
    FindLaw {
      position: Position {
        start: 229,
        end: 243,
      },
      match_string: String::from("昭和二十二年大蔵省令第九十五号"),
      find_law: Law::new(
        Date::new_ad(2025, 5, 1),
        Some(String::from("出納官吏事務規程")),
        String::from("322M40000040095"),
        String::from("昭和二十二年大蔵省令第九十五号"),
        LawType::MinisterialOrdinance,
      ),
    },
  ];
  v.sort_by(|l1, l2| l1.position.cmp(&l2.position));

  let v2 = vec![
    FindLaw {
      position: Position {
        start: 151,
        end: 203,
      },
      match_string: String::from(
        "電子情報処理組織を使用して処理する場合における保管金取扱規程等の特例に関する省令（平成十七年財務省令第五号",
      ),
      find_law: Law::new(
        Date::new_ad(2025, 4, 1),
        Some(String::from(
          "電子情報処理組織を使用して処理する場合における保管金取扱規程等の特例に関する省令",
        )),
        String::from("417M60000040005"),
        String::from("平成十七年財務省令第五号"),
        LawType::MinisterialOrdinance,
      ),
    },
    FindLaw {
      position: Position {
        start: 220,
        end: 243,
      },
      match_string: String::from("出納官吏事務規程（昭和二十二年大蔵省令第九十五号"),
      find_law: Law::new(
        Date::new_ad(2025, 5, 1),
        Some(String::from("出納官吏事務規程")),
        String::from("322M40000040095"),
        String::from("昭和二十二年大蔵省令第九十五号"),
        LawType::MinisterialOrdinance,
      ),
    },
  ];
  assert_eq!(resolve_name_and_number(&v, s), v2)
}

#[test]
fn check_inyo_range() {
  let text = "同法第八百五十九条第二号中「第五百九十四条第一項（第五百九十八条第二項において準用する場合を含む。）」とあるのは「公認会計士法第三十四条の十四第一項又は第二項」と読み替えるものとする。";
  let v = vec![
    Position { start: 13, end: 50 },
    Position { start: 56, end: 79 },
  ];
  assert_eq!(inyo_range(text), v)
}

#[test]
fn check_find_abb_def() {
  let text = "国家戦略特別区域法施行令（平成二十六年政令第九十九号。以下「令」という。）第十三条第六号の滞在者名簿は、第一号様式によるものとし、その作成の日から三年間保存するものとする。";

  assert_eq!(
    find_abb_def(text, &[]),
    vec![AbbDef {
      text: "令".to_string(),
      position: Position { start: 30, end: 30 }
    }]
  )
}

#[test]
fn check_find_link_text() {
  let text = "前項ノ飾版五箇以上ニ達シタルトキハ五箇毎ニ別種ノ飾版一箇ヲ引替ヘ賜与ス";
  assert_eq!(
    find_link_text(text, &[]).unwrap(),
    vec![FindLink {
      position: Position { start: 0, end: 1 },
      find_law_link: FindLinkText::PreviousParagraph { n: 1 },
      match_string: "前項".to_string()
    }]
  )
}

#[test]
fn check_find_link_text_previous_without_number() {
  // 数の付かない「前編」「前章」「前節」「前款」「前目」は「前一◯」と同じく n = 1 となる
  let cases = [
    ("前編", FindLinkText::PreviousPart { n: 1 }),
    ("前章", FindLinkText::PreviousChapter { n: 1 }),
    ("前節", FindLinkText::PreviousSection { n: 1 }),
    ("前款", FindLinkText::PreviousSubsection { n: 1 }),
    ("前目", FindLinkText::PreviousDivision { n: 1 }),
    ("前二章", FindLinkText::PreviousChapter { n: 2 }),
  ];
  for (text, expected) in cases {
    let len = text.chars().count();
    assert_eq!(
      find_link_text(text, &[]).unwrap(),
      vec![FindLink {
        position: Position {
          start: 0,
          end: len - 1
        },
        find_law_link: expected,
        match_string: text.to_string()
      }],
      "{text}"
    );
  }
}
