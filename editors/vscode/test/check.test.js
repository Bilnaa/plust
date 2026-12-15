// Mapping of `plust --check` output to editor ranges, against the real binary when available.
const assert = require("assert");
const Module = require("module");
const { execFileSync } = require("child_process");
const fs = require("fs");
const os = require("os");
const path = require("path");

const load = Module._load;
Module._load = (request, ...rest) => (request === "vscode" ? {} : load(request, ...rest));
const { parseCheckOutput } = require("../out/extension.js");

const source = ["var a = 1   // first", "", "var b = 2;", "print(a +);"];

// Missing `;`: moved from the next token to the end of the previous code line.
let [p] = parseCheckOutput("2:1: Expect ';' after variable declaration. Found 'var'.", ["var a = 1", "var b;"]);
assert.deepStrictEqual(p, { line: 0, start: 8, end: 9, message: "Expect ';' after variable declaration. Found 'var'." });

[p] = parseCheckOutput("3:1: Expect ';' after variable declaration. Found 'var'.", source);
assert.deepStrictEqual([p.line, p.start, p.end], [0, 8, 9], "skips blank lines and trailing comments");

// Other errors stay where they are, spanning the offending token.
[p] = parseCheckOutput("4:10: Expect expression. Found ')'.", source);
assert.deepStrictEqual([p.line, p.start, p.end], [3, 9, 10]);

// Errors without a position land on the first line.
[p] = parseCheckOutput("Cannot import 'lib/x.plust'", source);
assert.deepStrictEqual([p.line, p.start], [0, 0]);

// End to end with the binary, if installed.
let real = 0;
try {
  const file = path.join(fs.mkdtempSync(path.join(os.tmpdir(), "plust-")), "bad.plust");
  fs.writeFileSync(file, source.join("\n"));
  try {
    execFileSync("plust", ["--check", file], { stdio: "pipe" });
    assert.fail("--check should fail");
  } catch (e) {
    if (e.code === "ENOENT") throw e;
    const problems = parseCheckOutput(e.stderr.toString(), source);
    assert.deepStrictEqual(problems.map((x) => x.line), [0, 3], e.stderr.toString());
    real = problems.length;
  }
} catch (e) {
  // En CI le binaire est compilé avant les tests : son absence est une erreur.
  if (e.code !== "ENOENT" || process.env.CI) throw e;
}
console.log(`OK : mapping des erreurs${real ? `, ${real} erreurs réelles via plust --check` : " (plust absent, test réel sauté)"}.`);
