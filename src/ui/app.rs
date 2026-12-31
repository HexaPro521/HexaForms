//! What the program knows and can do, without drawing it.

use crate::picture::Picture;
use super::dialogs::Dialog;
#[cfg(not(target_arch = "wasm32"))]
use super::recovery::Recovery;
#[cfg(target_arch = "wasm32")]
use super::web::{self, Recovery};
use crate::model::*;
use crate::{io, logic, page, templates};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const TOAST_TIME: f64 = 4.5;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// None follows the system.
    pub dark: Option<bool>,
    pub motion: Option<bool>,
}
impl Default for Settings {
    fn default() -> Self {
        Settings { dark: Some(true), motion: None }
    }
}

/// What waits until unsaved work is saved or given up.
#[derive(Clone, Debug, PartialEq)]
pub enum Next {
    New,
    /// One of the ready-made forms.
    Template(usize),
    /// None asks for a file.
    Open(Option<PathBuf>),
    Quit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Edit,
    Fill,
    Answers,
}

/// A step that can be undone.
#[derive(Clone)]
struct State {
    doc: Document,
    rev: u64,
}

pub const PICTURES: [&str; 6] = ["png", "jpg", "jpeg", "webp", "gif", "bmp"];

pub struct App {
    pub doc: Document,
    pub page: Page,
    pub narrow: bool,
    /// The question that is being edited, and whether it should be scrolled to and typed into.
    pub chosen: Option<Id>,
    pub reveal: bool,
    /// The form as it is being filled in here.
    pub values: Values,
    /// Whether what is wrong is shown yet.
    pub tried: bool,
    /// The page of the form that is being filled in.
    pub at: usize,
    /// Points and text after the form was filled in.
    pub done: Option<Values>,
    /// Answers: one by one instead of all together.
    pub single: Option<usize>,

    prev: Document,
    undo: Vec<State>,
    redo: Vec<State>,
    /// The field or press that made the last change. More changes by it are one step.
    last_key: Option<u64>,
    rev: u64,
    next_rev: u64,
    saved: u64,

    pub path: Option<PathBuf>,
    pub settings: Settings,
    stored: Settings,
    #[cfg(not(target_arch = "wasm32"))]
    settings_file: Option<PathBuf>,
    pub recovery: Option<Recovery>,
    pub dialog: Dialog,
    pub toast: Option<(String, f64)>,
    pub now: f64,
    pub quit: bool,
    /// The browser asks for a file after the frame: these endings.
    pub pick: Option<&'static str>,
    pub graphics: String,
}

/// A name that no other form or answer has.
pub fn unique() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    #[cfg(target_arch = "wasm32")]
    let chance = (js_sys::Math::random() * 1e15) as u64;
    // Seeded by the system for each use.
    #[cfg(not(target_arch = "wasm32"))]
    let chance = std::hash::BuildHasher::hash_one(&std::collections::hash_map::RandomState::new(), 0u8);
    format!("{:x}-{chance:x}-{:x}", (web_time() * 1000.0) as u64, N.fetch_add(1, Ordering::Relaxed))
}
fn fresh(mut d: Document) -> Document {
    d.key = unique();
    d
}

impl App {
    pub fn new(data: Option<PathBuf>) -> App {
        let doc = fresh(Document::default());
        #[allow(unused_mut)]
        let mut app = App {
            prev: doc.clone(),
            doc,
            page: Page::Edit,
            narrow: false,
            chosen: None,
            reveal: false,
            values: Values::new(),
            tried: false,
            at: 0,
            done: None,
            single: None,
            undo: vec![],
            redo: vec![],
            last_key: None,
            rev: 0,
            next_rev: 1,
            saved: 0,
            path: None,
            settings: Settings::default(),
            stored: Settings::default(),
            #[cfg(not(target_arch = "wasm32"))]
            settings_file: None,
            recovery: None,
            dialog: Dialog::None,
            toast: None,
            now: 0.0,
            quit: false,
            pick: None,
            graphics: String::new(),
        };
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(dir) = data {
            let file = dir.join("settings.json");
            app.settings = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
            app.stored = app.settings.clone();
            app.settings_file = Some(file);
            let dir = dir.join("recovery");
            let left = Recovery::orphans(&dir);
            if !left.is_empty() {
                app.dialog = Dialog::Recover(left);
            }
            app.recovery = Recovery::new(&dir);
        }
        #[cfg(target_arch = "wasm32")]
        let _ = data;
        app
    }

