//! What a form is made of, and the answers to it.

use crate::picture::Picture;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type Id = u64;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Kind {
    /// A heading with text, no question.
    Section,
    Short,
    Long,
    Email,
    Number { min: Option<f64>, max: Option<f64> },
    Date,
    /// One of several.
    Choice { options: Vec<String>, other: bool },
    /// Any number of them.
    Many { options: Vec<String>, other: bool },
    /// One of many, in a list that opens.
    List { options: Vec<String> },
    Scale { from: i32, to: i32, low: String, high: String },
    Stars { n: i32 },
    /// Several things, each judged with the same words.
    Grid { rows: Vec<String>, cols: Vec<String> },
    /// Drawn with a finger or the mouse, or a typed name.
    Signature,
    /// Not asked but counted: number questions, each times something, such as a price.
    Sum { of: Vec<(Id, f64)>, unit: String },
}

pub const KINDS: [&str; 14] = ["Short text", "Long text", "One choice", "Several choices", "List", "Number", "Date", "E-mail", "Scale", "Stars", "Grid", "Signature", "Sum", "Section"];

impl Kind {
    pub fn new(name: &str) -> Kind {
        let options = || vec!["Option 1".to_string(), "Option 2".to_string()];
        match name {
            "Long text" => Kind::Long,
            "One choice" => Kind::Choice { options: options(), other: false },
            "Several choices" => Kind::Many { options: options(), other: false },
            "List" => Kind::List { options: options() },
            "Number" => Kind::Number { min: None, max: None },
            "Date" => Kind::Date,
            "E-mail" => Kind::Email,
            "Scale" => Kind::Scale { from: 1, to: 5, low: String::new(), high: String::new() },
            "Stars" => Kind::Stars { n: 5 },
            "Grid" => Kind::Grid { rows: vec!["Row 1".into(), "Row 2".into()], cols: ["Bad", "Fair", "Good"].map(String::from).to_vec() },
            "Signature" => Kind::Signature,
            "Sum" => Kind::Sum { of: vec![], unit: String::new() },
            "Section" => Kind::Section,
            _ => Kind::Short,
        }
    }
    pub fn name(&self) -> &'static str {
        match self {
            Kind::Section => "Section",
            Kind::Short => "Short text",
            Kind::Long => "Long text",
            Kind::Email => "E-mail",
            Kind::Number { .. } => "Number",
            Kind::Date => "Date",
            Kind::Choice { .. } => "One choice",
            Kind::Many { .. } => "Several choices",
            Kind::List { .. } => "List",
            Kind::Scale { .. } => "Scale",
            Kind::Stars { .. } => "Stars",
            Kind::Grid { .. } => "Grid",
            Kind::Signature => "Signature",
            Kind::Sum { .. } => "Sum",
        }
    }
    /// Whether people answer it.
    pub fn asks(&self) -> bool {
        !matches!(self, Kind::Section | Kind::Sum { .. })
    }
    /// Whether it can be part of a sum.
    pub fn counts(&self) -> bool {
        matches!(self, Kind::Number { .. } | Kind::Scale { .. } | Kind::Stars { .. })
    }
    pub fn options(&self) -> Option<&Vec<String>> {
        match self {
            Kind::Choice { options, .. } | Kind::Many { options, .. } | Kind::List { options } => Some(options),
            _ => None,
        }
    }
    pub fn options_mut(&mut self) -> Option<&mut Vec<String>> {
        match self {
            Kind::Choice { options, .. } | Kind::Many { options, .. } | Kind::List { options } => Some(options),
            _ => None,
        }
    }
    /// The same question asked in another way, with its options where both have them.
    pub fn turned(&self, name: &str) -> Kind {
        let mut k = Kind::new(name);
        if let (Some(to), Some(from)) = (k.options_mut(), self.options()) {
            *to = from.clone();
        }
        k
    }
}

/// The answer to one line of a grid, as it is stored.
pub fn cell(row: &str, col: &str) -> String {
    format!("{row}: {col}")
}

