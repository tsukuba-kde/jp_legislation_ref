use crate::tests::prelude::*;

#[test]
fn check_previous_or_next() {
  let l = Law::new(
    Date::new_ad(2000, 1, 1),
    Some(String::from("dummy")),
    String::from("dummy"),
    String::from("dummy"),
    LawType::Act,
  );
  let mut list = vec![
    l.clone(),
    Law {
      article_number: Some(Number {
        base_number: 1,
        eda_numbers: Vec::new(),
      }),
      paragraph_number: Some(1),
      ..l.clone()
    },
    Law {
      article_number: Some(Number {
        base_number: 1,
        eda_numbers: vec![1],
      }),
      paragraph_number: Some(1),
      ..l.clone()
    },
    Law {
      article_number: Some(Number {
        base_number: 1,
        eda_numbers: vec![1],
      }),
      paragraph_number: Some(2),
      ..l.clone()
    },
    Law {
      article_number: Some(Number {
        base_number: 1,
        eda_numbers: vec![2],
      }),
      paragraph_number: Some(1),
      ..l.clone()
    },
    Law {
      article_number: Some(Number {
        base_number: 1,
        eda_numbers: vec![2, 1],
      }),
      paragraph_number: Some(1),
      ..l.clone()
    },
    Law {
      article_number: Some(Number {
        base_number: 1,
        eda_numbers: vec![2, 1],
      }),
      paragraph_number: Some(2),
      ..l.clone()
    },
    Law {
      article_number: Some(Number {
        base_number: 1,
        eda_numbers: vec![2, 2],
      }),
      paragraph_number: Some(1),
      ..l.clone()
    },
    Law {
      article_number: Some(Number {
        base_number: 2,
        eda_numbers: Vec::new(),
      }),
      paragraph_number: Some(1),
      ..l.clone()
    },
    Law {
      article_number: Some(Number {
        base_number: 3,
        eda_numbers: Vec::new(),
      }),
      paragraph_number: Some(1),
      ..l.clone()
    },
  ];

  list.sort();

  let from1 = Law {
    article_number: Some(Number {
      base_number: 1,
      eda_numbers: vec![2, 1],
    }),
    paragraph_number: Some(1),
    ..l.clone()
  };

  assert_eq!(
    previous_structure(ArticleLayer::Article, 1, &from1, &list),
    Ok(vec![Law {
      article_number: Some(Number {
        base_number: 1,
        eda_numbers: vec![2],
      }),
      paragraph_number: None,
      ..l.clone()
    }])
  );

  assert_eq!(
    previous_structure(ArticleLayer::Article, 3, &from1, &list),
    Ok(vec![
      Law {
        article_number: Some(Number {
          base_number: 1,
          eda_numbers: Vec::new(),
        }),
        paragraph_number: None,
        ..l.clone()
      },
      Law {
        article_number: Some(Number {
          base_number: 1,
          eda_numbers: vec![1],
        }),
        paragraph_number: None,
        ..l.clone()
      },
      Law {
        article_number: Some(Number {
          base_number: 1,
          eda_numbers: vec![2],
        }),
        paragraph_number: None,
        ..l.clone()
      }
    ])
  );

  assert_eq!(
    next_structure(ArticleLayer::Article, &from1, &list),
    Ok(Law {
      article_number: Some(Number {
        base_number: 1,
        eda_numbers: vec![2, 2],
      }),
      paragraph_number: None,
      ..l.clone()
    })
  );

  assert_eq!(
    next_paragraph(&from1, &list),
    Ok(Law {
      article_number: Some(Number {
        base_number: 1,
        eda_numbers: vec![2, 1],
      }),
      paragraph_number: Some(2),
      ..l.clone()
    })
  );

  assert!(previous_paragraph(1, &from1, &list).is_err());

  let from2 = Law {
    article_number: Some(Number {
      base_number: 1,
      eda_numbers: vec![2, 1],
    }),
    paragraph_number: Some(2),
    ..l.clone()
  };

  assert_eq!(
    previous_paragraph(1, &from2, &list),
    Ok(vec![Law {
      article_number: Some(Number {
        base_number: 1,
        eda_numbers: vec![2, 1],
      }),
      paragraph_number: Some(1),
      ..l.clone()
    }])
  );
}
