# Pythonへの移植の手引き

このクレートは，将来Pythonに移植することを想定して書いてあります．
この文書では，移植のときに対応関係が分かりにくいところと，挙動がずれやすいところをまとめます．

## 方針

- 参照抽出のコア（`src/`のうち`main.rs`と`egov.rs`以外）は，すべて**同期の純粋関数**とデータ型でできています．
  トレイトやジェネリクス，ライフタイムに依存した設計はしていないので，関数を1つずつそのまま書き写せます
- 非同期処理（tokio）は`main.rs`（CLI）だけで使っています．Python版では普通のループか`multiprocessing`で十分です
- XMLの解析（`japanese_law_xml_schema`）は`egov.rs`に閉じ込めてあります．Python版ではこのモジュールだけを，
  法令XMLのパーサ [ja-law-parser](https://pypi.org/project/ja-law-parser/) を使って書き直します（後述の「XMLの読み込み」）
- **Rust版のCLIの出力を正解データとして使えます**．同じe-Govデータに対してPython版の出力（JSON Lines）が一致するかを比べるのが
  一番確実な検証方法です．`src/tests/`のテストもそのままpytestに書き写せる形になっています

## モジュールの対応

| Rust | Python（案） | 内容 |
| --- | --- | --- |
| `date.rs` | `date.py` | `Date` |
| `position.rs` | `position.py` | `Position` |
| `number.rs` | `number.py` | `Number`，漢数字・全角数字の変換 |
| `law.rs` | `law.py` | `LawType`，`ArticleLayer`，`Law` |
| `context.rs` | `context.py` | `Context` |
| `text_util.rs` | `text_util.py` | 定数と補助関数 |
| `law_name.rs` | `law_name.py` | 法令名・略称の検索 |
| `link_text.rs` | `link_text.py` | `FindLinkText`，`FindLink`，相対参照の語の検索 |
| `joukou.rs` | `joukou.py` | `FindPattern`，条項番号の読み取り |
| `relative.rs` | `relative.py` | 「前条」「次章」などの解決 |
| `expand.rs` | `expand.py` | 参照の解決 |
| `parse_ref.rs` | `parse_ref.py` | `LawLink`，`parse_ref` |
| `egov.rs` | `egov.py` | XML・CSVの読み込み．ja-law-parserを使って書き直す |
| `main.rs` | `__main__.py` | CLI |

## 型の対応

| Rust | Python |
| --- | --- |
| `struct` | `@dataclass` |
| `Option<T>` | `T \| None` |
| `Vec<T>` | `list[T]` |
| `HashMap<K, V>` | `dict[K, V]` |
| `Box<T>` | そのまま`T` |
| フィールドを持たない`enum`（`LawType`，`ArticleLayer`） | `enum.Enum`．`ArticleLayer`は大小比較するので`enum.IntEnum`にする |
| フィールドを持つ`enum`（`FindLinkText`，`FindPattern`） | バリアントごとの`@dataclass`（`match`文のクラスパターンで分岐できる） |
| `Result<T, RefError>` | 戻り値`T`と例外`RefError` |
| `Law { paragraph_number: Some(1), ..l.clone() }` | `dataclasses.replace(l, paragraph_number=1)` |
| `tracing::error!` / `trace!` | `logging.error` / `logging.debug` |

`Law`などは値として扱っています（Rustでは`clone`してから書き換えている）．
Pythonで`@dataclass`を使う場合，オブジェクトを直接書き換えると他の場所と共有されてしまうので，
`dataclasses.replace`で新しいオブジェクトを作るか，`frozen=True`にしてください．
特に`find_joukou_num`は受け取った`current`を書き換えて返すので，先に`copy.deepcopy`してください．

## 文字列の位置

- `Position`の`start`・`end`は**文字（Unicodeコードポイント）単位**で，**両端を含みます**．
  Pythonの`str`のインデックスと一致するので，`text[start:end + 1]`で取り出せます
- Rustの`regex`や`str::match_indices`はバイト位置を返すので，`text_util::byte_to_char_index_map`で文字位置に直しています．
  Pythonの`re`や`str.find`は最初から文字位置を返すので，この変換は不要です
- `str::match_indices(name)`は「重ならない出現箇所を左から順に」返します．Pythonでは`re.finditer(re.escape(name), text)`が同じ結果になります
- Rustでは`text_chars[i]`の`i`が範囲外だとpanicしますが，**Pythonでは負のインデックスが末尾からの位置として通ってしまいます**．
  `text_chars[start - 1]`のような箇所は，Rust側で`start > 0`などを確認しているので，Pythonでも同じ確認を省略しないでください

## 正規表現

- 名前付きグループはPythonと同じ`(?P<name>...)`記法で書いてあるので，パターンはそのまま使えます
- 先読み・後読みなど，Rustの`regex`とPythonの`re`で挙動が異なる機能は使っていません．どちらも左側優先（leftmost-first）で選択肢を試すので，`|`の順序の意味も同じです
- パターンは`LazyLock`で一度だけコンパイルしています．Pythonではモジュールの最上位で`re.compile`してください

## 数値の変換

`number::parse_any_num`は，半角数字 → 全角数字 → 漢数字の順に試します．

- Pythonの`int()`は全角数字や空白・`_`も受け付けてしまうので，半角数字の判定は`s.isascii() and s.isdigit()`で行ってください
- 漢数字は`kansuji`クレートで変換しています．出現しうる文字は「一〜九・十・百・千」だけなので，次の関数で同じ結果になります
  （空文字列は**0**になり，連続する数字は最後のものが使われ，単位は大きい順に並んでいないとエラーになります）

```python
_DIGITS = {"一": 1, "二": 2, "三": 3, "四": 4, "五": 5, "六": 6, "七": 7, "八": 8, "九": 9}
_UNITS = {"十": 10, "百": 100, "千": 1000}

def parse_kansuji(s: str) -> int:
    total, cur, last_unit = 0, 0, 10**9
    for c in s:
        if c in _DIGITS:
            cur = _DIGITS[c]          # 「二三」は3になる（kansujiクレートの挙動）
        elif c in _UNITS:
            u = _UNITS[c]
            if u >= last_unit:        # 「十百」「百百」はエラー
                raise RefError("KansujiParseError", s)
            total += (cur or 1) * u   # 「十」は10，「一十」も10
            cur, last_unit = 0, u
        else:
            raise RefError("KansujiParseError", s)
    return total + cur                # 空文字列は0
```

## 順序と比較

Rustの`sort`・`sort_by_key`は安定ソートで，Pythonの`sorted`・`list.sort`も安定ソートです．比較の定義は次のキー関数で再現できます．

```python
def opt_key(x, key=lambda v: v):
    # RustのOptionの順序（None < Some）
    return (0,) if x is None else (1, key(x))

def number_key(n):            # Number: 基本の番号，枝番号の順の辞書式順序
    return (n.base_number, *n.eda_numbers)

def law_key(l):               # Lawの順序: 本則 < 附則，条番号，項番号（編・章などは使わない）
    return (l.husoku, opt_key(l.article_number, number_key), opt_key(l.paragraph_number))

def position_key(p):          # Position: 開始位置
    return p.start
```

- `Law`の等価性（`==`）は「日付・法令ID・法令番号・改正法令ID・種類・附則・条番号・項番号」だけで判定しています（`law.rs`の`PartialEq`）．
  アルゴリズムの中では`Law`同士を`==`で比べていないので，テストで比べるときだけ注意してください
- `Vec::dedup_by(f)`は「**連続する**要素のうち，`f`が真になるものを先頭以外取り除く」処理です．`itertools.groupby`や次のような関数で書けます

```python
def dedup_by(lst, same):
    out = []
    for x in lst:
        if not out or not same(x, out[-1]):
            out.append(x)
    return out
```

- `Law`の階層ごとの比較は2種類あります．範囲の展開で使う`eq_with_layer`・`cmp_with_layer`は**附則かどうかも比較**し
  （本則の第九条と附則の第九条を区別するため），「前条」などの解決（`relative.rs`）で使う`eq_numbers_with_layer`は**番号だけを比較**します．
  `relative.rs`の重複除去（`dedup_by`）では附則かどうかを見ない点も含めて，そのまま写してください
- `find_law_name`では，`law_map`のkeyを**辞書順にソートしてから**検索しています（重複解消の結果が検索順に依存するため）．
  Pythonの`dict`は挿入順を保つので，同じようにソートしてください．Rustの`String`の比較はUTF-8のバイト列の比較で，
  これはPythonの`str`の比較（コードポイント順）と一致します

## エラーの扱い

`parse_ref`はエラーで止まらず，項ごと・参照ごとにエラーを記録して次に進みます．

- `find_link_text`・`find_all_joukou_list`のどこかで漢数字の変換などに失敗すると，**その項のその手順の結果全体**が捨てられます
  （Rustの`?`で関数を抜けるため）．Python版でも関数全体を`try`で囲んで同じ挙動にしてください
- `expand_find_link`で参照先が見つからなかった参照（「同法」の前に法律が無い，など）は，その参照だけを捨てます


## XMLの読み込み（`egov.py`）

`position`は項の本文（`paragraph_text`）の中の文字位置なので，Python版でもRust版と**1文字も違わない**本文を作る必要があります．
XMLの構造（条・項・号など）は [ja-law-parser](https://pypi.org/project/ja-law-parser/) でたどり，
**本文の文字列だけはja-law-parserの`.text`を使わずに作ってください**．以下はその際の注意点です．

### ja-law-parserについて

- e-Govの法令XML（法令標準XMLスキーマ v3）を [pydantic](https://docs.pydantic.dev/) のモデルに変換するライブラリです（MITライセンス，Python 3.9以降，依存は`pydantic` 2系と`pydantic-xml[lxml]`）
- 最新版は0.3.0（2024年1月）です．Python 3.14・pydantic 2.14・pydantic-xml 2.22の組み合わせで，2025年7月のe-Gov一括ダウンロードの全XML（10,425件）を読み込めることを確認しています

```sh
pip install ja-law-parser==0.3.0
```

```python
from lxml import etree
from ja_law_parser.model import Law, SupplProvision

root = etree.fromstring(xml_bytes)
law = Law.from_xml_tree(root)                  # LawParser().parse(path=...) / parse_from(bytes) でもよい
law.law_type                                   # "Act" など（Rust版の LawType と同じ名前の文字列）
law.law_num                                    # "明治二十九年法律第八十九号"
body = law.law_body
article = body.main_provision.parts[0].chapters[0].articles[0]
article.num                                    # "1"．枝番号は "3_2" の形
para = article.paragraphs[0]
para.num                                       # 1（int．後述の注意を参照）
para.paragraph_sentence.sentences              # 段（Sentence）のリスト
para.items                                     # 号（Item）．item.item_sentence.sentences / .columns / .table
para.items[0].subitems                         # 号細分（Subitem1）．subitem1.subitem1_sentence，subitem1.subitems2 …
body.suppl_provisions                          # 附則．s.amend_law_num が None なら制定時の附則
```

### ja-law-parserのモデルで注意すること

- **子要素のリストの順序は文書の順とは限りません**．子要素は種類ごとに別のリストになっており（`MainProvision`の`.parts`・`.chapters`・`.articles`など），
  種類の違う要素どうしの前後関係は失われます．さらに，号の中に表（`TableStruct`）があると**号のリストの順序が入れ替わる**ことがあります
  （実際のデータで，号1〜4が`[2, 3, 4, 1]`の順になる例がありました）．号は本文の行の順序に直結するので，
  号・号細分は`Num`属性の番号順に並べ直してください（法令XMLの号は番号順に並んでいます）．
  条・項の順序は，参照抽出の中で番号順に並べ直すので問題ありません
- 附則のリストも文書の順とは限らないので，「改正附則でない最初の附則」はlxmlの木で`LawBody/SupplProvision`から選び，
  `SupplProvision.from_xml_tree(要素)`でモデルにしてください
- **項の`num`は`int`に変換されます**．`Num="2_2"`（第二項の二）はPythonの`int("2_2") == 22`になり，`Num="3:5"`のような値では読み込み自体が失敗します．
  Rust版は項番号として基本の番号（`"2_2"`なら2）しか使わないので，ja-law-parserに渡す前にlxmlの木で`Paragraph`の`Num`属性を基本の番号だけにしてください
- 編・章・節・款・目・条・号の`num`は`"3_2"`の形の文字列です．削除された条をまとめた`"3:5"`のような値もあり，Rust版は`:`より前だけを使います
- 段（`Sentence`）と表の見出し欄（`TableHeaderColumn`）は，lxmlの要素を`raw_element`として持っています．本文はここから作ります．
  ただしこれは**元の木から切り離されたコピー**なので，`getparent()`で親の要素をたどることはできません
- 前文（制定文，`EnactStatement`）は最初の1つしか持たないので，lxmlの木で`LawBody/EnactStatement`をすべて読んでください

### ja-law-parserの`.text`を使わない理由

Rust版（`japanese_law_xml_schema`）とは文字列の作り方が次の点で異なり，そのまま使うと本文の文字数がずれます．

| 要素 | Rust版（合わせるべき挙動） | ja-law-parserの`.text` |
| --- | --- | --- |
| 上付き文字`Sup`・下付き文字`Sub`（段の中） | `^{…}`・`_{…}`で囲む（中身は最初の文字列だけ） | 囲まずに連結する |
| 算式`ArithFormula` | 直下の文字列・ルビ・上付き/下付きだけを使う | 空文字列 |
| 構造引用`QuoteStruct` | 直下の文字列・ルビ・上付き/下付きだけを使う（中の段などは捨てる） | 中の段の文字列も連結する |
| 傍線`Line` | 中身を捨てる（後ろに続く文字列は残る） | 中身を連結する |
| 空白（半角スペース・タブ・改行）だけの文字列 | 捨てる（全角スペースは残る） | 残す |
| 前文`EnactStatement`が複数あるとき | すべて連結する | 最初の1つだけ |

ルビ（`Ruby`）は，どちらも本文の文字だけを使い読み（`Rt`）は捨てます．
前文と表の見出し欄では，Rust版も上付き/下付きを括弧で囲まずに連結し，傍線の中身を捨てます．

lxmlで要素の文字列を作るときは，`el.text`（最初の文字列）と，各子要素の`child.tail`（子要素の後ろの文字列）を順に連結します．
コメント（`child.tag`が文字列でないもの）は中身を使わず，`tail`だけを使います．

### 本文の組み立て方

Rust版の`text_from_paragraph_list`に合わせて，項の本文を次のように作ります．

1. 項の段（`paragraph_sentence.sentences`）の文字列を連結したものが1行目
2. 続いて，号（`items`）とその下の号細分（`Subitem1`〜`Subitem10`）の文を，出現順に1行ずつ加える．号の文は
   - 欄（`columns`）があれば，すべての欄のすべての段を半角スペースでつなぐ
   - なければ段（`sentences`）を連結する
   - なければ表（`table`）．見出しの行（各行は見出し欄を区切りなしで連結）を半角スペースでつないだものと，
     各行（欄を半角スペースでつないだもの．欄の中は段と，欄（`Column`）の中の段を区切りなしで連結）を，改行でつなぐ
     （見出しが無くても先頭に改行が1つ入ります）
3. 全体を改行（`\n`）でつなぐ

号の中の表項目（`table_structs`）・列記（`lists`）や，項の中の改正規定などは本文に含めません．
なお，Rust版は表欄の直下の文字列も使いますが，ja-law-parserの`TableColumn`は持っていません（2025年7月のデータには出現しません）．

### 目次の項目は作らなくてよい

Rust版の`egov_xml_parse`は，前文・項のほかに目次の各項目（編〜条ごとの`Law`）も返しますが，
参照抽出ではこれらは使われません（`relative.rs`は項番号を持つものだけ，範囲の展開は条番号と項番号の両方を持つものだけを使うため）．
Python版では作らなくてかまいません．

### 附則

附則は，改正附則（`AmendLawNum`属性を持つもの）を除いた最初の1つだけを読み込みます．附則の項には`husoku=True`を付けます．

### 検証方法

Rust版と同じ本文が作れているかは，Rust版の`egov_xml_parse`の結果とPython版の結果を法令ごとに比べて確認できます．
比べるのは，本文を持つもの（前文と項）の「附則かどうか・前文かどうか・編〜項の番号・本文」の組です（並び順は問わない）．
調査の際に試作した実装で2025年7月のデータ（10,425件）を比べたところ，10,368件はそのまま一致しました．
残る57件の差は上記の「号の順序」と「項の`num`」の問題によるもので，対処した後はこの57件も一致しました．
