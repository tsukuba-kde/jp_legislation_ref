//! 法令の略称などの情報を文脈として保持できるようにする，
//! カッコの深さに応じて情報を追加したり外したりできるようにしたり，段落が終わるごとにリセットできるようにしたりする．
//!
//! カッコ書きの前後で並列表現の判定が途切れてしまう問題を解消するために，現在の略称の対応情報などを保持できるようにしたかった
//!
//! > 法第六条第一項の主務省令で定める交付等は、中小企業等協同組合法第四十条第十二項第二号（同法第六十九条及び第八十二条の八において準用する場合を含む。）、第六十三条の四第二項第二号、（以下略）
//!
//!

#[derive(Debug, Clone)]
pub struct Context<L>
where
  L: std::fmt::Debug + Clone,
{
  // 現在ターゲットとしている法令情報
  values: Vec<Option<L>>,
  current: Option<L>,
}

impl<L> Default for Context<L>
where
  L: std::fmt::Debug + Clone,
{
  fn default() -> Self {
    Self {
      values: Vec::new(),
      current: None,
    }
  }
}

impl<L> Context<L>
where
  L: std::fmt::Debug + Clone,
{
  pub fn new() -> Self {
    Self::default()
  }

  pub fn increment(&mut self) {
    self.values.push(None);
    self.current = None;
  }

  pub fn decrement(&mut self) {
    self.values.pop();
    self.current = self.values.iter().last().cloned().flatten();
  }

  pub fn set_current(&mut self, current: L) {
    if !self.values.is_empty() {
      self.values.pop();
      self.values.push(Some(current.clone()));
      self.current = Some(current)
    } else {
      self.values.push(Some(current.clone()));
      self.current = Some(current)
    }
  }

  pub fn set_current_none(&mut self) {
    if self.current.is_some() && !self.values.is_empty() {
      self.values.pop();
      self.values.push(None);
      self.current = None
    }
  }

  pub fn get_current(&self) -> Option<L> {
    self.current.clone()
  }

  pub fn map_current<F>(&mut self, f: F)
  where
    F: FnOnce(Option<L>) -> Option<L>,
  {
    if !self.values.is_empty() {
      self.values.pop();
    }
    let current = self.current.clone();
    let c = f(current);
    self.values.push(c.clone());
    self.current = c;
  }
}
