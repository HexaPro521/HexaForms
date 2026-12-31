//! What a form does with answers: which questions are shown, what is wrong, points and sums.

use crate::model::*;

/// The questions that are shown for these answers, in order.
pub fn shown<'a>(d: &'a Document, v: &Values) -> Vec<&'a Question> {
    let mut on: Vec<Id> = vec![];
    d.questions
        .iter()
        .filter(|q| {
            let yes = q.show.as_ref().is_none_or(|r| {
                // An answer to a question that is hidden does not count.
                let a = v.get(&r.of).filter(|a| on.contains(&r.of) && !a.is_empty());
                match r.is {
                    Test::Answered => a.is_some(),
                    Test::Is => a.is_some_and(|a| a.all().contains(&r.value.as_str())),
                    Test::Not => a.is_none_or(|a| !a.all().contains(&r.value.as_str())),
                }
            });
            if yes {
                on.push(q.id);
            }
            yes
        })
        .collect()
}

pub fn number(t: &str) -> Option<f64> {
    let t = t.trim();
    // A comma is the decimal sign in many countries.
    let t = if t.contains('.') { t.to_string() } else { t.replacen(',', ".", 1) };
    t.parse().ok().filter(|n: &f64| n.is_finite())
}
pub fn date(t: &str) -> bool {
    t.len() == 10 && chrono::NaiveDate::parse_from_str(t, "%Y-%m-%d").is_ok()
}
/// The questions as pages. Without pages all are on one.
pub fn pages<'a>(d: &'a Document, v: &Values) -> Vec<Vec<&'a Question>> {
    let mut out: Vec<Vec<&Question>> = vec![vec![]];
    for q in shown(d, v) {
        if d.pages && q.kind == Kind::Section && !out.last().unwrap().is_empty() {
            out.push(vec![]);
        }
        out.last_mut().unwrap().push(q);
    }
    out
}
/// What a sum comes to. Questions that are hidden or not answered are nothing.
pub fn total(d: &Document, v: &Values, of: &[(Id, f64)]) -> f64 {
    let on = shown(d, v);
    let one = |(id, times): &(Id, f64)| on.iter().any(|q| q.id == *id && q.kind.counts()).then(|| number(&v.get(id)?.show())).flatten().unwrap_or(0.0) * times;
    of.iter().map(one).sum()
}
/// Whole numbers as they are, others as prices are written.
pub fn amount(n: f64) -> String {
    let n = (n * 100.0).round() / 100.0;
    if n.fract() == 0.0 { format!("{}", n + 0.0) } else { format!("{n:.2}") }
}
fn short(n: f64) -> String {
    format!("{}", (n * 100.0).round() / 100.0)
}

/// What is wrong with an answer.
pub fn wrong(q: &Question, v: Option<&Value>) -> Option<String> {
    let Some(v) = v.filter(|v| !v.is_empty()) else {
        return (q.required && q.kind.asks()).then(|| "Please answer this question.".into());
    };
    if let (Kind::Grid { rows, cols }, true) = (&q.kind, q.required) {
        let said = v.all();
        let open = |r: &String| !r.trim().is_empty() && !cols.iter().any(|c| said.contains(&cell(r, c).as_str()));
        return rows.iter().any(open).then(|| "Please answer every line.".into());
    }
    let Value::Text(t) = v else { return None };
    match &q.kind {
        Kind::Email => {
            let ok = t.trim().split_once('@').is_some_and(|(a, b)| !a.is_empty() && b.contains('.') && !b.starts_with('.') && !b.ends_with('.') && !t.trim().contains(' '));
            (!ok).then(|| "This is not an e-mail address.".into())
        }
        Kind::Number { min, max } => match number(t) {
            None => Some("Please enter a number.".into()),
            Some(n) if min.is_some_and(|m| n < m) => Some(format!("At least {}, please.", short(min.unwrap()))),
            Some(n) if max.is_some_and(|m| n > m) => Some(format!("At most {}, please.", short(max.unwrap()))),
            _ => None,
        },
        Kind::Signature => (t.starts_with("ink:") && ink(t).is_none()).then(|| "Please sign again.".into()),
        Kind::Date => (!date(t.trim())).then(|| "Please enter a date such as 2026-12-31.".into()),
        _ => None,
    }
}
/// The questions with something wrong, first one first.
pub fn problems(d: &Document, v: &Values) -> Vec<(Id, String)> {
    shown(d, v).into_iter().filter_map(|q| Some((q.id, wrong(q, v.get(&q.id))?))).collect()
}
/// Only the answers that count: to questions that are shown, and not empty.
pub fn clean(d: &Document, v: &Values) -> Values {
    let one = |q: &Question| match &q.kind {
        // Counted here, whatever a page says.
        Kind::Sum { of, .. } => Some((q.id, Value::Text(amount(total(d, v, of))))),
        _ => Some((q.id, v.get(&q.id).filter(|a| !a.is_empty())?.clone())),
    };
    shown(d, v).into_iter().filter_map(one).collect()
}

