# For agents

- `outlooked FILE --json` prints one line for each file: `breaks` (a count) and `findings` (code, level, lines, example, text, fix).
- Exit code 0: fine; 1: something breaks (with `--strict` also when it differs); 2: a file could not be read.
- Fix the `breaks` first. `-o x.png` (or the MCP tool `show`) gives a picture to check the result with; `--beside` puts the email in a browser next to it
  and `--outlook SHOT.png` a screenshot of the real Outlook, and prints where the two differ. Pictures from the web need `--images`.
- `outlooked FILE --fix OUT.html` corrects what needs no choice and lists what is left (MCP: `fix`). Start with it.
- `src/fix.rs` makes the corrections. It must not change what browsers show: run `tools/fixed.py` on emails after a change.
- `src/dom.rs` reads HTML and conditional comments, `src/css.rs` the part of CSS that Word knows, `src/word.rs` applies Word's rules and
  makes the findings (`FACTS`), `src/mail.rs` opens .eml, `src/remote.rs` keeps pictures on the web away, `src/shot.rs` takes pictures (`src/beside.html` compares them), `src/main.rs` is the command line and MCP server.
- A new rule needs a measurement: add a case to the last `tools/cases*.py`, run it with Word, then `tools/compare.py`.
- After a change: `bash build.sh`, `cargo test`, `cargo clippy --all-targets`, and `node tests/web.mjs` to compare the native and WASM builds.
