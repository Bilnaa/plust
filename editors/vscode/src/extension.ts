// Plust extension: "Plust: Run File" (▶ button / F5) runs the current file in an
// integrated terminal so interactive games can be played. Syntax errors from
// `plust --check` are shown in the editor on open and on save.
import * as vscode from "vscode";
import * as fs from "fs";
import * as path from "path";
import { execFile } from "child_process";

export interface Problem {
  line: number;
  start: number;
  end: number;
  message: string;
}

let terminal: vscode.Terminal | undefined;

// Walks up from the file to the Cargo.toml of the Plust crate, if any.
function findPlustCrate(file: string): string | null {
  let dir = path.dirname(file);
  for (;;) {
    const manifest = path.join(dir, "Cargo.toml");
    if (fs.existsSync(manifest) && /\[package\][^[]*?name\s*=\s*"plust"/.test(fs.readFileSync(manifest, "utf8"))) {
      return manifest;
    }
    const parent = path.dirname(dir);
    if (parent === dir) return null;
    dir = parent;
  }
}

function plustOnPath(): boolean {
  const names = process.platform === "win32" ? ["plust.exe", "plust.cmd", "plust"] : ["plust"];
  return (process.env.PATH || "").split(path.delimiter).some((dir) =>
    dir && names.some((name) => {
      try { return fs.statSync(path.join(dir, name)).isFile(); } catch { return false; }
    })
  );
}

// Returns the program and its arguments. They are handed to the terminal as-is
// (no shell in between), so paths never need quoting, whatever the user's shell.
export function buildCommand(file: string): { program: string; args: string[] } {
  const config = vscode.workspace.getConfiguration("plust");
  const parser = `--parser=${config.get<string>("parser", "custom")}`;
  const exe = config.get<string>("executablePath", "").trim();
  if (exe) return { program: exe, args: [parser, file] };
  const manifest = plustOnPath() ? null : findPlustCrate(file);
  if (manifest) return { program: "cargo", args: ["run", "-q", "--manifest-path", manifest, "--", parser, file] };
  return { program: "plust", args: [parser, file] };
}

async function run(uri?: vscode.Uri): Promise<void> {
  const document = uri ? await vscode.workspace.openTextDocument(uri) : vscode.window.activeTextEditor?.document;
  if (!document || document.languageId !== "plust") {
    vscode.window.showErrorMessage("Plust: no active .plust file.");
    return;
  }
  if (document.uri.scheme !== "file") {
    vscode.window.showErrorMessage("Plust: save the file to disk before running it.");
    return;
  }
  if (document.isDirty && !(await document.save())) return;

  // Fresh terminal on every run: the previous game may still be waiting for input.
  terminal?.dispose();
  const { program, args } = buildCommand(document.uri.fsPath);
  terminal = vscode.window.createTerminal({
    name: "Plust",
    shellPath: program,
    shellArgs: args,
    cwd: path.dirname(document.uri.fsPath),
    iconPath: new vscode.ThemeIcon("play"),
  });
  terminal.show();
}

// Turns `plust --check` output (`line:col: message`, 1-based) into ranges.
// Lines without a position (import/loading errors) go on the first line.
// A missing `;` is reported on the next token; when that token starts a line,
// the error is moved to the end of the previous non-empty line, where the `;` belongs.
export function parseCheckOutput(output: string, lines: string[]): Problem[] {
  const problems: Problem[] = [];
  for (const raw of output.split(/\r?\n/)) {
    const text = raw.trim();
    if (!text) continue;
    const m = /^(\d+):(\d+): (.*)$/.exec(text);
    if (!m) {
      problems.push({ line: 0, start: 0, end: (lines[0] || "").length, message: text });
      continue;
    }
    let line = Math.max(0, Number(m[1]) - 1);
    let start = Math.max(0, Number(m[2]) - 1);
    const message = m[3];
    const current = lines[line] || "";
    if (/^Expect ';'/.test(message) && current.slice(0, start).trim() === "") {
      let prev = line - 1;
      while (prev >= 0 && (lines[prev] || "").replace(/\/\/.*$/, "").trim() === "") prev--;
      if (prev >= 0) {
        const code = lines[prev].replace(/\s*(\/\/.*)?$/, "");
        problems.push({ line: prev, start: Math.max(0, code.length - 1), end: code.length, message });
        continue;
      }
    }
    const token = /^[A-Za-z0-9_]+|^\S/.exec(current.slice(start));
    problems.push({ line, start, end: start + (token ? token[0].length : 1), message });
  }
  return problems;
}

// Latest check per file: a slow run that finishes after a newer one is ignored.
const pending = new Map<string, number>();

function checkDocument(document: vscode.TextDocument, collection: vscode.DiagnosticCollection): void {
  if (document.languageId !== "plust" || document.uri.scheme !== "file") return;
  const { program, args } = buildCommand(document.uri.fsPath);
  // `--check` goes right before the file, so it also reaches plust through `cargo run --`.
  const checkArgs = [...args.slice(0, -1), "--check", args[args.length - 1]];
  const key = document.uri.toString();
  const id = (pending.get(key) ?? 0) + 1;
  pending.set(key, id);
  execFile(program, checkArgs, { cwd: path.dirname(document.uri.fsPath), timeout: 15000 }, (error, _stdout, stderr) => {
    if (pending.get(key) !== id) return; // stale, or the file was closed meanwhile
    pending.delete(key);
    // Exit code 1 = errors in the file. Anything else (plust missing, timeout, panic,
    // cargo build failure) says nothing about the code: clear instead of guessing.
    if (error && error.code !== 1) {
      collection.delete(document.uri);
      return;
    }
    const lines = document.getText().split(/\r?\n/);
    const diagnostics = (error ? parseCheckOutput(stderr, lines) : []).map((p) => {
      const d = new vscode.Diagnostic(new vscode.Range(p.line, p.start, p.line, p.end), p.message, vscode.DiagnosticSeverity.Error);
      d.source = "plust";
      return d;
    });
    collection.set(document.uri, diagnostics);
  });
}

export function activate(context: vscode.ExtensionContext): void {
  // Errors are refreshed on open and on save (`--check` reads the file from disk,
  // imports are resolved relative to it).
  const collection = vscode.languages.createDiagnosticCollection("plust");
  const check = (document: vscode.TextDocument) => checkDocument(document, collection);
  vscode.workspace.textDocuments.forEach(check);
  context.subscriptions.push(
    collection,
    vscode.workspace.onDidOpenTextDocument(check),
    vscode.workspace.onDidSaveTextDocument(check),
    vscode.workspace.onDidCloseTextDocument((document: vscode.TextDocument) => {
      pending.delete(document.uri.toString());
      collection.delete(document.uri);
    }),
    vscode.commands.registerCommand("plust.run", run),
    vscode.window.onDidCloseTerminal((closed) => { if (closed === terminal) terminal = undefined; })
  );
}

export function deactivate(): void {}
