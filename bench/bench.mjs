// node bench/bench.mjs [--runs 9] [--binary FILE] [--wasm FILE] [--save]
import { fetched, give, join, readFileSync, root, run } from "./harness.mjs";

// Mailchimp's Email Blueprints at a pinned revision, fetched from its repository.
const base = "https://raw.githubusercontent.com/mailchimp/email-blueprints/4d4daa85a8107baf128b88dd3baaf16137befb8e/responsive-templates";
const templates = [
  ["base_boxed_2column_query.html", "a001788ad52106f1a61835bee5beb033c3946530"],
  ["base_boxed_3column_query.html", "1fe546cee8c8c92f137a04cee413e18892d43b2b"],
  ["base_boxed_basic_2column_query.html", "298c674a044b919eb4ec216a0af0888464ba222e"],
  ["base_boxed_basic_body_image_query.html", "837da7e330b6429754eea4021daae016836b0f9f"],
  ["base_boxed_basic_query.html", "13d2d2d0839ac1d7757c3125133117cd881c8941"],
  ["base_boxed_body_image_2column_query.html", "6c9566b6fd916e3fd0e1bf9774d01fc9a3b23bae"],
];
const paths = [];
for (const [name, hash] of templates) paths.push(await fetched(name, `${base}/${name}`, hash));
const names = templates.map((t) => t[0]);
const largest = "base_boxed_3column_query.html";
const own = ["divs", "hybrid", "nested", "plain", "receipt"].map((n) => `${n}.html`);

/** The page takes one email at a time; the outputs of the last one are checked. */
const show = (files) => {
  const all = files.map((f) => readFileSync(f));
  return (engine) => {
    for (const mail of all) {
      give(engine, mail);
      engine.make(0);
    }
    return 3;
  };
};

await run("outlooked", [
  { name: "five small emails, check", args: [...own.map((n) => `../../tests/mail/${n}`), "--json"], exit: 1, wasm: show(own.map((n) => join(root, "tests", "mail", n))) },
  { name: "six Mailchimp templates, check", args: [...names, "--json"], exit: 1, wasm: show(paths) },
  { name: "largest template, preview", args: [largest, "--json", "-o", "preview.html"], writes: ["preview.html"], exit: 1, wasm: show([paths[names.indexOf(largest)]]) },
]);
