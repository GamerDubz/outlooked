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
Browser previews can load images referenced by the email.

## Install

Download the program for Windows, Linux or macOS from the [releases](https://github.com/GamerDubz/outlooked/releases), unpack it and run it.
Or install it from [crates.io](https://crates.io/crates/outlooked) with Rust 1.99 or newer:

```
cargo install outlooked
```

## Use

```
outlooked mail.html                         what breaks, with lines and fixes
outlooked mail.eml -o outlook.html          the email as Outlook shows it, for any browser
outlooked mail.html -o outlook.png          the same as a picture (uses the Edge or Chrome on this computer)
outlooked dist/*.html --json --strict       for a build: exit code 1 if something breaks (--strict: or differs)
outlooked serve                             the web page, on this computer: both versions side by side
outlooked spec                              the rules, and every finding there is
```

**For AI agents:** `claude mcp add outlooked -- /path/to/outlooked mcp`. Tools: `check`, `show` (returns a picture) and `spec`. Add
`--local` to keep it to files in the current folder.

**On a website:** put `web/index.html` and `web/outlooked.wasm` on any static host. Emails are read in the browser.
The local server reports its app name, version, and readiness at `GET /health`.

## How well it works

The comparison suite uses measurements from Word 16 for 345 test pages and
emails. `tools/compare.py` matched 324 cases within its tolerances. The remaining
21 differences include links, floated content, image layout, and offsets at
125% display scaling. The script lists those differences by case.

## What it does not do

- It stands for Outlook 2016 to 2024 and Microsoft 365 with the classic look. The new Outlook, Outlook on the web and on the Mac are browsers.
- It was measured with Word, the engine, not inside Outlook. Where reports about Outlook differ from Word, the finding says so.
- Line breaks can differ by a word. VML is drawn roughly: boxes, round boxes and pictures. Dark mode and 120 dpi scaling are not shown.
- For a big campaign, look at one real Outlook too.

## Build

`bash build.sh` with Rust (made with 1.99) and the `wasm32-unknown-unknown` target. `cargo test` runs the tests; `FUZZ=100000 cargo test
damaged` damages emails for longer. The checks against Word need Windows with Word,
Chrome or Edge, and Python with `pywin32` and `playwright`:
`python tools/cases1.py 0 25 quiet` (to `cases7.py`), `python tools/mails.py tests/mail/*.html`, then `python tools/compare.py target/probe/*.html`.
Run `node tests/web.mjs` after building to compare native and WASM findings and
rendered HTML on the same email inputs.

## Benchmarks

Medians on Windows 11 with a Ryzen 5 2600. "Program" is a whole run of the command line, with starting up and reading the file. "WASM" is
the browser version, already loaded, in Node 24.

| | Program | WASM |
|---|---:|---:|
| Five small emails, check | 18.2 ms | 1.5 ms |
| Six Mailchimp templates, check | 29.5 ms | 13.5 ms |
| Largest template, preview | 18.1 ms | 2.6 ms |
| Size on disk (Windows) | 796 KiB | 223 KiB |

Run `node bench/bench.mjs` after building. It fetches the templates from Mailchimp's
[Email Blueprints](https://github.com/mailchimp/email-blueprints), checks that no result has changed, and compares with `bench/results.json`,
which has every sample. Making a PNG starts a browser and takes longer.

## License

MIT. To help, see [CONTRIBUTING.md](CONTRIBUTING.md).