    pub fn title(&self) -> String {
        format!("{}{} - HexaForms", if self.dirty() { "● " } else { "" }, self.name())
    }
    pub fn name(&self) -> String {
        self.path.as_ref().and_then(|p| p.file_name()).map_or("Untitled".into(), |n| n.to_string_lossy().to_string())
    }
    pub fn dirty(&self) -> bool {
        self.rev != self.saved
    }
    pub fn animated(&self) -> bool {
        self.settings.motion.unwrap_or(!super::motion::reduced())
    }
    pub fn say(&mut self, t: impl Into<String>) {
        self.toast = Some((super::theme::keys(&t.into()), self.now + TOAST_TIME));
    }
    pub fn error(&mut self, t: impl Into<String>) {
        self.dialog = Dialog::Message(t.into());
    }
    pub fn store_settings(&mut self) {
        if self.settings == self.stored {
            return;
        }
        self.stored = self.settings.clone();
        #[cfg(target_arch = "wasm32")]
        web::save_settings(&serde_json::to_string(&self.settings).unwrap_or_default());
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(f) = &self.settings_file {
            let _ = io::write_atomic(f, &serde_json::to_vec_pretty(&self.settings).unwrap_or_default());
        }
    }

    // Changes ------------------------------------------------------------------

    /// Notices what was changed since the last call. `key` names the field or press that is in progress.
    pub fn commit(&mut self, key: Option<u64>) {
        if self.doc == self.prev {
            return;
        }
        let old = std::mem::replace(&mut self.prev, self.doc.clone());
        if key.is_none() || key != self.last_key {
            self.undo.push(State { doc: old, rev: self.rev });
            if self.undo.len() > 200 {
                self.undo.remove(0);
            }
        }
        self.last_key = key;
        self.redo.clear();
        self.rev = self.next_rev;
        self.next_rev += 1;
        self.forget();
    }
    /// Lets go of what is no longer there.
    fn forget(&mut self) {
        self.chosen = self.chosen.filter(|c| self.doc.get(*c).is_some());
        self.single = self.single.filter(|_| !self.doc.answers.is_empty()).map(|i| i.min(self.doc.answers.len() - 1));
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub fn undo(&mut self, back: bool) {
        self.commit(None);
        let now = State { doc: self.doc.clone(), rev: self.rev };
        let (from, to) = if back { (&mut self.undo, &mut self.redo) } else { (&mut self.redo, &mut self.undo) };
        let Some(s) = from.pop() else { return };
        to.push(now);
        self.prev = s.doc.clone();
        (self.doc, self.rev, self.last_key) = (s.doc, s.rev, None);
        self.forget();
    }
    /// Adds a question behind the chosen one, ready to be written.
    pub fn add(&mut self, kind: &str) {
        self.chosen = Some(self.doc.add(Kind::new(kind), self.chosen));
        self.reveal = true;
        self.page = Page::Edit;
    }

    // Answers ------------------------------------------------------------------

    /// Keeps what was filled in here as an answer. Returns whether everything was in order.
    pub fn send(&mut self) -> bool {
        self.tried = true;
        if !logic::problems(&self.doc, &self.values).is_empty() {
            return false;
        }
        let values = logic::clean(&self.doc, &self.values);
        self.doc.answers.push(Answer { id: unique(), time: now(), values: values.clone() });
        self.start_over();
        self.done = Some(values);
        true
    }
    pub fn start_over(&mut self) {
        (self.values, self.tried, self.done, self.at) = (Values::new(), false, None, 0);
    }
    pub fn collect(&mut self, text: &str) -> bool {
        match logic::collect(&mut self.doc, text) {
            Ok(n) => {
                self.page = Page::Answers;
                self.say(match n {
                    0 => "These answers were already here.".into(),
                    1 => "1 answer added.".to_string(),
                    n => format!("{n} answers added."),
                });
                true
            }
            Err(e) => {
                self.error(e);
                false
            }
        }
    }

    // Files --------------------------------------------------------------------

    /// Asks first if there is unsaved work.
    pub fn guard(&mut self, next: Next) {
        self.commit(None);
        if self.dirty() {
            self.dialog = Dialog::Unsaved(next);
        } else {
            self.go(next);
        }
    }
    pub fn go(&mut self, next: Next) {
        self.dialog = Dialog::None;
        match next {
            Next::New => self.set(fresh(Document::default()), None),
            Next::Template(i) => self.set(fresh(templates::ALL[i].1()), None),
            Next::Open(Some(p)) => self.open(&p),
            Next::Open(None) => self.ask_open(),
            Next::Quit => self.quit = true,
        }
    }
    pub fn set(&mut self, d: Document, path: Option<PathBuf>) {
        self.prev = d.clone();
        (self.doc, self.path) = (d, path);
        (self.undo, self.redo, self.last_key) = (vec![], vec![], None);
        self.rev = self.next_rev;
        self.next_rev += 1;
        self.saved = self.rev;
        (self.chosen, self.single, self.page) = (None, None, Page::Edit);
        self.start_over();
        if let Some(r) = &self.recovery {
            r.clear();
        }
    }
    fn read(p: &Path) -> Result<Vec<u8>, String> {
        #[cfg(target_arch = "wasm32")]
        {
            let _ = p;
            Ok(web::take_file())
        }
        #[cfg(not(target_arch = "wasm32"))]
        std::fs::read(p).map_err(|e| e.to_string())
    }
    pub fn open(&mut self, p: &Path) {
        let bytes = Self::read(p);
        if io::extension(p) != io::EXT {
            // Answers that came back from the web page.
            match bytes.map(|b| String::from_utf8_lossy(&b).to_string()) {
                Ok(t) => drop(self.collect(&t)),
                Err(e) => self.error(e),
            }
            return;
        }
        match bytes.and_then(|b| io::decode(&b)) {
            Ok(d) => self.set(d, Some(p.into())),
            Err(e) => self.error(format!("Cannot open {}.\n{e}", p.file_name().unwrap_or_default().to_string_lossy())),
        }
    }
    /// A file that was dropped or picked.
    pub fn arrive(&mut self, p: &Path, ask: bool) {
        if PICTURES.contains(&io::extension(p).as_str()) {
            return self.add_picture(p);
        }
        // Answers are added to the open form, so nothing is lost.
        if ask && io::extension(p) == io::EXT { self.guard(Next::Open(Some(p.into()))) } else { self.open(p) }
    }
    /// Into the question that is being written.
    pub fn add_picture(&mut self, p: &Path) {
        let Some(id) = self.chosen else { return self.error("Open a question first, then add the picture to it.") };
        #[cfg(target_arch = "wasm32")]
        let bytes: Result<Vec<u8>, String> = Ok(web::take_file());
        #[cfg(not(target_arch = "wasm32"))]
        let bytes = std::fs::read(p).map_err(|e| e.to_string());
        match bytes.and_then(|b| Picture::from_file(&b)) {
            Ok(new) => {
                if let Some(i) = self.doc.at(id) {
                    self.doc.questions[i].picture = new;
                }
            }
            Err(e) => self.error(format!("Cannot add {}.\n{e}", p.file_name().unwrap_or_default().to_string_lossy())),
        }
    }
    pub fn ask_picture(&mut self) {
        #[cfg(target_arch = "wasm32")]
        {
            self.pick = Some(".png,.jpg,.jpeg,.webp,.gif,.bmp");
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(p) = rfd::FileDialog::new().add_filter("Pictures", &PICTURES).pick_file() {
            self.add_picture(&p);
        }
    }
    pub fn ask_open(&mut self) {
        #[cfg(target_arch = "wasm32")]
        {
            self.pick = Some(".hexaforms");
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(p) = rfd::FileDialog::new().add_filter("HexaForms forms", &[io::EXT]).pick_file() {
            self.open(&p);
        }
    }
    /// Asks for files that came back from the web page.
    pub fn ask_answers(&mut self) {
        #[cfg(target_arch = "wasm32")]
        {
            self.pick = Some(".txt,.json,.eml");
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(all) = rfd::FileDialog::new().add_filter("Answers", &["txt", "json", "eml"]).pick_files() {
            let text: Vec<String> = all.iter().filter_map(|p| std::fs::read(p).ok()).map(|b| String::from_utf8_lossy(&b).to_string()).collect();
            self.collect(&text.join("\n"));
        }
    }
    fn stem(&self) -> String {
        let t = self.path.as_ref().and_then(|p| p.file_stem()).map(|n| n.to_string_lossy().to_string());
        let t = t.unwrap_or_else(|| self.doc.title.chars().filter(|c| c.is_alphanumeric() || " -_".contains(*c)).take(60).collect::<String>().trim().to_string());
        if t.is_empty() { "Untitled".into() } else { t }
    }
    /// Writes something that is not the document itself.
    fn export(&mut self, what: &str, name: String, ext: &str, b: &[u8]) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            let _ = (what, ext);
            web::save_file(Path::new(&name), b);
            true
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Some(p) = rfd::FileDialog::new().add_filter(what, &[ext]).set_file_name(name).save_file() else { return false };
            match io::write_atomic(&p, b) {
                Ok(()) => true,
                Err(e) => {
                    self.error(e);
                    false
                }
            }
        }
    }
    /// The form as a web page for others.
    pub fn export_page(&mut self) {
        self.commit(None);
        if self.doc.questions.is_empty() {
            return self.say("Add a question first.");
        }
        let html = page::html(&self.doc);
        if self.export("Web page", format!("{}.html", self.stem()), "html", html.as_bytes()) {
            self.say("Send this page to people. Their answers come back as a file or a message: add them under Answers.");
        }
    }
    pub fn export_table(&mut self) {
        let t = logic::csv(&self.doc);
        if self.export("Table", format!("{} answers.csv", self.stem()), "csv", t.as_bytes()) {
            self.say("The table is saved. HexaGrid opens it.");
        }
    }
    pub fn print(&mut self, ctx: &eframe::egui::Context) {
        let html = page::html(&self.doc);
        #[cfg(target_arch = "wasm32")]
        {
            let _ = ctx;
            web::print(&html);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let p = std::env::temp_dir().join(format!("HexaForms-print-{}.html", std::process::id()));
            // The page asks to be printed as soon as it is open.
            match std::fs::write(&p, html.replacen("draw();\n</script>", "draw();\nPromise.all([...document.images].map((i) => i.decode().catch(() => {}))).then(() => print());\n</script>", 1)) {
                Ok(()) => {
                    let path = p.display().to_string().replace('\\', "/").replace(' ', "%20");
                    ctx.open_url(eframe::egui::OpenUrl::new_tab(format!("file:///{}", path.trim_start_matches('/'))));
                    self.say("The page to print opens in your browser.");
                }
                Err(e) => self.error(format!("Cannot prepare the page for printing: {e}")),
            }
        }
    }
    /// Returns whether the file was written.
    pub fn save(&mut self, elsewhere: bool) -> bool {
        self.commit(None);
        let p = match &self.path {
            Some(p) if !elsewhere => p.clone(),
            _ => {
                let name = self.stem();
                match ask_save(&name) {
                    Some(p) => p,
                    None => return false,
                }
            }
        };
        self.save_to(&p)
    }
    pub fn save_to(&mut self, p: &Path) -> bool {
        let write = |b: Vec<u8>| {
            #[cfg(target_arch = "wasm32")]
            {
                web::save_file(p, &b);
                Ok(())
            }
            #[cfg(not(target_arch = "wasm32"))]
            io::write_atomic(p, &b)
        };
        match io::encode(&self.doc).and_then(write) {
            Ok(()) => {
                self.saved = self.rev;
                self.path = Some(p.into());
                if let Some(r) = &self.recovery {
                    r.clear();
                }
                self.say(format!("Saved {}", self.name()));
                true
            }
            Err(e) => {
                self.error(e);
                false
            }
        }
    }
    pub fn autosave(&mut self) {
        let (rev, now) = (self.rev, self.now);
        if !self.dirty() || !self.recovery.as_ref().is_some_and(|r| r.rev != rev && now - r.at > 30.0) {
            return;
        }
        let Ok(b) = io::encode(&self.doc) else { return };
        if let Some(r) = &mut self.recovery
            && r.store(&b)
        {
            (r.rev, r.at) = (rev, now);
        }
    }
    pub fn recover(&mut self, file: &Path) {
        match Recovery::read(file).and_then(|b| io::decode(&b)) {
            Ok(d) => {
                self.set(d, None);
                // It is not saved anywhere the user knows.
                self.saved = 0;
                Recovery::discard(file);
            }
            Err(e) => self.error(format!("This work cannot be recovered: {e}")),
        }
    }
}

/// Seconds, also in the browser, where the usual clock does not exist.
fn web_time() -> f64 {
    #[cfg(target_arch = "wasm32")]
    return js_sys::Date::now() / 1000.0;
    #[cfg(not(target_arch = "wasm32"))]
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}

/// The time here, such as 2026-12-25 23:41.
pub fn now() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        let d = js_sys::Date::new_0();
        format!("{:04}-{:02}-{:02} {:02}:{:02}", d.get_full_year(), d.get_month() + 1, d.get_date(), d.get_hours(), d.get_minutes())
    }
    #[cfg(not(target_arch = "wasm32"))]
    chrono::Local::now().format("%Y-%m-%d %H:%M").to_string()
}

fn ask_save(name: &str) -> Option<PathBuf> {
    let name = format!("{name}.{}", io::EXT);
    #[cfg(target_arch = "wasm32")]
    return Some(name.into());
    #[cfg(not(target_arch = "wasm32"))]
    {
        let p = rfd::FileDialog::new().add_filter("HexaForms forms", &[io::EXT]).set_file_name(name).save_file()?;
        Some(if io::extension(&p) == io::EXT {
            p
        } else {
            let mut n = p.into_os_string();
            n.push(format!(".{}", io::EXT));
            n.into()
        })
    }
}
