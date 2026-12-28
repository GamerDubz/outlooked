# outlooked

Shows what classic Outlook does to your HTML email, before you send it.

```
$ outlooked newsletter.html -o outlook.png
newsletter.html: BREAKS in Outlook: 4 things break, 4 differ
  BREAKS  line 7: flex and grid are ignored: the items stand below each other
          display:flex
          fix: use a table with one row and a cell for each column
  BREAKS  line 20: padding on links is ignored: the button shrinks to its text
          ...
```

Classic Outlook for Windows does not draw mail with a browser but with Word. So columns fall apart, buttons shrink and fonts turn into
Times New Roman, and you only see it on a PC with Outlook. This program knows Word's rules. It rewrites your email so that any
browser shows it the way Outlook would, and lists every change with its line and a fix.
The Rust preview runs locally, with no account or Outlook installation.
Pictures from the web are not loaded until you ask, because loading them can tell the sender that somebody looked. Grey boxes stand in.

## Install

Download the program for Windows or Linux from the [releases](https://github.com/GamerDubz/outlooked/releases), unpack it and run it.
Or install it, also on a Mac, from [crates.io](https://crates.io/crates/outlooked) with Rust 1.99 or newer:

```
cargo install outlooked
```

### As a plugin for Claude Code or Codex

The plugin has the MCP server and a small skill that tells an agent how to work with it. The plugin needs the program: `outlooked` must be on the PATH, as `cargo install outlooked` puts it.

```
claude plugin marketplace add GamerDubz/outlooked
claude plugin install outlooked@outlooked
```

```
codex plugin marketplace add GamerDubz/outlooked
codex plugin add outlooked@outlooked
```

## Use

```
outlooked mail.html                         what breaks, with lines and fixes
outlooked mail.eml -o outlook.html          the email as Outlook shows it, for any browser
outlooked mail.html -o outlook.png          the same as a picture (uses the Edge or Chrome on this computer)
outlooked mail.html --fix better.html       correct what needs no choice; browsers show the same as before
outlooked mail.html --beside -o look.png    next to it, the email as a browser shows it
outlooked mail.html --outlook real.png -o look.png   and your screenshot of the real Outlook, with the places that differ
outlooked mail.html -o outlook.png --images load the pictures from the web too
outlooked dist/*.html --json --strict       for a build: exit code 1 if something breaks (--strict: or differs)
outlooked mail.html --scale 125 -o x.png    as on a display set to 125 %, where some sizes do not grow with the rest
outlooked dist/*.html --github              the findings next to the code, in GitHub Actions
outlooked serve                             the web page, on this computer: both versions side by side
outlooked spec                              the rules, and every finding there is
```

**For AI agents:** `claude mcp add outlooked -- /path/to/outlooked mcp`. Tools: `check`, `fix`, `show` (returns a picture) and `spec`. Add
`--local` to keep it to files in the current folder.

**On a website:** put `web/index.html` and `web/outlooked.wasm` on any static host. Emails are read in the browser.
Add a screenshot of the message in the real Outlook to see it next to both versions.
The local server reports its app name, version, and readiness at `GET /health`.

## Correct it

`--fix` writes a corrected email: tables for Outlook around blocks that need a width or padding, a row for columns, a cell for each button, readable
colours and sizes before those that only browsers know, fonts for tables. All of it is in comments and properties that only Outlook reads, or
is what browsers do already, so nothing changes elsewhere. What needs a choice, like a picture without a height or square corners, stays in the list.

`python tools/fixed.py mail.html` checks that promise: it compares pictures of both versions in Chrome at two widths. For 29 emails (Mailchimp's, Cerberus',
MJML's, React Email's, Foundation's and the ones in `tests/mail`) every pixel was the same.

## How well it works

The comparison suite uses measurements from Word 16 for 496 test pages and emails: places, colours, fonts, sizes, borders and
widths. `tools/compare.py` matches 494 of them within its tolerances (a few pixels). The other two are a picture saved with 192 dpi and a button whose edge Word reports in another place. That says nothing about rules that no case covers.

`tools/look.py mail.html look.png` compares whole pictures instead: the email in a browser, the preview, and what Word itself draws.

### Compare with the real Outlook

`--outlook SHOT.png` puts your screenshot next to the preview, cut to the message and at the same width (`--width`). It lines the two up,
prints how much agrees, and marks the places that do not. Letters drawn a little differently do not count; a missing button or a wrong
colour does. In a loop (look, fix the largest difference, look again) an agent can bring an email in order on its own; the skill in
`skills/outlooked` describes it. The idea is from [Dream Loop](https://github.com/achimala/dream-loop).

## What it does not do

- It stands for Outlook 2016 to 2024 and Microsoft 365 with the classic look. The new Outlook, Outlook on the web and on the Mac are browsers.
- It was measured with Word, the engine, not inside Outlook. Where reports about Outlook differ from Word, the finding says so.
- Line breaks can differ by a word. VML is drawn roughly: boxes, round boxes and pictures. Dark mode is not shown.
- For a big campaign, look at one real Outlook too.

## Build

`bash build.sh` with Rust (made with 1.99) and the `wasm32-unknown-unknown` target. `cargo test` runs the tests; `FUZZ=100000 cargo test
damaged` damages emails for longer. The checks against Word need Windows with Word,
Chrome or Edge, and Python with `pywin32` and `playwright`:
`python tools/measure.py` measures all cases in about four minutes, then `python tools/compare.py target/probe/*.html target/mail/*.html` compares.
Run `node tests/web.mjs` after building to compare native and WASM findings and
rendered HTML on the same email inputs.

## Benchmarks

Medians on Windows 11 with a Ryzen 5 2600. "Program" is a whole run of the command line, with starting up and reading the file. "WASM" is
the browser version, already loaded, in Node 24.

| | Program | WASM |
|---|---:|---:|
| Five small emails, check | 19.3 ms | 1.7 ms |
| Six Mailchimp templates, check | 27.7 ms | 13.8 ms |
| Largest template, preview | 17.7 ms | 2.7 ms |
| Size on disk (Windows) | 998 KiB | 293 KiB |

Run `node bench/bench.mjs` after building. It fetches the templates from Mailchimp's
[Email Blueprints](https://github.com/mailchimp/email-blueprints), checks that no result has changed, and compares with `bench/results.json`,
which has every sample. Making a PNG starts a browser and takes longer.

## License

MIT. To help, see [CONTRIBUTING.md](CONTRIBUTING.md).
