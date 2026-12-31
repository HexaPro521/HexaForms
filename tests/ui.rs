//! Uses the real program off-screen: with the mouse and the keys.
//! Pictures are left in target/tmp/shots.

use eframe::egui::{Event, Key, Modifiers, vec2};
use eframe::egui::Role;
use egui_kittest::{Harness, kittest::Queryable};
use hexaforms::model::*;
use hexaforms::ui::{Gui, app::App, app::Next, app::Page, dialogs::Dialog};
use std::path::Path;

type H = Harness<'static, Gui>;

fn start() -> H {
    let mut h = Harness::builder().with_step_dt(1.0 / 60.0).with_size(vec2(1280.0, 800.0)).wgpu().build_eframe(|cc| {
        let mut app = App::new(None);
        app.settings.motion = Some(false);
        Gui::new(cc, app)
    });
    h.run_steps(4);
    h
}
fn shot(h: &mut H, name: &str) {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join("shots");
    std::fs::create_dir_all(&d).unwrap();
    h.render().unwrap().save(d.join(format!("{name}.png"))).unwrap();
}
fn app(h: &mut H) -> &mut App {
    &mut h.state_mut().app
}
fn press(h: &mut H, name: &str) {
    h.get_by_label(name).click();
    h.run_steps(4);
}
fn write(h: &mut H, name: &str, t: &str) {
    h.get_by_role_and_label(Role::TextInput, name).click();
    h.run_steps(4);
    h.event(Event::Text(t.into()));
    h.run_steps(3);
}
fn key(h: &mut H, m: Modifiers, k: Key) {
    h.key_press_modifiers(m, k);
    h.run_steps(3);
}
fn text(t: &str) -> Value {
    Value::Text(t.into())
}

#[test]
fn writes_fills_in_and_adds_up() {
    let mut h = start();
    shot(&mut h, "empty");
    write(&mut h, "Title of the form", "Lunch");
    press(&mut h, "Add One choice");
    // The new question is ready to be written.
    h.event(Event::Text("What would you like?".into()));
    h.run_steps(3);
    assert_eq!(app(&mut h).doc.questions[0].text, "What would you like?");
    press(&mut h, "Option 1");
    key(&mut h, Modifiers::COMMAND, Key::A);
    h.event(Event::Text("Soup".into()));
    h.run_steps(3);
    press(&mut h, "Needs an answer");
    press(&mut h, "Add Stars");
    h.event(Event::Text("How hungry are you?".into()));
    h.run_steps(3);
    press(&mut h, "Only show sometimes");
    shot(&mut h, "edit");
    let d = app(&mut h).doc.clone();
    assert_eq!(d.title, "Lunch");
    assert_eq!(d.questions[1].show, Some(Rule { of: 1, is: Test::Is, value: "Soup".into() }));

    press(&mut h, "Fill in");
    assert!(h.query_by_label("3 of 5 stars").is_none());
    press(&mut h, "Done");
    assert!(app(&mut h).doc.answers.is_empty());
    h.get_by_label("Please answer this question.");
    press(&mut h, "Soup");
    press(&mut h, "3 of 5 stars");
    shot(&mut h, "fill");
    press(&mut h, "Done");
    shot(&mut h, "done");
    assert_eq!(app(&mut h).doc.answers[0].values, Values::from([(1, text("Soup")), (2, text("3"))]));

    press(&mut h, "Answers (1)");
    h.get_by_label("Soup: 1  (100 %)");
    shot(&mut h, "answers");
    press(&mut h, "One by one");
    press(&mut h, "Delete this answer");
    assert!(app(&mut h).doc.answers.is_empty());
    key(&mut h, Modifiers::COMMAND, Key::Z);
    assert_eq!(app(&mut h).doc.answers.len(), 1);
}

