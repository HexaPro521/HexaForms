# HexaForms

Forms and quizzes for Windows, Android and the browser, written in Rust: write questions, send a page to people, and
see what they answered. There is no server and no account.

    cargo build --release          # target/release/hexaforms
    hexaforms form.hexaforms

## What it does

- **Questions**: short and long text, one choice, several choices, lists, numbers, dates, e-mail addresses, scales,
  stars, signatures, grids that judge several things with the same words, and headings between them. Options can come in another order for
  everybody. Questions can need an answer, and can be shown only after a certain earlier answer.
- **Quizzes**: right answers, points and why something is right; people see their result at the end if you want.
- **Sums**: numbers times a price are added up while people type, for orders.
- **Pages**: each heading can start a new page, with a bar that shows how far people are.
- **A web page for others**: one file that works on phones and computers, also without the internet. It checks the
  answers and hands them back by e-mail, by sharing, as a file or as copied text.
- **Answers**: add those files or paste the messages, or fill in the form in the program. Nothing is added twice.
  See them all together with bars and averages, or one by one, and save them as a table for HexaGrid.
- **Pictures**: any question or heading can have one. Large ones are shrunk, so that the page stays small.
- **Paper**: prints the form with all its questions.
- **Files**: its own `.hexaforms`, with the answers inside. Undo for 200 steps; unsaved work is stored every
  30 seconds and offered after a crash.

## Limits

- People have to send their answers back; the page does not send anything by itself.
- If a quiz tells people their points, the right answers are inside the page and can be found by looking for them.
- A signature is a drawing or a typed name. It does not prove who made it.

## Tests

    cargo test        # rules, points and files, and the real window off-screen (pictures in target/tmp/shots)

`target/tmp/pages` then holds sample web pages to try in a browser.

## Releases

`..\release.ps1 HexaForms` makes them; they go to `Releases\HexaForms\<version>`. `web/build.sh` builds the website into
`dist/web`. The look is shared: change it in `Shared\hexa-ui`, then run `Shared\sync.ps1`.

## Licence

HexaForms is free and open source under the [BSD Zero Clause License](LICENSE): use it, change it, share it or sell it, for any
purpose. Naming the author is welcome, but not needed. Libraries and fonts by other people keep their own licences, which are
in [THIRD-PARTY.txt](THIRD-PARTY.txt); pass that file on with the app.
