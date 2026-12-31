//! Colours, and the small pictures on the buttons.

use eframe::egui::{self, Color32, Painter, Pos2, Rect, Shape, Stroke, pos2};
use hexa_ui::{Palette, FORMS};

pub fn get(ctx: &egui::Context) -> Palette {
    Palette::new(&FORMS, ctx.global_style().visuals.dark_mode)
}
/// Stars that are lit, and right answers.
pub const STAR: Color32 = Color32::from_rgb(0xF0, 0xA0, 0x20);

pub fn on_mac() -> bool {
    #[cfg(target_arch = "wasm32")]
    return super::web::on_mac();
    #[cfg(not(target_arch = "wasm32"))]
    cfg!(target_os = "macos")
}
/// Shortcut names as this system writes them.
pub fn keys(t: &str) -> String {
    if on_mac() { t.replace("Ctrl", "Cmd") } else { t.into() }
}

/// Draws the sign of a kind of question.
pub fn sign(p: &Painter, r: Rect, name: &str, c: Color32) {
    let s = Stroke::new(1.4, c);
    let k = r.width() / 16.0;
    let at = |x: f32, y: f32| -> Pos2 { pos2(r.left() + k * x, r.top() + k * y) };
    let line = |pts: &[(f32, f32)]| {
        p.add(Shape::line(pts.iter().map(|(x, y)| at(*x, *y)).collect(), s));
    };
    match name {
        "Short text" => {
            line(&[(1.5, 4.5), (14.5, 4.5), (14.5, 11.5), (1.5, 11.5), (1.5, 4.5)]);
            line(&[(4.0, 6.5), (4.0, 9.5)]);
        }
        "Long text" => [3.0, 6.5, 10.0, 13.5].iter().enumerate().for_each(|(i, y)| line(&[(2.0, *y), (if i == 3 { 9.0 } else { 14.0 }, *y)])),
        "One choice" => {
            p.circle_stroke(at(8.0, 8.0), 5.8 * k, s);
            p.circle_filled(at(8.0, 8.0), 2.6 * k, c);
        }
        "Several choices" => {
            line(&[(2.5, 2.5), (13.5, 2.5), (13.5, 13.5), (2.5, 13.5), (2.5, 2.5)]);
            line(&[(5.0, 8.2), (7.2, 10.4), (11.2, 5.6)]);
        }
        "List" => {
            line(&[(1.5, 4.0), (14.5, 4.0), (14.5, 12.0), (1.5, 12.0), (1.5, 4.0)]);
            line(&[(8.0, 6.8), (10.0, 9.2), (12.0, 6.8)]);
        }
        "Number" => {
            line(&[(6.4, 2.0), (4.8, 14.0)]);
            line(&[(11.2, 2.0), (9.6, 14.0)]);
            line(&[(2.6, 5.8), (14.0, 5.8)]);
            line(&[(2.0, 10.2), (13.4, 10.2)]);
        }
        "Date" => {
            line(&[(2.0, 3.5), (14.0, 3.5), (14.0, 14.0), (2.0, 14.0), (2.0, 3.5)]);
            line(&[(2.0, 7.0), (14.0, 7.0)]);
            line(&[(5.0, 1.8), (5.0, 4.8)]);
            line(&[(11.0, 1.8), (11.0, 4.8)]);
        }
        "E-mail" => {
            line(&[(1.5, 3.5), (14.5, 3.5), (14.5, 12.5), (1.5, 12.5), (1.5, 3.5)]);
            line(&[(1.5, 3.8), (8.0, 9.0), (14.5, 3.8)]);
        }
        "Scale" => {
            line(&[(1.5, 8.0), (14.5, 8.0)]);
            [2.0, 6.0, 14.0].iter().for_each(|x| line(&[(*x, 6.0), (*x, 10.0)]));
            p.circle_filled(at(10.0, 8.0), 2.6 * k, c);
        }
        "Stars" => star(p, r.center(), r.width() * 0.46, None, s),
        "Grid" => {
            line(&[(1.5, 2.5), (14.5, 2.5), (14.5, 13.5), (1.5, 13.5), (1.5, 2.5)]);
            line(&[(1.5, 8.0), (14.5, 8.0)]);
            line(&[(8.0, 2.5), (8.0, 13.5)]);
        }
        "Signature" => {
            line(&[(1.5, 13.0), (14.5, 13.0)]);
            line(&[(2.0, 9.5), (4.5, 3.5), (6.0, 3.0), (5.5, 6.0), (4.0, 10.0), (7.0, 6.5), (8.0, 9.5), (10.0, 6.5), (11.0, 9.5), (14.0, 7.5)]);
        }
        "Sum" => line(&[(12.5, 4.5), (12.5, 2.5), (3.5, 2.5), (8.5, 8.0), (3.5, 13.5), (12.5, 13.5), (12.5, 11.5)]),
        "Section" => {
            line(&[(4.0, 2.5), (4.0, 13.5)]);
            line(&[(12.0, 2.5), (12.0, 13.5)]);
            line(&[(4.0, 8.0), (12.0, 8.0)]);
        }
        _ => {}
    }
}

/// A star with five points.
pub fn star(p: &Painter, at: Pos2, r: f32, fill: Option<Color32>, line: Stroke) {
    let pts: Vec<Pos2> = (0..10)
        .map(|i| {
            let a = (i as f32 * 36.0 - 90.0).to_radians();
            at + egui::Vec2::angled(a) * if i % 2 == 0 { r } else { r * 0.42 }
        })
        .collect();
    if let Some(c) = fill {
        // A star is not convex: its middle and five points are.
        let mut m = egui::Mesh::default();
        m.colored_vertex(at, c);
        pts.iter().for_each(|q| m.colored_vertex(*q, c));
        (0..10).for_each(|i| m.add_triangle(0, i + 1, (i + 1) % 10 + 1));
        p.add(m);
    }
    p.add(Shape::closed_line(pts, line));
}
