# Benchmarks

## Chat latency

How long the companion takes to answer. The benchmark is
[eval/bench_latency.rs](../eval/bench_latency.rs). It follows the pattern of the
`live_chat_streams` test: an ignored cargo test that needs Ollama running.

```sh
cd src-tauri
cargo test bench_chat_latency -- --ignored --nocapture                          # the default model
BENCH_MODEL=qwen2.5:1.5b cargo test bench_chat_latency -- --ignored --nocapture  # another installed model
```

**Method:**
- 20 prompts ([eval/fixtures/latency_prompts.json](../eval/fixtures/latency_prompts.json)),
  each a fresh conversation: the default persona system prompt (`companion::system_prompt`
  with default settings) and one user message.
- Each goes through `ollama::chat_stream`, the same call the brain makes, with no tools.
- **Time to first token (TTFT):** from sending the request to the first visible piece of
  reply text, which is when a body starts showing it.
- **Total:** from sending the request until the whole reply has arrived.
- One untimed warm-up reply runs first, so the model load isn't in the numbers. Its time is
  given separately as the cold start.
- **Median:** the mean of the two middle values. **p95:** nearest rank (the 19th of 20).

### Results

| Model | Machine | Runs | TTFT median | TTFT p95 | Total median | Total p95 | Cold start | Reply length (median) |
|---|---|---|---|---|---|---|---|---|
| `qwen2.5:3b` (app default, Q4_K_M) | Machine A, CPU only | 20 | 265 ms | 291 ms | 1402 ms | 3254 ms | 3713 ms | 125 chars |
| `qwen2.5:1.5b` (Q4_K_M) | Machine A, CPU only | 20 | 185 ms | 235 ms | 943 ms | 1528 ms | 2466 ms | 132 chars |

The `qwen2.5:3b` row was measured with the app running from `main` (9e53522) via
`npm run tauri:dev`. The benchmark talked to the Ollama sidecar the app started. The app
sent no chat requests of its own during the run: Ollama logged exactly 21 `/api/chat` calls,
the warm-up plus the 20 timed replies. The `qwen2.5:1.5b` row was measured earlier the same
day, against a standalone `ollama serve` of the same bundled sidecar.

### Machine A

| | |
|---|---|
| CPU | AMD Ryzen 5 7600X, 6 cores / 12 threads (AVX-512) |
| RAM | 31.1 GB (about 13.3 GB free when Ollama started) |
| GPU | NVIDIA GeForce RTX 4060, AMD Radeon integrated graphics. **Not used**: the bundled Ollama sidecar ships only the CPU runner (`npm run setup:ollama`), and Ollama reported `inference compute ... library=cpu`. |
| OS | Windows 11 Home 10.0.26200 (64-bit), Balanced power plan |
| Ollama | 0.32.4 (the bundled sidecar), `num_ctx` 4096, 6 inference threads |
| Date | 2026-12-10 |

The numbers come from one session on a desktop that was in normal use, not an isolated
benchmark machine.

### Per-run detail (`qwen2.5:3b`, Machine A)

| # | Prompt | TTFT (ms) | Total (ms) | Reply chars |
|---|---|---|---|---|
| 1 | Hey, how's it going? | 233 | 1110 | 81 |
| 2 | I just finished a long day at work, I'm so tired. | 292 | 1450 | 119 |
| 3 | Can you tell me a fun fact about octopuses? | 273 | 1722 | 158 |
| 4 | What should I cook for dinner tonight? | 255 | 1260 | 99 |
| 5 | I can't focus on my code today. Any tips? | 271 | 2055 | 178 |
| 6 | Do you think I should learn Rust or Go next? | 263 | 2484 | 246 |
| 7 | Tell me a short joke. | 249 | 924 | 75 |
| 8 | I'm nervous about my exam tomorrow. | 253 | 1885 | 157 |
| 9 | What's a good movie for a rainy evening? | 283 | 1323 | 102 |
| 10 | I finally fixed that bug I was stuck on for two days! | 284 | 961 | 67 |
| 11 | How do I stop procrastinating? | 268 | 1354 | 131 |
| 12 | Recommend a book for someone who likes science fiction. | 274 | 1899 | 157 |
| 13 | I miss my family, they live far away. | 274 | 1901 | 153 |
| 14 | What's the difference between a virus and a bacterium? | 279 | 2361 | 239 |
| 15 | Give me a quick stretching routine for my desk. | 291 | 4392 | 455 |
| 16 | Should I go for a run or take a nap? | 254 | 1078 | 94 |
| 17 | Explain what a black hole is in simple words. | 258 | 3254 | 336 |
| 18 | My cat knocked my coffee onto my keyboard. | 248 | 928 | 61 |
| 19 | What's a good name for a pet goldfish? | 251 | 935 | 70 |
| 20 | Good night! Talk to you tomorrow. | 255 | 817 | 54 |

Total time mostly follows reply length: the slowest reply (4392 ms) was also the longest (455
characters). Time to first token stays within 233–292 ms.

### Per-run detail (`qwen2.5:1.5b`, Machine A)

| # | Prompt | TTFT (ms) | Total (ms) | Reply chars |
|---|---|---|---|---|
| 1 | Hey, how's it going? | 206 | 652 | 81 |
| 2 | I just finished a long day at work, I'm so tired. | 235 | 911 | 104 |
| 3 | Can you tell me a fun fact about octopuses? | 206 | 1333 | 217 |
| 4 | What should I cook for dinner tonight? | 214 | 882 | 118 |
| 5 | I can't focus on my code today. Any tips? | 242 | 1514 | 247 |
| 6 | Do you think I should learn Rust or Go next? | 182 | 1438 | 294 |
| 7 | Tell me a short joke. | 173 | 484 | 68 |
| 8 | I'm nervous about my exam tomorrow. | 171 | 784 | 110 |
| 9 | What's a good movie for a rainy evening? | 182 | 623 | 97 |
| 10 | I finally fixed that bug I was stuck on for two days! | 194 | 723 | 97 |
| 11 | How do I stop procrastinating? | 172 | 1119 | 195 |
| 12 | Recommend a book for someone who likes science fiction. | 220 | 974 | 145 |
| 13 | I miss my family, they live far away. | 189 | 1133 | 192 |
| 14 | What's the difference between a virus and a bacterium? | 192 | 1559 | 267 |
| 15 | Give me a quick stretching routine for my desk. | 189 | 1072 | 173 |
| 16 | Should I go for a run or take a nap? | 170 | 1528 | 269 |
| 17 | Explain what a black hole is in simple words. | 176 | 1249 | 234 |
| 18 | My cat knocked my coffee onto my keyboard. | 181 | 555 | 51 |
| 19 | What's a good name for a pet goldfish? | 173 | 551 | 58 |
| 20 | Good night! Talk to you tomorrow. | 177 | 540 | 49 |

### Not measured here

- Replies that use internet tools: each tool round adds a model call plus the lookup itself.
- Long conversations: the real prompt also carries history (about 8000 characters at most)
  and context lines (date, activity, memory), so prompt processing takes longer than in
  these one-message conversations.
- GPU inference (`npm run setup:ollama:gpu` keeps the Vulkan runner).
