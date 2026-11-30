use crate::tests::prelude::*;

#[test]
fn check_law_sort() {
  let l = Law::new(
    Date::new_ad(2000, 1, 1),
    Some(String::from("dummy")),
    String::from("dummy"),
    String::from("dummy"),
    LawType::Act,
  );
  let mut v = vec![
    Law {
      article_number: Some(Number {
        base_number: 1,
        eda_numbers: Vec::new(),
      }),
      ..l.clone()
    },
    l.clone(),
    Law {
      article_number: Some(Number {
        base_number: 1,
        eda_numbers: vec![2, 2],
      }),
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
        base_number: 1,
        eda_numbers: vec![2, 2],
      }),
      paragraph_number: Some(2),
      ..l.clone()
    },
    Law {
      article_number: Some(Number {
        base_number: 1,
        eda_numbers: vec![1],
      }),
      ..l.clone()
    },
    Law {
      article_number: Some(Number {
        base_number: 2,
        eda_numbers: Vec::new(),
      }),
      ..l.clone()
    },
    Law {
      article_number: Some(Number {
        base_number: 1,
        eda_numbers: vec![2, 1],
      }),
      ..l.clone()
    },
    Law {
      article_number: Some(Number {
        base_number: 1,
        eda_numbers: vec![2],
      }),
      ..l.clone()
    },
  ];
  v.sort();

  assert_eq!(
    v,
    vec![
      l.clone(),
      Law {
        article_number: Some(Number {
          base_number: 1,
          eda_numbers: Vec::new()
        }),
        ..l.clone()
      },
      Law {
        article_number: Some(Number {
          base_number: 1,
          eda_numbers: vec![1]
        }),
        ..l.clone()
      },
      Law {
        article_number: Some(Number {
          base_number: 1,
          eda_numbers: vec![2]
        }),
        ..l.clone()
      },
      Law {
        article_number: Some(Number {
          base_number: 1,
          eda_numbers: vec![2, 1]
        }),
        ..l.clone()
      },
      Law {
        article_number: Some(Number {
          base_number: 1,
          eda_numbers: vec![2, 2]
        }),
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
          base_number: 1,
          eda_numbers: vec![2, 2],
        }),
        paragraph_number: Some(2),
        ..l.clone()
      },
      Law {
        article_number: Some(Number {
          base_number: 2,
          eda_numbers: Vec::new()
        }),
        ..l.clone()
      },
    ]
  )
}
