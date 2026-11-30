# jp_legislation_ref

e-Gov法令XMLから，法令の条文中に書かれた他の法令・同じ法令の条項への参照（引用）を抽出するツールです．

例えば次の条文からは，

> 前条の規定は、別法第三条第二項及び同法第五条の場合について準用する。

次の3つの参照を取り出します．

| 本文中の文字列 | 参照先 |
| --- | --- |
| 前条 | この法令の第一条 |
| 別法第三条第二項 | 別法の第三条第二項 |
| 第五条（「同法第五条」の番号部分） | 別法の第五条 |

このソフトウェアはe-Govの一括ダウンロードデータを処理するCLI（`jp-legislation-ref`）と，それを構成するためのライブラリ（`jp_legislation_ref`クレート）からなります．

## 対応している表現

- 法令名・法令番号（`all_law_list.csv`に載っている名前）．「森林法（昭和二十六年法律第二百四十九号）」のような法令名と法令番号の組は1つにまとめる
- 略称の定義（「以下「法」という。」）と，その略称による参照
- 条項番号：「第◯編」「第◯章」「第◯節」「第◯款」「第◯目」「第◯条」「第◯項」「第◯号」，枝番号（「第三条の二」「第三条ノ二」），附則（「附則第◯条」）
- 相対参照：「同法」「同令」「同規則」「同条」「同項」「この法律」「この条」など，「前条」「前◯条」「前各条」「前項」「前各項」「次条」「次項」など，「前文」
- 並列（「、」「及び」「又は」「若しくは」「並びに」と，そのひらがな表記「および」「または」「もしくは」「ならびに」）と範囲（「から〜まで」「乃至」）．範囲は個々の条項に展開する
- 「第◯条ただし書」「本文」「前段」「中段」「後段」，号のイロハ表記（「第◯号イ」）はマッチ範囲に含める
- 引用の鉤括弧（「」）の中は対象外．除外の括弧書き（「第五条（第二項を除く）」）の「第二項」は第五条第二項として扱う

一方で，次のものは出力しません．

- 号・イロハのみの参照（「第二号」「第二号イ」）．参照先を表す型（`Law`）に号の番号を持つ欄が無いため
- 「〜の規定に基づき」などによる参照の種類の判別（`link_type`は常に`"Cites"`）

## 必要なもの