#[test]
fn questions_move_and_come_back() {
    let mut h = start();
    app(&mut h).go(Next::Template(0));
    h.run_steps(4);
    let before = app(&mut h).doc.clone();
    press(&mut h, "Edit: How many people?");
    key(&mut h, Modifiers::NONE, Key::Escape);
    press(&mut h, "Edit: How many people?");
    press(&mut h, "Move up");
    assert_eq!(app(&mut h).doc.questions[1].text, "How many people?");
    assert_eq!(app(&mut h).doc.questions[1].show, None);
    press(&mut h, "Duplicate");
    assert_eq!(app(&mut h).doc.questions.len(), 6);
    press(&mut h, "Delete");
    press(&mut h, "Title of the form");
    key(&mut h, Modifiers::NONE, Key::Escape);
    for _ in 0..3 {
        app(&mut h).undo(true);
    }
    assert_eq!(app(&mut h).doc, before);
}

#[test]
fn something_else_can_be_written() {
    let mut h = start();
    h.set_size(vec2(1280.0, 1300.0));
    app(&mut h).go(Next::Template(0));
    app(&mut h).page = Page::Fill;
    h.run_steps(4);
    write(&mut h, "Your name", "Kim");
    press(&mut h, "Yes");
    write(&mut h, "How many people?", "12");
    press(&mut h, "Something else");
    write(&mut h, "What else", "Cake");
    press(&mut h, "Salad");
    press(&mut h, "Done");
    h.get_by_label("At most 10, please.");
    write(&mut h, "How many people?", "");
    key(&mut h, Modifiers::COMMAND, Key::A);
    h.event(Event::Text("2".into()));
    h.run_steps(3);
    press(&mut h, "Done");
    assert_eq!(app(&mut h).doc.answers[0].values[&4], Value::Many(vec!["Salad".into(), "Cake".into()]));
}

#[test]
fn grids_are_written_and_filled_in() {
    let mut h = start();
    press(&mut h, "Add Grid");
    h.event(Event::Text("How was it?".into()));
    h.run_steps(3);
    press(&mut h, "Lines of the grid");
    key(&mut h, Modifiers::COMMAND, Key::A);
    h.event(Event::Text("Food\nMusic".into()));
    h.run_steps(3);
    shot(&mut h, "grid-edit");
    press(&mut h, "Needs an answer");
    press(&mut h, "Fill in");
    press(&mut h, "Food: Good");
    press(&mut h, "Done");
    h.get_by_label("Please answer every line.");
    press(&mut h, "Music: Bad");
    press(&mut h, "Food: Fair");
    shot(&mut h, "grid-fill");
    press(&mut h, "Done");
    assert_eq!(app(&mut h).doc.answers[0].values[&1], Value::Many(vec!["Food: Fair".into(), "Music: Bad".into()]));
    press(&mut h, "Answers (1)");
    shot(&mut h, "grid-answers");
}

