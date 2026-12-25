#!/usr/bin/env node
// Runs shellcheck on a script embedded in another file. The script arrives with
// that file's indentation, and shellcheck cannot read a heredoc whose end is
// indented. The indentation is taken off, and added to the columns it reports.
// YAML and Markdown take it off too. A TOML or Python string does not, so a
// heredoc that its indentation breaks there goes unreported.
//
// bash-language-server runs this for `shellcheck`, always with --format=json1.
const { spawnSync } = require("node:child_process");
const { readFileSync } = require("node:fs");

const lines = readFileSync(0, "utf8").split("\n");
// The first line of a YAML block is what follows its `|`, such as the `-` of `|-`.
const indents = lines
  .filter((line, at) => line.trim() && !(at === 0 && /^[-+\d]+\s*$/.test(line)))
  .map((line) => line.search(/[^ ]/));
const indent = indents.length ? Math.min(...indents) : 0;

const { status, stdout } = spawnSync("shellcheck", process.argv.slice(2), {
  input: lines.map((line) => (/^ /.test(line) ? line.slice(indent) : line)).join("\n"),
  encoding: "utf8",
  maxBuffer: Infinity,
  stdio: ["pipe", "pipe", "inherit"],
});
const result = JSON.parse(stdout);
for (const comment of result.comments) {
  for (const place of [comment, ...(comment.fix?.replacements ?? [])]) {
    place.column += indent;
    place.endColumn += indent;
  }
}
process.stdout.write(JSON.stringify(result));
process.exitCode = status;
