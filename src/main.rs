//! e-Govの一括ダウンロードデータから参照を抽出し，法令ごとにJSON Lines形式で出力するCLI．
//!
//! 非同期処理（tokio）を使っているのはこのファイルだけであり，参照抽出のコア部分はすべて同期の関数である．

use anyhow::{Context as _, Result, bail};
use clap::Parser;
use clap_verbosity_flag::{InfoLevel, Verbosity};
use jp_legislation_ref::egov::{
  LawCorpus, egov_xml_parse, parse_all_law_list, parse_folder_name, parse_not_in_force_folders,
  sort_for_registration,
};
use jp_legislation_ref::law::Law;
use jp_legislation_ref::parse_ref;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::fs;
use tokio::io::AsyncWriteExt;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;
use tokio_stream::StreamExt;
use tokio_stream::wrappers::ReadDirStream;
use tracing::{error, info, trace, warn};

#[derive(Clone, Parser)]
#[clap(author, version, about)]
struct Args {
  /// e-Govの法令データ一括ダウンロードを展開したフォルダのパス（all_law_list.csvを含むもの）
  #[clap(short, long)]
  egov_folder: PathBuf,
  /// 結果を出力するフォルダのパス．解析対象ごとに`{フォルダ名}.jsonl`が作られる
  #[clap(short, long)]
  output_folder: PathBuf,
  /// 並列に処理する数
  #[clap(short, long, default_value_t = 2)]
  jobs: usize,
  /// 解析対象のフォルダ名（`{法令ID}_{日付}_{改正法令ID}`）をカンマ区切りで指定する．
  /// 指定しない場合はすべての法令を解析する（参照先としては常にすべての法令を読み込む）
  #[clap(short, long, value_delimiter = ',')]
  targets: Vec<String>,
  /// 解析対象のフォルダ名を空白・改行区切りで書いたファイル．`--targets`と併用した場合は両方を対象にする
  #[clap(short = 'f', long)]
  target_file: Option<PathBuf>,
  #[command(flatten)]
  verbosity: Verbosity<InfoLevel>,
}

/// フォルダ直下のサブフォルダ名を，名前順で返す
async fn get_all_folder_names(path: &Path) -> Result<Vec<String>> {
  let mut dirs = ReadDirStream::new(fs::read_dir(path).await?);
  let mut v = Vec::new();
  while let Some(dir_entry) = dirs.next().await {
    let dir_entry = dir_entry?;
    if dir_entry.file_type().await?.is_dir()
      && let Some(s) = dir_entry.file_name().to_str()
    {
      v.push(s.to_string())
    }
  }
  v.sort();
  Ok(v)
}

/// 1つの法令フォルダを読み込む
async fn load_law(egov_folder: &Path, folder_name: String) -> Result<(Law, Vec<Law>)> {
  let Some(f) = parse_folder_name(&folder_name) else {
    bail!("invalid folder name: {folder_name}");
  };
  let xml_path = egov_folder
    .join(&folder_name)
    .join(&folder_name)
    .with_extension("xml");
  let xml = fs::read(&xml_path)
    .await
    .with_context(|| format!("failed to read {}", xml_path.display()))?;
  tokio::task::spawn_blocking(move || egov_xml_parse(&xml, f.date, f.law_id, f.patch_id))
    .await?
    .with_context(|| format!("failed to parse {folder_name}"))
}

/// すべての法令を読み込む
async fn load_corpus(
  egov_folder: &Path,
  law_name_list: &HashMap<String, Vec<String>>,
  not_in_force: &HashSet<String>,
  jobs: usize,
) -> Result<LawCorpus> {
  let mut folders = get_all_folder_names(egov_folder).await?;
  // 法令名が「施行済みの版のうち最新のもの」を指すように登録順を決める
  sort_for_registration(&mut folders, not_in_force);
  let semaphore = Arc::new(Semaphore::new(jobs));
  let mut join_set = JoinSet::new();
  for (index, folder_name) in folders.into_iter().enumerate() {
    let law_id = folder_name.split('_').next().unwrap_or_default();
    let Some(names) = law_name_list.get(law_id) else {
      trace!("skip (not in all_law_list.csv): {folder_name}");
      continue;
    };
    let names = names.clone();
    let egov_folder = egov_folder.to_path_buf();
    let semaphore = semaphore.clone();
    join_set.spawn(async move {
      let _permit = semaphore.acquire_owned().await;
      trace!("[START] parse law: {folder_name}");
      let result = load_law(&egov_folder, folder_name.clone()).await;
      trace!("[END] parse law: {folder_name}");
      (index, folder_name, names, result)
    });
  }

  let mut loaded = Vec::new();
  while let Some(res) = join_set.join_next().await {
    let (index, folder_name, names, result) = res?;
    match result {
      Ok((info, contents)) => loaded.push((index, names, info, contents)),
      Err(e) => warn!("skip {folder_name}: {e:#}"),
    }
  }
  // 並列に読み込んだので，決めておいた登録順に並べ直してから登録する
  loaded.sort_by_key(|(index, ..)| *index);
  let mut corpus = LawCorpus::new();
  for (_, names, info, contents) in loaded {
    corpus.insert(&names, info, contents);
  }
  Ok(corpus)
}

