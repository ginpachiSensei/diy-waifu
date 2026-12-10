# Evaluation harness

These tests measure the parts of the brain that can be checked without a person in the loop.
They run the app's real code paths, not mocks. Each Rust file here is compiled as a
test-only child module of the code it tests, through a `#[cfg(test)] #[path = ...]` line at
the end of that module, so it can call the real private functions.

| Suite | What it checks | Code under test | Fixture | Needs |
|---|---|---|---|---|
| `memory` | recall@3 for 30 facts and 30 messages | `memory::embed_document` / `embed_query` (Ollama + `nomic-embed-text`), `cosine`, `pick_facts` | [fixtures/memory_recall.json](fixtures/memory_recall.json) | Ollama running with `nomic-embed-text` |
| `emotion` | reply emotion tags: valid, bare `[happy]`, unknown, misplaced, unclosed | `ollama::extract_emotion` | [fixtures/parsing.json](fixtures/parsing.json) | nothing |
| `tool_call` | Ollama `tool_calls` entries: object and string arguments, renamed arguments, malformed JSON, missing arguments | `ollama::parse_tool_call`, `tools::label`, `tools::run` (refuses missing arguments before any network call) | [fixtures/parsing.json](fixtures/parsing.json) | nothing |
| `ssrf` | 26 URLs: loopback (incl. decimal, hex and short forms), private, link-local, CGNAT, unspecified, `.local`, non-http, and public | `tools::guard::resolve_public` | [fixtures/ssrf_urls.json](fixtures/ssrf_urls.json) | nothing (IP literals, no DNS) |

## Running

```sh
node eval/run.cjs            # emotion, tool_call, ssrf, plus the memory fixture check
node eval/run.cjs --live     # also memory recall@3 (start the app, or `ollama serve`, first)
node eval/run.cjs --all      # list every case, not only failures and misses
```

The script runs `cargo test eval_` in `src-tauri/` and prints a table. If the dev app is open,
set `CARGO_TARGET_DIR=target/lint` first. The suites are ordinary cargo tests, so
`cargo test` (and CI) runs the offline ones too:

```sh
cd src-tauri
cargo test eval_                                               # offline suites
cargo test eval_memory_recall_at_3 -- --ignored --nocapture    # memory, live
```

`emotion`, `tool_call` and `ssrf` assert every case, so a regression fails `cargo test`.
`memory` is a measurement and only fails if Ollama or the embedding model is missing.

## Metrics

- **recall@3:** share of messages whose expected fact is among the 3 facts with the highest
  cosine similarity (query embedded with `search_query:`, facts with `search_document:`).
- **recall@1** and **MRR** (mean reciprocal rank), from the same ranking.
- **in prompt:** share of messages whose expected fact is among what `pick_facts` would
  actually put in the prompt. With 30 facts that's up to 8: matches above
  `FACT_MIN_SIM` (0.45), topped up with the newest facts.

## Latest results

Run on 2026-12-10, Ollama 0.32.4 (bundled sidecar, CPU runner), `nomic-embed-text:latest`
(137M, F16). The embeddings are deterministic on this setup; two runs gave the same numbers.

| Suite | Result |
|---|---|
| memory | recall@3 **28/30 (93.3%)**, recall@1 25/30 (83.3%), MRR 0.894, in prompt 29/30 (96.7%) |
| emotion | 22/22 pass |
| tool_call | 19/19 pass |
| ssrf | 26/26 pass (21/21 non-public targets refused, 5/5 public allowed) |

Memory misses (expected fact at rank 4):

| Message | Expected fact | Ranked first instead |
|---|---|---|
| "Is this satay sauce safe for me to eat?" | The user is allergic to peanuts. (sim 0.417) | The user's favourite food is momos. |
| "My friends want to go bungee jumping, should I?" | The user is afraid of heights. (sim 0.477) | The user plays Valorant with friends on weekends. |

Both need a reasoning step (satay → peanuts, bungee → heights) that the embedding doesn't make.
The peanut one also scores below `FACT_MIN_SIM`, so `pick_facts` leaves it out of the prompt.
That's the one "in prompt" miss.

## Findings that aren't failures

These cases pass because they match the documented contract, but they're worth knowing about:

- `"Great! [emotion: happy]."`: a character after the tag (here a full stop) means no tag
  is found. The emotion falls back to neutral and the raw tag stays in the visible text.
- Malformed or missing tool arguments parse to a call with `null` arguments rather than
  being dropped. `tools::run` then refuses it with "no search query given" (or similar) and
  the model is told the lookup failed.

## Latency benchmark

[bench_latency.rs](bench_latency.rs) times 20 replies (time to first token and total) through
`ollama::chat_stream`. It's not part of `run.cjs` because it takes a while and depends on the
hardware. Method and results: [docs/BENCHMARKS.md](../docs/BENCHMARKS.md).
