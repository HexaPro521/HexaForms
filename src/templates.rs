//! Forms to start from.

use crate::model::*;

type Make = fn() -> Document;
pub const ALL: [(&str, Make); 5] = [("Event sign-up", event), ("Feedback", feedback), ("Quiz", quiz), ("Order", order), ("Permission slip", permission)];

fn many(t: &[&str]) -> Vec<String> {
    t.iter().map(|t| t.to_string()).collect()
}
fn ask(d: &mut Document, text: &str, required: bool, kind: Kind) -> Id {
    let id = d.add(kind, None);
    let q = d.questions.last_mut().unwrap();
    (q.text, q.required) = (text.into(), required);
    id
}
fn only_if(d: &mut Document, of: Id, value: &str) {
    d.questions.last_mut().unwrap().show = Some(Rule { of, is: Test::Is, value: value.into() });
}
fn right(d: &mut Document, t: &[&str]) {
    d.questions.last_mut().unwrap().right = many(t);
}

fn event() -> Document {
    let mut d = Document { title: "Summer party".into(), about: "Saturday, 3 pm, in the garden. Please answer by the end of the week.".into(), thanks: "Thank you. We have your answer.".into(), ..Default::default() };
    ask(&mut d, "Your name", true, Kind::Short);
    let come = ask(&mut d, "Are you coming?", true, Kind::Choice { options: many(&["Yes", "No", "Maybe"]), other: false });
    ask(&mut d, "How many people?", true, Kind::Number { min: Some(1.0), max: Some(10.0) });
    only_if(&mut d, come, "Yes");
    ask(&mut d, "What will you bring?", false, Kind::Many { options: many(&["Salad", "Dessert", "Drinks"]), other: true });
    only_if(&mut d, come, "Yes");
    ask(&mut d, "Anything we should know?", false, Kind::Long);
    d
}
fn feedback() -> Document {
    let mut d = Document { title: "How was it?".into(), about: "It takes about a minute.".into(), ..Default::default() };
    ask(&mut d, "How do you like it overall?", true, Kind::Stars { n: 5 });
    ask(&mut d, "How likely are you to recommend us?", false, Kind::Scale { from: 0, to: 10, low: "Not at all".into(), high: "Very".into() });
    ask(&mut d, "What was good?", false, Kind::Many { options: many(&["Service", "Quality", "Price", "Speed"]), other: true });
    ask(&mut d, "How good were these?", false, Kind::Grid { rows: many(&["Food", "Music", "Place"]), cols: many(&["Bad", "Fair", "Good"]) });
    ask(&mut d, "What could be better?", false, Kind::Long);
    let back = ask(&mut d, "May we write to you about it?", false, Kind::Choice { options: many(&["Yes", "No"]), other: false });
    ask(&mut d, "Your e-mail address", true, Kind::Email);
    only_if(&mut d, back, "Yes");
    d
}
fn quiz() -> Document {
    let mut d = Document { title: "Quiz: our planet".into(), about: "Four questions.".into(), thanks: "That was all.".into(), quiz: true, ..Default::default() };
    ask(&mut d, "Which ocean is the largest?", true, Kind::Choice { options: many(&["Atlantic", "Pacific", "Indian Ocean"]), other: false });
    right(&mut d, &["Pacific"]);
    d.questions.last_mut().unwrap().why = "It covers about a third of the Earth.".into();
    ask(&mut d, "Which of these are planets?", true, Kind::Many { options: many(&["Venus", "The Moon", "Neptune"]), other: false });
    right(&mut d, &["Venus", "Neptune"]);
    ask(&mut d, "How many continents are there, counting Antarctica?", true, Kind::Number { min: None, max: None });
    right(&mut d, &["7"]);
    ask(&mut d, "What is the highest mountain above sea level?", true, Kind::Short);
    right(&mut d, &["Mount Everest", "Everest"]);
    d
}
fn permission() -> Document {
    let mut d = Document { title: "Permission slip".into(), about: "Please fill this in and sign it before the trip.".into(), ..Default::default() };
    ask(&mut d, "Name of the child", true, Kind::Short);
    ask(&mut d, "May your child come along?", true, Kind::Choice { options: many(&["Yes", "No"]), other: false });
    ask(&mut d, "Allergies or medicine", false, Kind::Long);
    ask(&mut d, "Phone number for emergencies", true, Kind::Short);
    ask(&mut d, "Date", true, Kind::Date);
    ask(&mut d, "Signature of a parent", true, Kind::Signature);
    d
}
fn order() -> Document {
    let mut d = Document { title: "Order".into(), about: "Tell us what you would like, and we get back to you.".into(), pages: true, ..Default::default() };
    ask(&mut d, "Your order", false, Kind::Section);
    let some = || Kind::Number { min: Some(0.0), max: Some(100.0) };
    let small = ask(&mut d, "How many small boxes? (8.50 each)", false, some());
    let large = ask(&mut d, "How many large boxes? (12 each)", false, some());
    ask(&mut d, "Together", false, Kind::Sum { of: vec![(small, 8.5), (large, 12.0)], unit: "€".into() });
    ask(&mut d, "When do you need it?", false, Kind::Date);
    ask(&mut d, "About you", false, Kind::Section);
    ask(&mut d, "Name", true, Kind::Short);
    ask(&mut d, "E-mail address", true, Kind::Email);
    let how = ask(&mut d, "How would you like to get it?", true, Kind::Choice { options: many(&["I pick it up", "Send it to me"]), other: false });
    ask(&mut d, "Address", true, Kind::Long);
    only_if(&mut d, how, "Send it to me");
    d
}
