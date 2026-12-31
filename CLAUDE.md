# HexaForms

HexaForms makes forms and quizzes, for Windows, Android and the browser, written in Rust with egui/eframe.
It is one of the Hexa apps, which look and work alike. `README.md` says what it can do.

## Code
- `model.rs`: questions and answers. `logic.rs`: which questions are shown, what is wrong, points, sums, tables, and
  reading answers that come back. `templates.rs`: forms to start from. `io.rs`: `.hexaforms`.
- `page.html` is the web page for people who fill in a form; `page.rs` puts the form into it.
- `ui/app.rs`: state and commands. `ui/edit.rs`, `ui/fill.rs`, `ui/answers.rs`: the three pages.
- `desktop.rs` starts it on a computer, `ui/web.rs` with `web/bridge.js` in the browser.

## Checks
- Run `cargo test` before every commit and, after touching `#[cfg]` lines or web code, build the website.
- `tests/ui.rs` uses the real interface off-screen.
- Website: `web/build.sh` writes `dist/web`.

## Rules
- `page.html` repeats the rules of `logic.rs` in JavaScript: change both together, and fill in a page in a browser.
- The page never gets the answers of others, loads nothing and sends nothing by itself. What is right in a quiz only
  goes along if people may see it.
- Everything people write is untrusted: it must not run as script or as a formula in a table.
- Its files end in `.hexaforms`.
- The look comes from `vendor/hexa-ui`, a copy of the shared `Software\Shared\hexa-ui`. Never edit the copy: change the
  shared one and run `Software\Shared\sync.ps1`. Without that folder, leave the shared look as it is and say so.
- For colours use `hexa_ui::Palette` or this app's own theme constants. Dark is the default and greys stay neutral.
- It must work on phones: below 620 points (`hexa_ui::narrow`) nothing may stick out, everything works by touch, and the
  `phone` test stays green.
- The Android app is its website in a small shell (`Software\Shared\android`); `release.ps1 -For android` makes it.
- Releases and the website are made only with `Software\release.ps1`. Raise the version in `Cargo.toml` first.
- Commit every finished change once its tests pass. Push and publish only when asked.
- The `target` folder holds only build output.
- The code is public, under 0BSD (`LICENSE`): commit no private data, addresses or keys. After changing a library or font, run
  `python -X utf8 Shared/licence/make.py <App>` in the `Software` folder, which renews `THIRD-PARTY.txt`.
- On the web, eframe draws with `glow` (see `Cargo.toml`), not wgpu, whose WebGL drawing stays empty in Safari on the iPhone simulator.