/// Whether this kind of question can have a right answer.
pub fn can_mark(k: &Kind) -> bool {
    matches!(k, Kind::Choice { .. } | Kind::Many { .. } | Kind::List { .. } | Kind::Short | Kind::Number { .. })
}
pub fn is_right(q: &Question, v: Option<&Value>) -> bool {
    let Some(v) = v else { return false };
    match &q.kind {
        // All right ones and no others.
        Kind::Many { .. } => {
            let mut a = v.all();
            let mut b: Vec<&str> = q.right.iter().map(String::as_str).collect();
            a.sort();
            b.sort();
            a == b
        }
        Kind::Number { .. } => q.right.iter().any(|r| number(r).is_some_and(|r| number(&v.show()).is_some_and(|n| (n - r).abs() < 1e-9))),
        _ => q.right.iter().any(|r| r.trim().to_lowercase() == v.show().trim().to_lowercase()),
    }
}
/// Points reached and possible.
pub fn score(d: &Document, v: &Values) -> (u32, u32) {
    shown(d, v).into_iter().filter(|q| can_mark(&q.kind) && !q.right.is_empty()).fold((0, 0), |(got, all), q| (got + if is_right(q, v.get(&q.id)) { q.points } else { 0 }, all + q.points))
}

/// What all answers to one question add up to.
#[derive(Clone, Debug, PartialEq)]
pub enum Sum {
    /// How often each was chosen.
    Bars(Vec<(String, usize)>),
    Numbers { mean: f64, middle: f64, min: f64, max: f64, bars: Vec<(String, usize)> },
    /// For each line of a grid, how often each column was chosen.
    Table(Vec<(String, Vec<(String, usize)>)>),
    Texts(Vec<String>),
}

/// The options in the order in which one person sees them.
pub fn order(q: &Question, options: &[String], person: u64) -> Vec<String> {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut o = options.to_vec();
    if q.shuffle {
        o.sort_by_key(|t| {
            let mut h = DefaultHasher::new();
            (t, q.id, person).hash(&mut h);
            h.finish()
        });
    }
    o
}