/// A signature is drawn on a sheet of this size.
pub const SHEET: (u16, u16) = (300, 100);
/// More is no signature, and would not fit into an e-mail.
pub const MOST_POINTS: usize = 500;
type Lines = Vec<Vec<(u16, u16)>>;
/// A drawn signature as text: `ink:10,20 12,22;40,50 41,52`, where `;` lifts the pen.
pub fn ink_text(lines: &Lines) -> String {
    let line = |l: &Vec<(u16, u16)>| l.iter().map(|(x, y)| format!("{x},{y}")).collect::<Vec<_>>().join(" ");
    if lines.is_empty() { String::new() } else { format!("ink:{}", lines.iter().map(line).collect::<Vec<_>>().join(";")) }
}
/// The lines of a drawn signature. None for a typed name, and for what is not whole.
pub fn ink(t: &str) -> Option<Lines> {
    let point = |p: &str| {
        let (x, y) = p.split_once(',')?;
        let p: (u16, u16) = (x.parse().ok()?, y.parse().ok()?);
        (p.0 <= SHEET.0 && p.1 <= SHEET.1).then_some(p)
    };
    let lines: Lines = t.strip_prefix("ink:")?.split(';').map(|l| l.split(' ').map(point).collect()).collect::<Option<_>>()?;
    (lines.iter().map(Vec::len).sum::<usize>() <= MOST_POINTS).then_some(lines)
}

