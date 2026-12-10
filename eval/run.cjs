#!/usr/bin/env node
// Runs the evaluation harness (the `eval_` cargo tests) and prints a results table.
//
//   node eval/run.cjs           offline evals: emotion tags, tool calls, SSRF guard
//   node eval/run.cjs --live    also memory recall@3 (needs Ollama on :11434 with nomic-embed-text)
//   node eval/run.cjs --all     print passing cases too, not just failures
//
// Respects CARGO_TARGET_DIR (use target/lint while the dev app is open).

const { spawnSync } = require("node:child_process");
const path = require("node:path");

const live = process.argv.includes("--live");
const all = process.argv.includes("--all");
const args = ["test", "eval_", "--", "--test-threads=1", "--nocapture"];
if (live) args.push("--include-ignored");

const r = spawnSync("cargo", args, {
  cwd: path.join(__dirname, "..", "src-tauri"),
  encoding: "utf8",
  maxBuffer: 64 * 1024 * 1024,
  shell: process.platform === "win32",
});
if (r.error) {
  console.error(`Couldn't run cargo: ${r.error.message}`);
  process.exit(1);
}

const rows = [];
const sums = [];
for (const line of (r.stdout || "").split(/\r?\n/)) {
  // A test's first output line shares its line with cargo's "test x ... "
  const at = line.indexOf("EVAL");
  if (at < 0) continue;
  const f = line.slice(at).split("\t");
  if (f[0] === "EVAL" && f.length >= 4) rows.push({ suite: f[1], case: f[2], result: f[3], detail: f[4] || "" });
  else if (f[0] === "EVALSUM" && f.length >= 4) sums.push({ suite: f[1], metric: f[2], value: f[3] });
}

function table(headers, data) {
  const w = headers.map((h, i) => Math.max(h.length, ...data.map((d) => String(d[i]).length)));
  const fmt = (cells) => "| " + cells.map((c, i) => String(c).padEnd(w[i])).join(" | ") + " |";
  console.log(fmt(headers));
  console.log("|" + w.map((n) => "-".repeat(n + 2)).join("|") + "|");
  data.forEach((d) => console.log(fmt(d)));
}

const suites = [...new Set(rows.map((x) => x.suite))];
console.log("\nEvaluation results\n");
table(
  ["suite", "cases", "pass", "fail/miss"],
  suites.map((s) => {
    const of = rows.filter((x) => x.suite === s);
    const pass = of.filter((x) => x.result === "PASS").length;
    return [s, of.length, pass, of.length - pass];
  }),
);

if (sums.length) {
  console.log("\nMetrics\n");
  table(["suite", "metric", "value"], sums.map((x) => [x.suite, x.metric, x.value]));
}

const shown = all ? rows : rows.filter((x) => x.result !== "PASS");
if (shown.length) {
  console.log(all ? "\nAll cases\n" : "\nFailures and misses (memory MISS: expected fact not in the top 3)\n");
  const clip = (s, n) => (s.length > n ? s.slice(0, n - 1) + "…" : s);
  table(["suite", "case", "result", "detail"], shown.map((x) => [x.suite, clip(x.case, 60), x.result, clip(x.detail, 90)]));
}

if (!live) console.log("\nMemory recall@3 skipped; run with --live (needs Ollama with nomic-embed-text).");
if (r.status !== 0) {
  // Show cargo's own output so a build error or assertion is visible
  console.log("\ncargo test failed:\n");
  console.log((r.stdout || "").split(/\r?\n/).filter((l) => !l.includes("EVAL")).join("\n"));
  console.log(r.stderr || "");
}
process.exit(r.status ?? 1);