/// 解析対象のフォルダ名の一覧を決める
async fn decide_targets(args: &Args, corpus: &LawCorpus) -> Result<Vec<String>> {
  let mut specified = args.targets.iter().cloned().collect::<BTreeSet<_>>();
  if let Some(path) = &args.target_file {
    let text = fs::read_to_string(path)
      .await
      .with_context(|| format!("failed to read {}", path.display()))?;
    specified.extend(text.split_ascii_whitespace().map(|s| s.to_string()));
  }
  if specified.is_empty() {
    let mut all = corpus.target_map.keys().cloned().collect::<Vec<_>>();
    all.sort();
    return Ok(all);
  }
  let mut targets = Vec::new();
  for id in specified {
    if corpus.target_map.contains_key(&id) {
      targets.push(id);
    } else {
      warn!("target not found: {id}");
    }
  }
  Ok(targets)
}

/// 1つの法令から参照を抽出し，JSON Lines形式で書き出す．書き出した参照の数を返す
async fn analyze(corpus: Arc<LawCorpus>, id: String, output_folder: PathBuf) -> Result<usize> {
  trace!("[START] analysis: {id}");
  let id2 = id.clone();
  let (count, jsonl) = tokio::task::spawn_blocking(move || -> Result<(usize, String)> {
    let target = &corpus.target_map[&id2];
    let links = parse_ref(target, &corpus.law_map, &corpus.target_map);
    let mut s = String::new();
    for link in links.iter() {
      s.push_str(&serde_json::to_string(link)?);
      s.push('\n');
    }
    Ok((links.len(), s))
  })
  .await??;
  let output_file_path = output_folder.join(format!("{id}.jsonl"));
  let mut output_file = fs::File::create(&output_file_path)
    .await
    .with_context(|| format!("failed to create {}", output_file_path.display()))?;
  output_file.write_all(jsonl.as_bytes()).await?;
  output_file.flush().await?;
  trace!("[END] analysis: {id}");
  Ok(count)
}

async fn run(args: Args) -> Result<()> {
  tracing_subscriber::fmt()
    .json()
    .with_max_level(args.verbosity)
    .with_writer(std::io::stderr)
    .init();

  info!("start");
  fs::create_dir_all(&args.output_folder).await?;

  let csv_path = args.egov_folder.join("all_law_list.csv");
  let csv_text = fs::read_to_string(&csv_path)
    .await
    .with_context(|| format!("failed to read {}", csv_path.display()))?;
  let law_name_list = parse_all_law_list(&csv_text);
  let not_in_force = parse_not_in_force_folders(&csv_text);

  info!("[START] parse law files");
  let corpus = load_corpus(&args.egov_folder, &law_name_list, &not_in_force, args.jobs).await?;
  info!(
    "[END] parse law files: {} laws, {} names",
    corpus.target_map.len(),
    corpus.law_map.len()
  );

  let targets = decide_targets(&args, &corpus).await?;
  let corpus = Arc::new(corpus);

  info!("[START] analysis: {} targets", targets.len());
  let semaphore = Arc::new(Semaphore::new(args.jobs));
  let mut join_set = JoinSet::new();
  for id in targets {
    let corpus = corpus.clone();
    let output_folder = args.output_folder.clone();
    let semaphore = semaphore.clone();
    join_set.spawn(async move {
      let _permit = semaphore.acquire_owned().await;
      let result = analyze(corpus, id.clone(), output_folder).await;
      (id, result)
    });
  }
  let mut total_links = 0;
  let mut failed = 0;
  while let Some(res) = join_set.join_next().await {
    match res {
      Ok((_, Ok(count))) => total_links += count,
      Ok((id, Err(e))) => {
        failed += 1;
        error!("analysis failed: {id}: {e:#}");
      }
      Err(e) => {
        failed += 1;
        error!("analysis task failed: {e}");
      }
    }
  }
  info!("[END] analysis: {total_links} links, {failed} failed");

  Ok(())
}

fn main() -> Result<()> {
  let args = Args::parse();
  tokio::runtime::Builder::new_multi_thread()
    .worker_threads(args.jobs.max(1))
    .enable_all()
    .build()?
    .block_on(run(args))
}
