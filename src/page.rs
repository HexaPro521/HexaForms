//! The form as one web page that works by itself, also without the internet, and can be printed.

use crate::model::*;
use serde_json::json;

fn escape(t: &str) -> String {
    t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub fn html(d: &Document) -> String {
    // What is right only goes along if people may see it afterwards. The answers never do.
    let marks = d.quiz && d.tell;
    let questions: Vec<_> = d
        .questions
        .iter()
        .map(|q| {
            let mut v = json!({ "id": q.id, "text": q.text, "help": q.help, "required": q.required, "kind": q.kind, "show": q.show, "shuffle": q.shuffle, "other": q.other_name() });
            if !q.picture.is_empty() {
                v["picture"] = json!(format!("data:image/jpeg;base64,{}", q.picture.0));
            }
            if marks && crate::logic::can_mark(&q.kind) {
                v["right"] = json!(q.right);
                v["points"] = json!(q.points);
                v["why"] = json!(q.why);
            }
            v
        })
        .collect();
    let data = json!({ "key": d.key, "title": d.title, "about": d.about, "thanks": d.thanks, "mail": d.mail, "marks": marks, "pages": d.pages, "questions": questions });
    // Nothing in the form can end the script element.
    let data = data.to_string().replace('<', "\\u003c").replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029");
    let title = if d.title.is_empty() { "Form" } else { &d.title };
    // The data goes in last, so that nothing in it is taken for a mark.
    include_str!("page.html").replacen("@TITLE@", &escape(title), 1).replacen("@DATA@", &data, 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_escapes_from_the_page() {
        let mut d = crate::templates::ALL[2].1();
        d.title = "</title><script>alert(1)</script>".into();
        d.about = "</script><script>alert(2)</script>".into();
        d.answers.push(Answer { id: "1".into(), time: String::new(), values: [(1, Value::Text("secret".into()))].into() });
        let t = html(&d);
        assert_eq!(t.matches("<script").count(), 2);
        assert!(!t.contains("secret") && t.contains("Everest"));
        // Without telling points, the page does not know what is right.
        d.tell = false;
        assert!(!html(&d).contains("Everest"));
    }
}