/// When a question is shown.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    /// An earlier question.
    pub of: Id,
    pub is: Test,
    #[serde(default)]
    pub value: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Test {
    Is,
    Not,
    Answered,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Question {
    pub id: Id,
    pub text: String,
    pub help: String,
    pub required: bool,
    pub kind: Kind,
    pub show: Option<Rule>,
    /// For quizzes: what is right, and what it is worth.
    pub right: Vec<String>,
    pub points: u32,
    /// Shown with the points after a quiz.
    pub why: String,
    /// Everybody sees the options in another order.
    pub shuffle: bool,
    #[serde(skip_serializing_if = "Picture::is_empty")]
    pub picture: Picture,
    /// The name of the option for something else. Empty for the usual one.
    pub other_text: String,
}
impl Default for Question {
    fn default() -> Self {
        Question { id: 0, text: String::new(), help: String::new(), required: false, kind: Kind::Short, show: None, right: vec![], points: 1, why: String::new(), shuffle: false, picture: Picture::default(), other_text: String::new() }
    }
}
impl Question {
    pub fn other_name(&self) -> &str {
        if self.other_text.trim().is_empty() { "Something else" } else { &self.other_text }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Text(String),
    Many(Vec<String>),
}
impl Value {
    pub fn is_empty(&self) -> bool {
        match self {
            Value::Text(t) => t.trim().is_empty(),
            Value::Many(v) => v.iter().all(|t| t.trim().is_empty()),
        }
    }
    pub fn all(&self) -> Vec<&str> {
        match self {
            Value::Text(t) => vec![t.as_str()],
            Value::Many(v) => v.iter().map(String::as_str).collect(),
        }
    }
    pub fn show(&self) -> String {
        if let Value::Text(t) = self && t.starts_with("ink:") && ink(t).is_some() {
            return "Signed by hand".into();
        }
        self.all().join(", ")
    }
}
pub type Values = BTreeMap<Id, Value>;

/// One filled-in form.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Answer {
    /// Tells two answers apart, so that none is added twice.
    pub id: String,
    /// Such as 2026-12-25 23:41.
    pub time: String,
    pub values: Values,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Document {
    /// Ties answers to their form.
    pub key: String,
    pub title: String,
    pub about: String,
    pub thanks: String,
    pub quiz: bool,
    /// People see their points after a quiz.
    pub tell: bool,
    /// Each heading starts a new page.
    pub pages: bool,
    /// Where the web page offers to send answers.
    pub mail: String,
    pub questions: Vec<Question>,
    pub answers: Vec<Answer>,
    pub next: Id,
}
impl Default for Document {
    fn default() -> Self {
        Document { key: String::new(), title: String::new(), about: String::new(), thanks: "Thank you for your answers.".into(), quiz: false, tell: true, pages: false, mail: String::new(), questions: vec![], answers: vec![], next: 1 }
    }
}

impl Document {
    pub fn get(&self, id: Id) -> Option<&Question> {
        self.questions.iter().find(|q| q.id == id)
    }
    pub fn at(&self, id: Id) -> Option<usize> {
        self.questions.iter().position(|q| q.id == id)
    }
    /// Adds a question after another one, or at the end.
    pub fn add(&mut self, kind: Kind, after: Option<Id>) -> Id {
        let id = self.next;
        self.next += 1;
        let i = after.and_then(|a| self.at(a)).map_or(self.questions.len(), |i| i + 1);
        self.questions.insert(i, Question { id, kind, ..Default::default() });
        id
    }
    /// Takes a question out, along with the rules that ask for it. Its answers stay until the file is saved without them.
    pub fn remove(&mut self, id: Id) {
        self.questions.retain(|q| q.id != id);
        self.mend();
    }
    /// Rules may only look at questions that come before.
    /// Sums only know questions that are still there.
    pub fn mend(&mut self) {
        let ids: Vec<Id> = self.questions.iter().map(|q| q.id).collect();
        let mut seen = vec![];
        for q in &mut self.questions {
            if q.show.as_ref().is_some_and(|r| !seen.contains(&r.of)) {
                q.show = None;
            }
            if let Kind::Sum { of, .. } = &mut q.kind {
                of.retain(|(id, _)| ids.contains(id));
            }
            if q.kind.asks() {
                seen.push(q.id);
            }
        }
    }
    pub fn shift(&mut self, id: Id, by: isize) {
        let Some(i) = self.at(id) else { return };
        let to = i.saturating_add_signed(by).min(self.questions.len() - 1);
        let q = self.questions.remove(i);
        self.questions.insert(to, q);
        self.mend();
    }
    pub fn duplicate(&mut self, id: Id) -> Option<Id> {
        let i = self.at(id)?;
        let mut q = self.questions[i].clone();
        q.id = self.next;
        self.next += 1;
        let new = q.id;
        self.questions.insert(i + 1, q);
        Some(new)
    }
    /// An answered option keeps its answers when it is renamed.
    pub fn rename_option(&mut self, id: Id, i: usize, to: &str) {
        let Some(q) = self.questions.iter_mut().find(|q| q.id == id) else { return };
        let Some(o) = q.kind.options_mut().and_then(|o| o.get_mut(i)) else { return };
        let old = std::mem::replace(o, to.to_string());
        let twice = q.kind.options().is_some_and(|o| o.contains(&old));
        if old == to || twice || old.is_empty() {
            return;
        }
        q.right.iter_mut().filter(|r| **r == old).for_each(|r| *r = to.into());
        for a in &mut self.answers {
            match a.values.get_mut(&id) {
                Some(Value::Text(t)) if *t == old => *t = to.into(),
                Some(Value::Many(v)) => v.iter_mut().filter(|t| **t == old).for_each(|t| *t = to.into()),
                _ => {}
            }
        }
        for r in self.questions.iter_mut().filter_map(|q| q.show.as_mut()).filter(|r| r.of == id && r.value == old) {
            r.value = to.into();
        }
    }
    /// New lines and columns for a grid. Those that were only renamed keep their answers.
    pub fn set_grid(&mut self, id: Id, rows: Vec<String>, cols: Vec<String>) {
        let Some(q) = self.questions.iter_mut().find(|q| q.id == id) else { return };
        let Kind::Grid { rows: r, cols: c } = &mut q.kind else { return };
        let (old_r, old_c) = (std::mem::replace(r, rows.clone()), std::mem::replace(c, cols.clone()));
        if old_r.len() != rows.len() || old_c.len() != cols.len() {
            return;
        }
        let mut turned = BTreeMap::new();
        for (a, x) in old_r.iter().zip(&rows) {
            for (b, y) in old_c.iter().zip(&cols) {
                turned.insert(cell(a, b), cell(x, y));
            }
        }
        for a in &mut self.answers {
            if let Some(Value::Many(v)) = a.values.get_mut(&id) {
                v.iter_mut().for_each(|t| *t = turned.get(t).unwrap_or(t).clone());
            }
        }
        for r in self.questions.iter_mut().filter_map(|q| q.show.as_mut()).filter(|r| r.of == id) {
            r.value = turned.get(&r.value).unwrap_or(&r.value).clone();
        }
    }
    /// Refuses what would make trouble later. For files that come from outside.
    pub fn check(&mut self) -> Result<(), String> {
        let mut ids: Vec<_> = self.questions.iter().map(|q| q.id).collect();
        ids.sort();
        let n = ids.len();
        ids.dedup();
        if ids.len() != n {
            return Err("The file is damaged: two questions have the same number.".into());
        }
        self.next = self.next.max(ids.last().map_or(1, |i| i.saturating_add(1)));
        for q in &mut self.questions {
            match &mut q.kind {
                Kind::Scale { from, to, .. } => {
                    *from = (*from).clamp(0, 1);
                    *to = (*to).clamp(*from + 1, 10);
                }
                Kind::Stars { n } => *n = (*n).clamp(2, 10),
                _ => {}
            }
        }
        self.mend();
        Ok(())
    }
}
