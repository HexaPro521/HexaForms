//! The user interface.

pub mod answers;
pub mod app;
pub mod dialogs;
pub mod edit;
pub mod fill;
#[cfg(not(target_arch = "wasm32"))]
pub mod gpu;
pub mod motion;
pub mod panels;
#[cfg(not(target_arch = "wasm32"))]
pub mod recovery;
pub mod theme;
#[cfg(target_arch = "wasm32")]
pub mod web;

use app::{App, Next, Page};
use eframe::egui::{self, Frame, Key, KeyboardShortcut, Margin, Modifiers, Panel, ScrollArea, Ui, ViewportCommand, vec2};

pub struct Gui {
    pub app: App,
    title: String,
    dark: Option<Option<bool>>,
    /// Counts presses of the pointer, to tell one change from the next.
    presses: u64,
}

impl Gui {
    pub fn new(cc: &eframe::CreationContext, app: App) -> Gui {
        let ctx = &cc.egui_ctx;
        ctx.set_fonts(hexa_ui::fonts());
        hexa_ui::install(ctx, &hexa_ui::FORMS);
        hexa_ui::motion(ctx, app.animated());
        Gui { app, title: String::new(), dark: None, presses: 0 }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let app = &mut self.app;
        app.now = ctx.input(|i| i.time);
        let on = app.animated();
        if (ctx.global_style().animation_time > 0.0) != on {
            hexa_ui::motion(&ctx, on);
        }
        if self.dark != Some(app.settings.dark) {
            self.dark = Some(app.settings.dark);
            ctx.set_theme(match app.settings.dark {
                None => egui::ThemePreference::System,
                Some(true) => egui::ThemePreference::Dark,
                Some(false) => egui::ThemePreference::Light,
            });
        }
        if ctx.input(|i| i.viewport().close_requested()) && !app.quit {
            app.commit(None);
            if app.dirty() {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                app.guard(Next::Quit);
            } else {
                app.quit = true;
            }
        }
        #[cfg(target_arch = "wasm32")]
        web::update(app, &ctx);
        #[cfg(not(target_arch = "wasm32"))]
        for f in ctx.input(|i| i.raw.dropped_files.clone()) {
            app.arrive(f.path(), true);
        }
        if let Some((_, end)) = &app.toast {
            let left = (*end - app.now) as f32;
            if left < 0.0 { app.toast = None } else { ctx.request_repaint_after_secs(left + 0.05) }
        }
        app.autosave();
        if app.dirty() && app.recovery.is_some() {
            ctx.request_repaint_after_secs(10.0);
        }
        if app.dialog == dialogs::Dialog::None && !egui::Popup::is_any_open(&ctx) {
            keys(app, &ctx);
        }

        let p = theme::get(&ctx);
        let bar = |x: i8, y: i8| Frame::new().inner_margin(Margin::symmetric(x, y)).fill(p.panel);
        hexa_ui::follow_touch(&ctx);
        hexa_ui::strip(ui, &hexa_ui::FORMS);
        app.narrow = hexa_ui::narrow(&ctx);
        Panel::top("menu").frame(bar(6, 2)).show(ui, |ui| hexa_ui::swipe(ui, "menu", |ui| panels::menu(app, ui)));
        let n = format!("Answers ({})", app.doc.answers.len());
        let pages = [(Page::Edit, "Questions"), (Page::Fill, "Fill in"), (Page::Answers, n.as_str())];
        if app.narrow {
            Panel::bottom("pages").frame(bar(4, 0)).show(ui, |ui| hexa_ui::pages(ui, &mut app.page, &pages));
        } else {
            Panel::top("pages").frame(bar(6, 0)).show(ui, |ui| {
                let left = (ui.available_width() - 420.0) / 2.0;
                ui.horizontal(|ui| {
                    ui.add_space(left);
                    ui.allocate_ui(vec2(420.0, 40.0), |ui| hexa_ui::pages(ui, &mut app.page, &pages));
                });
            });
        }
        if let Some((t, _)) = &app.toast {
            Panel::bottom("said").frame(bar(10, 5)).show(ui, |ui| ui.label(t));
        }
        if app.page == Page::Edit {
            Panel::bottom("tools").frame(bar(6, 4)).show(ui, |ui| panels::toolbar(app, ui));
        }
        egui::CentralPanel::default().frame(Frame::new().fill(p.bg)).show(ui, |ui| match app.page {
            Page::Edit => column(ui, "edit", |ui| edit::show(app, ui)),
            Page::Fill => column(ui, "fill", |ui| fill::show(app, ui)),
            Page::Answers => column(ui, "answers", |ui| answers::show(app, ui)),
        });
        dialogs::show(app, &ctx);
        #[cfg(target_arch = "wasm32")]
        web::can_go_back(app.dialog != dialogs::Dialog::None || app.page != Page::Edit || app.chosen.is_some() || egui::Popup::is_any_open(&ctx));

        if ctx.input(|i| i.pointer.any_pressed()) {
            self.presses += 1;
        }
        let held = ctx.input(|i| i.pointer.any_down() || i.pointer.any_released());
        let key = match ctx.memory(|m| m.focused()) {
            Some(f) if ctx.text_edit_focused() => Some(f.value()),
            _ if held => Some(self.presses),
            _ => None,
        };
        app.commit(key);
        app.store_settings();
        #[cfg(target_arch = "wasm32")]
        if let Some(kinds) = app.pick.take() {
            web::pick(&ctx, kinds);
        }
        let t = app.title();
        if t != self.title {
            #[cfg(target_arch = "wasm32")]
            web::state(&t, app.dirty());
            ctx.send_viewport_cmd(ViewportCommand::Title(t.clone()));
            self.title = t;
        }
        if app.quit {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }
}

impl eframe::App for Gui {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

/// A column in the middle that can be scrolled.
fn column(ui: &mut Ui, id: &str, add: impl FnOnce(&mut Ui)) {
    ScrollArea::vertical().id_salt(id).auto_shrink(false).show(ui, |ui| {
        let all = ui.available_width();
        let w = (all - 24.0).min(700.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space((all - w) / 2.0);
            ui.vertical(|ui| {
                ui.set_width(w);
                ui.style_mut().spacing.item_spacing.x = 7.0;
                ui.add_space(14.0);
                add(ui);
                ui.add_space(60.0);
            });
        });
    });
}

/// A box for one question.
fn card<R>(ui: &mut Ui, on: bool, add: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
    let p = theme::get(ui.ctx());
    let line = if on { egui::Stroke::new(1.5, p.accent) } else { egui::Stroke::new(1.0, p.line) };
    let r = Frame::new().fill(p.panel).stroke(line).corner_radius(10).inner_margin(14).show(ui, |ui| {
        ui.set_width(ui.available_width());
        // Fields stand out from the card.
        add(ui)
    });
    ui.add_space(5.0);
    r
}

/// Runs shortcuts. Those without Ctrl only work while nothing is typed.
fn keys(app: &mut App, ctx: &egui::Context) {
    let hit = |m: Modifiers, k: Key| ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(m, k)));
    let (ctrl, shift) = (Modifiers::COMMAND, Modifiers::COMMAND | Modifiers::SHIFT);
    if hit(shift, Key::S) {
        app.save(true);
    }
    if hit(ctrl, Key::S) {
        app.save(false);
    }
    if hit(ctrl, Key::O) {
        app.guard(Next::Open(None));
    }
    if hit(ctrl, Key::N) {
        app.guard(Next::New);
    }
    if hit(ctrl, Key::E) {
        app.export_page();
    }
    if hit(ctrl, Key::P) {
        app.print(ctx);
    }
    if hit(Modifiers::NONE, Key::F1) {
        app.dialog = dialogs::Dialog::Help;
    }
    for (k, p) in [(Key::Num1, Page::Edit), (Key::Num2, Page::Fill), (Key::Num3, Page::Answers)] {
        if hit(ctrl, k) {
            app.page = p;
        }
    }
    if ctx.text_edit_focused() {
        return;
    }
    if hit(shift, Key::Z) || hit(ctrl, Key::Y) {
        app.undo(false);
    }
    if hit(ctrl, Key::Z) {
        app.undo(true);
    }
    if app.page == Page::Edit
        && let Some(id) = app.chosen
    {
        if hit(ctrl, Key::D) {
            app.chosen = app.doc.duplicate(id);
        }
        if hit(Modifiers::NONE, Key::Delete) {
            app.doc.remove(id);
            app.chosen = None;
        }
        for (k, by) in [(Key::ArrowUp, -1), (Key::ArrowDown, 1)] {
            if hit(Modifiers::ALT, k) {
                app.doc.shift(id, by);
            }
        }
    }
    if hit(Modifiers::NONE, Key::Escape) {
        if app.page != Page::Edit { app.page = Page::Edit } else { app.chosen = None }
    }
}