#[test]
fn quiz_and_pasted_answers() {
    let mut h = start();
    app(&mut h).go(Next::Template(2));
    h.run_steps(4);
    press(&mut h, "Edit: Which ocean is the largest?");
    shot(&mut h, "quiz");
    let key = app(&mut h).doc.key.clone();
    let t = format!(r#"Hi! {{"hexaforms":"{key}","id":"a","time":"2026-12-25 10:00","values":{{"1":"Pacific","2":["Neptune","Venus"],"3":"6","4":"everest"}}}}"#);
    app(&mut h).dialog = Dialog::Paste(t);
    h.run_steps(4);
    shot(&mut h, "paste");
    press(&mut h, "Add");
    assert_eq!(app(&mut h).page, Page::Answers);
    h.get_by_label("Average 3 of 4  ·  best 3  ·  lowest 3");
    shot(&mut h, "quiz-answers");
}

#[test]
fn files_are_saved_and_opened() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("files");
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("form.hexaforms");
    let mut h = start();
    app(&mut h).go(Next::Template(3));
    app(&mut h).doc.title = "Changed".into();
    h.run_steps(4);
    assert!(app(&mut h).dirty());
    assert!(app(&mut h).save_to(&p));
    assert!(!app(&mut h).dirty());
    let d = app(&mut h).doc.clone();
    app(&mut h).go(Next::New);
    // Answers in a text file go to the open form, which these do not belong to.
    let t = dir.join("answer.txt");
    std::fs::write(&t, format!(r#"{{"hexaforms":"{}","id":"z","time":"","values":{{"2":"Small box"}}}}"#, d.key)).unwrap();
    app(&mut h).arrive(&t, true);
    assert!(matches!(app(&mut h).dialog, Dialog::Message(_)));
    app(&mut h).dialog = Dialog::None;
    app(&mut h).arrive(&p, true);
    assert_eq!(app(&mut h).doc, d);
    app(&mut h).arrive(&t, true);
    assert_eq!(app(&mut h).doc.answers.len(), 1);
}

#[test]
fn phone() {
    let mut h = start();
    h.set_size(vec2(390.0, 800.0));
    app(&mut h).go(Next::Template(1));
    h.run_steps(4);
    shot(&mut h, "phone");
    press(&mut h, "Edit: What was good?");
    shot(&mut h, "phone-edit");
    for n in ["Move up", "Close", "Questions", "Fill in", "Answers (0)", "Add option", "Option 1"] {
        let r = h.get_by_label(n).rect();
        assert!(r.left() >= 0.0 && r.right() <= 390.0, "{n} sticks out: {r}");
    }
    press(&mut h, "Fill in");
    shot(&mut h, "phone-fill");
    press(&mut h, "Answers (0)");
    shot(&mut h, "phone-answers");
    app(&mut h).dialog = Dialog::Help;
    h.run_steps(4);
    shot(&mut h, "phone-help");
}

#[test]
fn a_signature_is_drawn_or_typed() {
    let mut h = start();
    h.set_size(vec2(1280.0, 1300.0));
    app(&mut h).go(Next::Template(4));
    app(&mut h).page = Page::Fill;
    h.run_steps(4);
    let r = h.get_by_label("Signature of a parent: sign here").rect();
    let button = |pos, pressed| Event::PointerButton { pos, button: eframe::egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    for line in [[(0.1, 0.6), (0.2, 0.2), (0.25, 0.7), (0.4, 0.4), (0.5, 0.7)], [(0.6, 0.3), (0.65, 0.6), (0.7, 0.4), (0.8, 0.65), (0.9, 0.4)]] {
        let at = line.map(|(x, y)| r.min + r.size() * vec2(x, y));
        h.event(Event::PointerMoved(at[0]));
        h.event(button(at[0], true));
        h.run_steps(1);
        for p in &at[1..] {
            h.event(Event::PointerMoved(*p));
            h.run_steps(1);
        }
        h.event(button(at[4], false));
        h.run_steps(2);
    }
    shot(&mut h, "signature");
    let ink = |h: &mut H| match app(h).values.get(&6) {
        Some(Value::Text(t)) => t.clone(),
        _ => String::new(),
    };
    let lines = hexaforms::model::ink(&ink(&mut h)).unwrap();
    assert_eq!((lines.len(), lines[0].len(), lines[0][0], lines[1][4]), (2, 5, (30, 60), (270, 40)));
    // A typed name takes its place, and the other way round.
    write(&mut h, "Signature of a parent: your name", "Kim Lee");
    assert_eq!(ink(&mut h), "Kim Lee");
    h.event(Event::PointerMoved(r.center()));
    h.event(button(r.center(), true));
    h.event(button(r.center(), false));
    h.run_steps(3);
    assert_eq!(ink(&mut h), "ink:150,50");
    press(&mut h, "Clear signature");
    assert_eq!(ink(&mut h), "");
    app(&mut h).values.insert(6, text(&hexaforms::model::ink_text(&lines)));
    let values = app(&mut h).values.clone();
    app(&mut h).doc.answers.push(Answer { id: "a".into(), time: "2026-12-31 10:00".into(), values });
    app(&mut h).page = Page::Answers;
    app(&mut h).single = Some(0);
    h.run_steps(3);
    h.get_by_label("Signature");
    shot(&mut h, "signature_answer");
}

/// The pages that are sent to people, to try in a browser: target/tmp/pages.
#[test]
fn pages_are_written() {
    for (name, make) in hexaforms::templates::ALL {
        let mut d = make();
        d.key = format!("key {name}");
        d.mail = "you@example.org".into();
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("pages").join(name.replace(' ', "-"));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("index.html"), hexaforms::page::html(&d)).unwrap();
    }
}

#[test]
fn a_question_gets_a_picture() {
    let mut h = start();
    let d = std::env::temp_dir().join(format!("hexaforms-picture-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let file = d.join("hills.png");
    let i = image::RgbImage::from_fn(1600, 900, |x, y| {
        let hill = 500.0 + 160.0 * (x as f32 / 260.0).sin();
        image::Rgb(if y as f32 > hill { [60, 140, 80] } else { [120 + (y / 8) as u8, 180, 235] })
    });
    i.save(&file).unwrap();
    // Without a question it says what to do.
    app(&mut h).arrive(&file, true);
    h.run_steps(3);
    h.get_by_label_contains("Open a question first");
    press(&mut h, "OK");
    press(&mut h, "Add One choice");
    h.event(Event::Text("What do you see?".into()));
    h.run_steps(3);
    app(&mut h).arrive(&file, true);
    h.run_steps(4);
    shot(&mut h, "picture_edit");
    let p = app(&mut h).doc.questions[0].picture.clone();
    assert!(!p.is_empty());
    // It is saved, copied, and in the page once for each question.
    let saved = hexaforms::io::encode(&app(&mut h).doc).unwrap();
    assert_eq!(hexaforms::io::decode(&saved).unwrap().questions[0].picture, p);
    press(&mut h, "Duplicate");
    assert_eq!(hexaforms::page::html(&app(&mut h).doc).matches("data:image/jpeg;base64,").count(), 2);
    let _ = std::fs::write(Path::new(env!("CARGO_TARGET_TMPDIR")).join("picture.html"), hexaforms::page::html(&app(&mut h).doc));
    press(&mut h, "Remove picture");
    assert!(app(&mut h).doc.questions[1].picture.is_empty() && !app(&mut h).doc.questions[0].picture.is_empty());
    app(&mut h).page = Page::Fill;
    h.set_size(vec2(390.0, 844.0));
    h.run_steps(5);
    let r = h.get_by_label("Picture for: What do you see?").rect();
    assert!(r.left() >= 0.0 && r.right() <= 390.0 && r.width() > 300.0, "{r}");
    shot(&mut h, "picture_phone");
    std::fs::remove_dir_all(&d).unwrap();
}

/// The order form: a sum that is counted, two pages, and a stop where something is missing.
#[test]
fn an_order_has_pages_and_a_sum() {
    let mut h = start();
    app(&mut h).go(Next::Template(3));
    h.run_steps(4);
    press(&mut h, "Edit: Together");
    shot(&mut h, "sum-edit");
    press(&mut h, "Fill in");
    let id = |h: &mut H, t: &str| app(h).doc.questions.iter().find(|q| q.text.starts_with(t)).unwrap().id;
    let (small, large, sum, name) = (id(&mut h, "How many small"), id(&mut h, "How many large"), id(&mut h, "Together"), id(&mut h, "Name"));
    app(&mut h).values.insert(small, text("3"));
    app(&mut h).values.insert(large, text("200"));
    h.run_steps(3);
    press(&mut h, "Next");
    assert_eq!(app(&mut h).at, 0);
    h.get_by_label("At most 100, please.");
    app(&mut h).values.insert(large, text("1"));
    h.run_steps(3);
    h.get_by_label("37.50 €");
    shot(&mut h, "pages-1");
    press(&mut h, "Next");
    h.get_by_label("Page 2 of 2");
    press(&mut h, "Done");
    assert!(app(&mut h).done.is_none());
    shot(&mut h, "pages-2");
    app(&mut h).values.insert(name, text("Ann"));
    press(&mut h, "Back");
    h.get_by_label("37.50 €");
    let (mail, how) = (id(&mut h, "E-mail"), id(&mut h, "How would"));
    app(&mut h).values.insert(mail, text("a@b.org"));
    app(&mut h).values.insert(how, text("I pick it up"));
    press(&mut h, "Next");
    press(&mut h, "Done");
    assert_eq!(app(&mut h).doc.answers[0].values[&sum], text("37.50"));
}