/// How many answered, and what they said.
pub fn sum(d: &Document, q: &Question) -> (usize, Sum) {
    let all: Vec<&Value> = d.answers.iter().filter_map(|a| a.values.get(&q.id)).filter(|v| !v.is_empty()).collect();
    let texts = || all.iter().map(|v| v.show()).collect::<Vec<_>>();
    let numbers = |bars: Vec<(String, usize)>| {
        let mut n: Vec<f64> = texts().iter().filter_map(|t| number(t)).collect();
        if n.is_empty() {
            return Sum::Texts(vec![]);
        }
        n.sort_by(f64::total_cmp);
        let k = n.len();
        let middle = if k % 2 == 1 { n[k / 2] } else { (n[k / 2 - 1] + n[k / 2]) / 2.0 };
        Sum::Numbers { mean: n.iter().sum::<f64>() / k as f64, middle, min: n[0], max: n[k - 1], bars }
    };
    let count = |t: &str| all.iter().filter(|v| v.all().contains(&t)).count();
    let s = match &q.kind {
        Kind::Choice { options, .. } | Kind::Many { options, .. } | Kind::List { options } => {
            let mut bars: Vec<_> = options.iter().map(|o| (o.clone(), count(o))).collect();
            let other = all.iter().flat_map(|v| v.all()).filter(|t| !options.iter().any(|o| o == t)).count();
            if other > 0 {
                bars.push((q.other_name().into(), other));
            }
            Sum::Bars(bars)
        }
        Kind::Scale { from, to, .. } => numbers((*from..=*to).map(|i| (i.to_string(), count(&i.to_string()))).collect()),
        Kind::Stars { n } => numbers((1..=*n).map(|i| (i.to_string(), count(&i.to_string()))).collect()),
        Kind::Number { .. } | Kind::Sum { .. } => numbers(vec![]),
        Kind::Grid { rows, cols } => Sum::Table(rows.iter().filter(|r| !r.trim().is_empty()).map(|r| (r.clone(), cols.iter().map(|c| (c.clone(), count(&cell(r, c)))).collect())).collect()),
        _ => Sum::Texts(texts()),
    };
    (all.len(), s)
}

/// A table for spreadsheets, one line for each answer.
pub fn csv(d: &Document) -> String {
    let cell = |t: &str| {
        // What people wrote must not run as a formula.
        let risky = t.starts_with(['=', '+', '-', '@', '\t']) && number(t).is_none();
        let t = if risky { format!("'{t}") } else { t.to_string() };
        if t.contains([',', '"', '\n', '\r']) { format!("\"{}\"", t.replace('"', "\"\"")) } else { t }
    };
    let asked: Vec<&Question> = d.questions.iter().filter(|q| q.kind != Kind::Section).collect();
    let mut head = vec!["Time".to_string()];
    // Each line of a grid gets its own column.
    for q in &asked {
        match &q.kind {
            Kind::Grid { rows, .. } => head.extend(rows.iter().map(|r| cell(&format!("{}: {r}", q.text)))),
            _ => head.push(cell(&q.text)),
        }
    }
    if d.quiz {
        head.push("Points".into());
    }
    // Spreadsheets need the mark at the start to read other alphabets.
    let mut out = format!("\u{FEFF}{}\r\n", head.join(","));
    for a in &d.answers {
        let mut line = vec![cell(&a.time)];
        for q in &asked {
            let v = a.values.get(&q.id);
            match &q.kind {
                Kind::Grid { rows, cols } => {
                    let said = v.map_or(vec![], |v| v.all());
                    line.extend(rows.iter().map(|r| cols.iter().find(|c| said.contains(&crate::model::cell(r, c).as_str())).map_or(String::new(), |c| cell(c))));
                }
                _ => line.push(v.map_or(String::new(), |v| cell(&v.show()))),
            }
        }
        if d.quiz {
            line.push(score(d, &a.values).0.to_string());
        }
        out += &format!("{}\r\n", line.join(","));
    }
    out
}