- Rust 1.88 以降（edition 2024 と let chains を使っています）．[インストールページ](https://rust-lang.org/ja/tools/install/)からインストールすれば要件を満たすことができます．
  - docs/python_prting.mdには，このソフトウェアをPythonに書き換える際に参考にできる情報を書きました．AIなどに読み込ませて作業させることで容易に書き換えることができると思います．
- [e-Gov法令検索の「法令データ一括ダウンロード」](https://laws.e-gov.go.jp/bulkdownload/)で取得したデータ（下記の構成のフォルダ）

```text
{e-Govフォルダ}/
  all_law_list.csv
  {法令ID}_{施行日YYYYMMDD}_{改正法令ID}/
    {法令ID}_{施行日YYYYMMDD}_{改正法令ID}.xml
```

## 使い方（CLI）


### 試しに使う場合

`git clone`などでソースコードを手元に置いた上で，試しに動かす場合です．

```sh
# すべての法令を解析する
cargo run --release -- -e path/to/egov -o path/to/output -j 8

# 一部の法令だけを解析する（参照先としては全法令を読み込む）
# 民法に含まれる参照を探す例

## 引数で明示的に法令IDを与える例（この例では民法と刑法）
cargo run --release -- -e path/to/egov -o path/to/output \
  --targets 129AC0000000089_20260624_508AC0000000045,140AC0000000045_20260521_507AC0000000039

## ファイルを通じて法令IDを与える例
cargo run --release -- -e path/to/egov -o path/to/output --target-file targets.txt
```

### インストールして使う場合

`git clone`などでソースコードを手元に置いた上でインストールする方法です．


```sh
# インストール
cd jp_legislation_ref
cargo install --path .

# 8並列で全てを処理する例
jp-legislation-ref -e path/to/egov -o path/to/output -j 8
```

### 引数

| オプション | 内容 |
| --- | --- |
| `-e`, `--egov-folder` | e-Govの一括ダウンロードデータのフォルダ |
| `-o`, `--output-folder` | 出力先のフォルダ．解析対象ごとに`{フォルダ名}.jsonl`を作る |
| `-j`, `--jobs` | 並列数（既定値 2） |
| `-t`, `--targets` | 解析対象のフォルダ名（カンマ区切り）．省略するとすべて |
| `-f`, `--target-file` | 解析対象のフォルダ名を空白・改行区切りで書いたファイル |
| `-v` / `-q` | ログを詳しく / 少なくする（ログはJSON形式で標準エラー出力に出る） |

参照先として全法令を読み込むため，一部の法令だけを解析する場合でも読み込みに十数秒かかります．
参考：2025年7月のデータ（約1万件）を8並列で全件処理すると，Apple Silicon搭載のMacで約3時間，メモリは約2.7GBでした．

## 出力形式

1行に1つの参照をJSONで書きます（JSON Lines）．行は参照元の項の順，同じ項の中では本文中に現れた順です．

```json
{
  "to":   { "date": {"year": 2019, "month": 5, "day": 1}, "name": "別法", "law_id": "501AC0000000002",
            "law_id_text": "令和元年法律第二号", "patch_id": "000000000000000", "law_type": "Act",
            "part_number": null, "chapter_number": null, "section_number": null,
            "subsection_number": null, "division_number": null,
            "article_number": {"base_number": 3, "eda_numbers": []}, "paragraph_number": 2,
            "paragraph_text": "三の二。", "preamble": false, "husoku": false },
  "from": { "...": "参照元の項（toと同じ形式）" },
  "position": {"start": 7, "end": 14},
  "link_type": "Cites"
}
```

| キー | 内容 |
| --- | --- |
| `to` | 参照先．番号の欄がすべて`null`なら法令全体を指す |
| `from` | 参照元の項．`from.paragraph_text`がその項の本文 |
| `position` | `from.paragraph_text`の中で参照が書かれている位置．**文字（コードポイント）単位で，`start`・`end`の両端を含む**．Pythonなら`text[start:end + 1]`で取り出せる |
| `link_type` | 常に`"Cites"` |

`to`・`from`（`Law`）の各欄:

| キー | 内容 |
| --- | --- |
| `date` | 法令のバージョンの日付（フォルダ名の日付） |
| `name` | 法令名（`all_law_list.csv`から取ったもの．別名で参照された場合はその名前） |
| `law_id` / `law_id_text` | 法令ID / 法令番号 |
| `patch_id` | 改正法令ID（フォルダ名の末尾） |
| `law_type` | `Constitution` `Act` `CabinetOrder` `ImperialOrder` `MinisterialOrdinance` `Rule` `Misc` のいずれか |
| `part_number` 〜 `article_number` | 編・章・節・款・目・条の番号．`{"base_number": 3, "eda_numbers": [2]}`が「第三条の二」 |
| `paragraph_number` | 項の番号 |
| `paragraph_text` | 項の本文（参照先が項の場合は参照先の本文が入ることもある） |
| `preamble` / `husoku` | 前文かどうか / 附則かどうか |

条を指すときは編・章などの番号は埋まっていないことがあります（条番号は法令全体で一意なため）．

### 法令のバージョンについて

e-Govのデータには，同じ法令の複数の版（施行日の異なるフォルダ，未施行の版を含む）が入っています．

- 解析対象（`from`）としては，すべての版をそれぞれ解析します
- 本文中の法令名による参照（`to`）は，`all_law_list.csv`の`未施行`列が空の版のうち**最新のもの**を指します
  （`egov::sort_for_registration`）．同じ法令の中の参照（「前条」「第三条」など）は，参照元と同じ版を指します

## ライブラリとしての使い方

```rust
use jp_legislation_ref::egov::{LawCorpus, egov_xml_parse, parse_all_law_list};
use jp_legislation_ref::{Date, parse_ref};

let names = parse_all_law_list(&std::fs::read_to_string("egov/all_law_list.csv")?);
let mut corpus = LawCorpus::new();
// 参照先になりうる法令をすべて登録する
let (info, contents) = egov_xml_parse(&xml_bytes, Date::new_ad(2025, 4, 1),
  "129AC0000000089".into(), "506AC0000000033".into())?;
corpus.insert(&names["129AC0000000089"], info, contents);
// ...

let target = &corpus.target_map["129AC0000000089_20250401_506AC0000000033"];
let links = parse_ref(target, &corpus.law_map, &corpus.target_map);
```

## ソースコードの構成

| ファイル | 内容 |
| --- | --- |
| `src/main.rs` | CLI．フォルダの読み込みと並列処理（tokio）．非同期処理はここだけ |
| `src/lib.rs` | ライブラリにするためのファイル．モジュールのimportとpublishの制御を行なっている． |
| `src/egov.rs` | e-GovのXML・`all_law_list.csv`の読み込み． |
| `src/parse_ref.rs` | 参照抽出の入口（`parse_ref`）と出力の型（`LawLink`） |
| `src/law_name.rs` | 法令名・法令番号・略称の検索 |
| `src/link_text.rs` | 「同法」「前条」「この項」などの相対参照の語の検索 |
| `src/joukou.rs` | 「第◯条第◯項」などの条項番号の読み取り（並列・範囲・括弧書き） |
| `src/expand.rs` | 見つかった参照を参照先の`Law`に解決する |
| `src/relative.rs` | 「前条」「次章」などの相対位置の解決 |
| `src/context.rs` | 括弧の深さごとに文脈を保持するスタック |
| `src/law.rs` / `src/number.rs` / `src/date.rs` / `src/position.rs` | データ型 |
| `src/text_util.rs` | 文字列処理の補助関数・定数 |
| `src/tests/` | テスト（`cargo test`）．`src/tests/data/`はテスト用の小さな法令XML |

処理の詳細は [docs/algorithm.md](docs/algorithm.md)，Pythonへの移植の手引きは [docs/python_porting.md](docs/python_porting.md) にあります．


## テスト

テストは`src/tests/`にまとめてあります．

```sh
cargo test
```

を行うことで，変更を確認できます．細かい仕様のコーナーケースを確認するときにも役立つかもしれません．


## LICENSE

(C) Naoki Kitano and Toshiyuki Amagasa

[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)
