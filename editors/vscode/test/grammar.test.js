// Vérifie la grammaire TextMate : quelques jetons attendus, et tous les .plust du dépôt tokenisés sans erreur.
const fs = require("fs");
const path = require("path");
const assert = require("assert");
const vsctm = require("vscode-textmate");
const oniguruma = require("vscode-oniguruma");

const wasm = fs.readFileSync(require.resolve("vscode-oniguruma/release/onig.wasm")).buffer;
const onigLib = oniguruma.loadWASM(wasm).then(() => ({
  createOnigScanner: (patterns) => new oniguruma.OnigScanner(patterns),
  createOnigString: (s) => new oniguruma.OnigString(s),
}));

const registry = new vsctm.Registry({
  onigLib,
  loadGrammar: async () =>
    vsctm.parseRawGrammar(fs.readFileSync(path.join(__dirname, "../syntaxes/plust.tmLanguage.json"), "utf8"), "plust.tmLanguage.json"),
});

function tokenize(grammar, text) {
  let state = vsctm.INITIAL;
  const out = [];
  for (const line of text.split(/\r?\n/)) {
    const r = grammar.tokenizeLine(line, state);
    for (const t of r.tokens) out.push({ text: line.slice(t.startIndex, t.endIndex), scopes: t.scopes });
    state = r.ruleStack;
  }
  return out;
}

function scopeOf(tokens, text) {
  const t = tokens.find((tok) => tok.text === text);
  assert.ok(t, `jeton introuvable : ${text}`);
  return t.scopes[t.scopes.length - 1];
}

function plustFiles(dir) {
  return fs.readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) return ["node_modules", "target", ".git"].includes(e.name) ? [] : plustFiles(p);
    return p.endsWith(".plust") ? [p] : [];
  });
}

(async () => {
  const grammar = await registry.loadGrammar("source.plust");
  const sample = [
    'import "lib/utils.plust";',
    "// un commentaire avec if et \"guillemets\"",
    "game Morpion {",
    "  setup { var board = Board(3, 3); }",
    "  rules(cell) {",
    "    match (x) { case null => true case _ => Game.error(\"déjà prise\") };",
    "  }",
    "}",
    "fun double(n) { return n * 2.5 + roll(6); }",
  ].join("\n");
  const toks = tokenize(grammar, sample);
  // Identifiers that merely contain a keyword must stay plain.
  for (const word of ["ending", "player", "format", "iffy", "_x"]) {
    const t = tokenize(grammar, `var ${word} = 1;`).find((tok) => tok.text.includes(word));
    assert.ok(t && t.scopes.length === 1, `faux positif : ${word}`);
  }
  const expect = {
    import: "keyword.control.import.plust",
    Morpion: "entity.name.type.game.plust",
    game: "keyword.other.game.plust",
    setup: "keyword.other.phase.plust",
    rules: "keyword.other.phase.plust",
    var: "storage.type.plust",
    Board: "support.class.plust",
    match: "keyword.control.plust",
    null: "constant.language.null.plust",
    true: "constant.language.boolean.plust",
    _: "variable.language.wildcard.plust",
    "=>": "keyword.operator.arrow.plust",
    double: "entity.name.function.plust",
    "2.5": "constant.numeric.float.plust",
    roll: "support.function.builtin.plust",
    return: "keyword.control.plust",
  };
  for (const [text, scope] of Object.entries(expect)) assert.strictEqual(scopeOf(toks, text), scope, text);
  const comment = toks.find((t) => t.text.startsWith("// un commentaire"));
  assert.ok(comment && comment.scopes.includes("comment.line.double-slash.plust"), "commentaire");
  const str = toks.find((t) => t.text === "lib/utils.plust");
  assert.ok(str && str.scopes.includes("string.quoted.double.plust"), "chaîne");

  const root = path.join(__dirname, "../../..");
  const files = plustFiles(root);
  for (const f of files) {
    const lines = fs.readFileSync(f, "utf8").split(/\r?\n/);
    let state = vsctm.INITIAL;
    lines.forEach((line, i) => {
      const r = grammar.tokenizeLine(line, state);
      state = r.ruleStack;
      // Strings are single-line in Plust: a line must never end inside one.
      assert.ok(!state.toString().includes("string"), `${f}:${i + 1} ends inside a string`);
    });
  }
  console.log(`OK : ${Object.keys(expect).length} jetons vérifiés, ${files.length} fichiers .plust tokenisés.`);
})().catch((e) => { console.error(e.stack); process.exit(1); });