/// What the web page hands back: a file, or text that was copied.
#[derive(serde::Serialize, serde::Deserialize)]
struct Sent {
    hexaforms: String,
    id: String,
    time: String,
    values: Values,
}
/// Reads one or more answers out of a file or a message. Text around them does not matter.
/// Returns how many are new.
pub fn collect(d: &mut Document, text: &str) -> Result<usize, String> {
    let (mut new, mut found, mut foreign) = (0, 0, 0);
    let mut rest = text;
    while let Some(i) = rest.find("{\"hexaforms\"") {
        rest = &rest[i..];
        let mut stream = serde_json::Deserializer::from_str(rest).into_iter::<Sent>();
        let Some(Ok(s)) = stream.next() else {
            rest = &rest[1..];
            continue;
        };
        rest = &rest[stream.byte_offset()..];
        found += 1;
        if s.hexaforms != d.key {
            foreign += 1;
            continue;
        }
        if d.answers.iter().any(|a| a.id == s.id) {
            continue;
        }
        let values = clean(d, &s.values.into_iter().filter(|(id, _)| d.get(*id).is_some()).collect());
        d.answers.push(Answer { id: s.id, time: s.time.chars().take(16).collect(), values });
        new += 1;
    }
    match (found, foreign) {
        (0, _) => Err("There is no answer to a form in this.".into()),
        (a, b) if a == b => Err("These answers belong to another form.".into()),
        _ => Ok(new),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signatures_are_lines_or_a_name() {
        let mut d = Document::default();
        let id = d.add(Kind::Signature, None);
        d.questions[0].required = true;
        let lines = vec![vec![(1, 2), (30, 40)], vec![(300, 100)]];
        let t = ink_text(&lines);
        assert_eq!((t.as_str(), ink(&t)), ("ink:1,2 30,40;300,100", Some(lines)));
        for bad in ["ink:", "ink:1", "ink:1,2;", "ink:301,5", "ink:-1,5", "Ann"] {
            assert!(ink(bad).is_none(), "{bad}");
        }
        let fails = |t: &str| wrong(&d.questions[0], Some(&Value::Text(t.into()))).is_some();
        assert_eq!([t.as_str(), "Ann Lee", "ink:1", ""].map(fails), [false, false, true, true]);
        assert_eq!(ink_text(&vec![]), "");
        let answer = |t: &str| Answer { id: t.into(), time: String::new(), values: [(id, Value::Text(t.into()))].into() };
        d.answers = vec![answer(&t), answer("Ann Lee")];
        assert!(csv(&d).contains("Signed by hand") && csv(&d).contains("Ann Lee") && !csv(&d).contains("ink:"));
    }
    use crate::templates;

    fn text(t: &str) -> Value {
        Value::Text(t.into())
    }
    fn form() -> (Document, [Id; 4]) {
        let mut d = Document { key: "k".into(), quiz: true, ..Default::default() };
        let a = d.add(Kind::Choice { options: vec!["Yes".into(), "No".into()], other: true }, None);
        let b = d.add(Kind::Number { min: Some(1.0), max: Some(9.0) }, None);
        let c = d.add(Kind::Many { options: vec!["x".into(), "y".into()], other: false }, None);
        let e = d.add(Kind::Email, None);
        d.questions[1].show = Some(Rule { of: a, is: Test::Is, value: "Yes".into() });
        d.questions[2].show = Some(Rule { of: b, is: Test::Answered, value: String::new() });
        d.questions[0].right = vec!["Yes".into()];
        d.questions[2].right = vec!["y".into(), "x".into()];
        d.questions[2].points = 3;
        (d, [a, b, c, e])
    }

    #[test]
    fn rules_follow_each_other() {
        let (d, [a, b, c, e]) = form();
        let ids = |v: &Values| shown(&d, v).iter().map(|q| q.id).collect::<Vec<_>>();
        let mut v = Values::new();
        assert_eq!(ids(&v), [a, e]);
        v.insert(a, text("Yes"));
        v.insert(b, text("4"));
        assert_eq!(ids(&v), [a, b, c, e]);
        // The number is hidden again, so what depends on it goes too, and neither counts.
        v.insert(a, text("No"));
        assert_eq!(ids(&v), [a, e]);
        assert_eq!(clean(&d, &v).len(), 1);
    }
    #[test]
    fn wrong_answers_are_named() {
        let (mut d, [a, b, _, e]) = form();
        d.questions[0].required = true;
        let mut v = Values::new();
        assert_eq!(problems(&d, &v).len(), 1);
        v.insert(a, text("Yes"));
        for (t, ok) in [("5", true), ("2,5", true), ("0", false), ("10", false), ("four", false), ("", true)] {
            v.insert(b, text(t));
            assert_eq!(problems(&d, &v).is_empty(), ok, "{t}");
        }
        for (t, ok) in [("a@b.org", true), ("a@b", false), ("@b.org", false), ("a b@c.org", false)] {
            v.insert(e, text(t));
            assert_eq!(problems(&d, &v).is_empty(), ok, "{t}");
        }
        assert!(date("2028-02-29") && !date("2027-02-29") && !date("27-2-2"));
    }
    #[test]
    fn points() {
        let (d, [a, b, c, _]) = form();
        let mut v = Values::from([(a, text("yes")), (b, text("3")), (c, Value::Many(vec!["x".into()]))]);
        // Hidden questions are not worth anything: the choice was not exactly "Yes".
        assert_eq!(score(&d, &v), (1, 1));
        v.insert(a, text("Yes"));
        assert_eq!(score(&d, &v), (1, 4));
        v.insert(c, Value::Many(vec!["x".into(), "y".into()]));
        assert_eq!(score(&d, &v), (4, 4));
    }
    #[test]
    fn sums_and_pages() {
        let (mut d, [a, b, _, e]) = form();
        let s = d.add(Kind::Sum { of: vec![(b, 2.35), (e, 9.0)], unit: "€".into() }, None);
        d.questions.last_mut().unwrap().required = true;
        let mut v = Values::from([(a, text("Yes")), (b, text("3")), (s, text("1"))]);
        assert_eq!(clean(&d, &v)[&s], text("7.05"));
        assert!(problems(&d, &v).is_empty());
        v.insert(b, text("4,0"));
        assert_eq!(clean(&d, &v)[&s], text("9.40"));
        // The number is hidden.
        v.insert(a, text("No"));
        assert_eq!(clean(&d, &v)[&s], text("0"));
        d.add(Kind::Section, Some(a));
        d.add(Kind::Section, Some(e));
        assert_eq!(pages(&d, &v).len(), 1);
        d.pages = true;
        let p: Vec<usize> = pages(&d, &v).iter().map(Vec::len).collect();
        assert_eq!(p, [1, 2, 2]);
        d.remove(b);
        assert_eq!(d.get(s).unwrap().kind, Kind::Sum { of: vec![(e, 9.0)], unit: "€".into() });
        assert_eq!([0.1 + 0.2, 5.0, -0.001].map(amount), ["0.30", "5", "0"]);
    }
    #[test]
    fn answers_are_collected_once() {
        let (mut d, [a, ..]) = form();
        let one = r#"{"hexaforms":"k","id":"1","time":"2026-12-25 10:00","values":{"1":"Yes","99":"?"}}"#;
        let two = one.replace("\"id\":\"1\"", "\"id\":\"2\"").replace("Yes", "=cmd()");
        let mail = format!("Hello,\n{one}\nand {two} bye");
        assert_eq!(collect(&mut d, &mail), Ok(2));
        assert_eq!(collect(&mut d, &mail), Ok(0));
        assert_eq!(d.answers[0].values.len(), 1);
        assert!(collect(&mut d, "nothing").is_err());
        assert!(collect(&mut d, &one.replace("\"k\"", "\"other\"")).is_err());
        assert_eq!(sum(&d, d.get(a).unwrap()), (2, Sum::Bars(vec![("Yes".into(), 1), ("No".into(), 0), ("Something else".into(), 1)])));
        let t = csv(&d);
        assert!(t.contains("'=cmd()") && t.lines().count() == 3, "{t}");
    }
    /// Exactly what the web page wrote in Chrome.
    #[test]
    fn reads_what_the_page_writes() {
        let mut d = templates::ALL[0].1();
        d.key = "key Event sign-up".into();
        let sent = r#"{"hexaforms":"key Event sign-up","id":"e2ea6591","time":"2026-12-25 23:50","values":{"1":"Zoë </script> \"x\"","2":"Yes","3":"2,0","4":["Salad","Cake"]}}"#;
        assert_eq!(collect(&mut d, sent), Ok(1));
        assert_eq!(d.answers[0].values[&4], Value::Many(vec!["Salad".into(), "Cake".into()]));
        assert!(problems(&d, &d.answers[0].values).is_empty());
    }
    #[test]
    fn numbers_add_up() {
        let mut d = Document::default();
        let q = d.add(Kind::Scale { from: 1, to: 5, low: String::new(), high: String::new() }, None);
        for (i, n) in ["1", "4", "5", "5"].iter().enumerate() {
            d.answers.push(Answer { id: i.to_string(), time: String::new(), values: Values::from([(q, text(n))]) });
        }
        let (n, Sum::Numbers { mean, middle, min, max, bars }) = sum(&d, &d.questions[0]) else { panic!() };
        assert_eq!((n, mean, middle, min, max), (4, 3.75, 4.5, 1.0, 5.0));
        assert_eq!(bars.iter().map(|b| b.1).collect::<Vec<_>>(), [1, 0, 0, 1, 2]);
    }
    #[test]
    fn grids_are_checked_counted_and_renamed() {
        let mut d = Document { key: "k".into(), ..Default::default() };
        let q = d.add(Kind::Grid { rows: vec!["Food".into(), "Music".into()], cols: vec!["Bad".into(), "Good".into()] }, None);
        d.questions[0].required = true;
        d.questions[0].text = "How was it?".into();
        let half = Values::from([(q, Value::Many(vec!["Food: Good".into()]))]);
        assert_eq!(problems(&d, &half), [(q, "Please answer every line.".to_string())]);
        d.questions[0].required = false;
        assert!(problems(&d, &half).is_empty());
        d.answers.push(Answer { id: "1".into(), time: "t".into(), values: half });
        d.answers.push(Answer { id: "2".into(), time: "t".into(), values: Values::from([(q, Value::Many(vec!["Food: Good".into(), "Music: Bad".into()]))]) });
        d.set_grid(q, vec!["Meals".into(), "Music".into()], vec!["Bad".into(), "Great".into()]);
        let line = |r: &str, a: usize, b: usize| (r.to_string(), vec![("Bad".to_string(), a), ("Great".to_string(), b)]);
        assert_eq!(sum(&d, &d.questions[0]).1, Sum::Table(vec![line("Meals", 0, 2), line("Music", 1, 0)]));
        assert_eq!(csv(&d), "\u{FEFF}Time,How was it?: Meals,How was it?: Music\r\nt,Great,\r\nt,Great,Bad\r\n");
    }
    #[test]
    fn the_order_changes_from_person_to_person() {
        let mut q = Question { id: 3, ..Default::default() };
        let o: Vec<String> = (0..6).map(|i| i.to_string()).collect();
        assert_eq!(order(&q, &o, 1), o);
        q.shuffle = true;
        let all: std::collections::BTreeSet<_> = (0..20).map(|p| order(&q, &o, p)).collect();
        assert!(all.len() > 10);
        assert_eq!(order(&q, &o, 5), order(&q, &o, 5));
        assert!(all.into_iter().all(|mut a| { a.sort(); a == o }));
    }
    #[test]
    fn renamed_options_keep_their_answers() {
        let (mut d, [a, b, ..]) = form();
        d.answers.push(Answer { id: "1".into(), time: String::new(), values: Values::from([(a, text("Yes"))]) });
        d.rename_option(a, 0, "Sure");
        assert_eq!(d.answers[0].values[&a], text("Sure"));
        assert_eq!(d.get(b).unwrap().show.as_ref().unwrap().value, "Sure");
        assert_eq!(d.questions[0].right, ["Sure"]);
        // Moving a question in front of what it depends on drops the rule.
        d.shift(b, -1);
        assert_eq!(d.get(b).unwrap().show, None);
    }
    #[test]
    fn templates_are_sound() {
        for (name, make) in templates::ALL {
            let mut d = make();
            let before = d.clone();
            d.check().unwrap();
            assert_eq!(d, before, "{name}");
            assert!(d.questions.len() > 2);
        }
    }
}
