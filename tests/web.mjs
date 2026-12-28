// Compare the findings and rendered Outlook HTML on the same email inputs.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmdirSync, unlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const name = process.platform === "win32" ? "outlooked.exe" : "outlooked";
const binary = process.argv[2] ?? fileURLToPath(new URL(`../target/release/${name}`, import.meta.url));
const wasm = readFileSync(new URL("../web/outlooked.wasm", import.meta.url));
const { instance: { exports: runtime } } = await WebAssembly.instantiate(wasm);

function wasmOutput(input) {
  const address = runtime.room(input.length);
  new Uint8Array(runtime.memory.buffer, address, input.length).set(input);
  runtime.make(0);
  return [0, 1].map((slot) => Buffer.from(new Uint8Array(runtime.memory.buffer, runtime.out(slot), runtime.len(slot))));
}

function wasmFix(input) {
  const address = runtime.room(input.length);
  new Uint8Array(runtime.memory.buffer, address, input.length).set(input);
  runtime.fix();
  return [0, 1].map((slot) => Buffer.from(new Uint8Array(runtime.memory.buffer, runtime.out(slot), runtime.len(slot))));
}

const cases = ["divs", "hybrid", "nested", "plain", "receipt"].map((name) => ({
  name, bytes: readFileSync(new URL(`./mail/${name}.html`, import.meta.url)),
}));
cases.push({
  name: "quoted-printable email",
  bytes: Buffer.from([
    "MIME-Version: 1.0", "Content-Type: text/html; charset=utf-8",
    "Content-Transfer-Encoding: quoted-printable", "", '<p style=3D"display:flex">caf=C3=A9</p>',
  ].join("\r\n")),
}, {
  name: "unsupported email container",
  bytes: Buffer.from([0xd0, 0xcf, 0x11, 0xe0, 1]), error: true,
});
const directory = mkdtempSync(join(tmpdir(), "outlooked-web-parity-"));
const output = join(directory, "preview.html");
try {
  for (const { name, bytes, error } of cases) {
    const result = spawnSync(binary, ["-", "--json", "-o", output], {
      input: bytes, encoding: "utf8", timeout: 15000,
    });
    if (result.error) throw result.error;
    const [findings, html] = wasmOutput(bytes);
    const { file: _wasmFile, ...actual } = JSON.parse(findings);
    if (error) {
      assert.equal(result.status, 2, result.stderr);
      assert.ok(actual.error && result.stderr.trim().endsWith(actual.error), name);
      assert.equal(html.length, 0, name);
      continue;
    }
    const { file: _nativeFile, ...expected } = JSON.parse(result.stdout);
    assert.equal(result.status, Number(expected.breaks > 0), result.stderr);
    assert.deepStrictEqual(actual, expected, name);
    assert.ok(html.equals(readFileSync(output)), `${name}: preview HTML differs`);
    unlinkSync(output);
    const corrected = spawnSync(binary, ["-", "--json", "--fix", output], { input: bytes, encoding: "utf8", timeout: 15000 });
    const [report, email] = wasmFix(bytes);
    assert.deepStrictEqual(JSON.parse(report).fixed, JSON.parse(corrected.stdout).fixed, name);
    assert.ok(email.equals(readFileSync(output)), `${name}: corrected email differs`);
    unlinkSync(output);
  }
} finally {
  if (existsSync(output)) unlinkSync(output);
  rmdirSync(directory);
}
console.log(`Native CLI and WASM matched for all ${cases.length} email cases.`);
